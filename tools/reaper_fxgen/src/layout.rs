use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

const REAPER_CONTROLS: [(&str, Gesture); 3] = [
    ("ReaperBypass", Gesture::Click),
    ("ReaperWet", Gesture::Shift),
    ("ReaperDelta", Gesture::ShiftClick),
];

#[derive(Clone, Debug, Deserialize)]
pub struct Fx {
    pub fx_name: String,
    #[serde(default)]
    pub params: Vec<Param>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Param {
    pub name: String,
    pub index: i32,
    pub min: f32,
    pub max: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_toggle: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presumed_enum_values: Vec<EnumValue>,
    #[serde(flatten)]
    pub other: BTreeMap<String, serde_yaml::Value>,
}

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct EnumValue {
    pub index: usize,
    pub name: String,
    #[serde(flatten)]
    pub other: BTreeMap<String, serde_yaml::Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Continuous,
    Toggle,
    Enum,
}

fn kind(param: &Param) -> Kind {
    if matches!(param.name.as_str(), "ReaperBypass" | "ReaperDelta") {
        Kind::Toggle
    } else if param.name == "ReaperWet" {
        Kind::Continuous
    } else if param.is_toggle {
        Kind::Toggle
    } else if !param.presumed_enum_values.is_empty() {
        Kind::Enum
    } else {
        Kind::Continuous
    }
}

fn is_reaper(name: &str) -> bool {
    REAPER_CONTROLS
        .iter()
        .any(|(reserved, _)| *reserved == name)
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Gesture {
    Normal,
    Click,
    Shift,
    ShiftClick,
}

impl Gesture {
    fn is_click(self) -> bool {
        matches!(self, Self::Click | Self::ShiftClick)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Ring {
    FromLeft,
    FromCenter,
    Point,
    Width,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Accel {
    Left,
    Center,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    pub widget: usize,
    pub gesture: Gesture,
    pub param: i32,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring: Option<Ring>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accel: Option<Accel>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub assignments: Vec<Assignment>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub version: u32,
    pub fx_name: String,
    pub widget_count: usize,
    pub source_params: Vec<Param>,
    pub pages: Vec<Page>,
}

#[derive(Debug, Default)]
pub struct Diagnostics {
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

fn assignment(widget: usize, gesture: Gesture, param: i32, name: &str) -> Assignment {
    Assignment {
        widget,
        gesture,
        param,
        name: name.into(),
        label: None,
        ring: None,
        accel: None,
    }
}

fn param_indices(
    params: &[Param],
    diagnostics: &mut Diagnostics,
    source: &str,
) -> HashMap<i32, Param> {
    let mut by_index = HashMap::new();
    for param in params {
        if param.index < 0 {
            diagnostics.errors.push(format!(
                "{source}: negative parameter index {}",
                param.index
            ));
        }
        if by_index.insert(param.index, param.clone()).is_some() {
            diagnostics.errors.push(format!(
                "{source}: duplicate parameter index {}",
                param.index
            ));
        }
    }
    by_index
}

fn reaper_params(
    params: &[Param],
    diagnostics: &mut Diagnostics,
) -> Vec<(&'static str, Gesture, i32)> {
    let mut controls = Vec::new();
    for (name, gesture) in REAPER_CONTROLS {
        let matches: Vec<_> = params.iter().filter(|param| param.name == name).collect();
        match matches.as_slice() {
            [param] => controls.push((name, gesture, param.index)),
            [] => diagnostics
                .warnings
                .push(format!("{name}: missing; reserved slot left empty")),
            _ => diagnostics.warnings.push(format!(
                "{name}: ambiguous ({} entries); reserved slot left empty",
                matches.len()
            )),
        }
    }
    controls
}

pub fn generate(fx: &Fx, widget_count: usize) -> Result<(Layout, Diagnostics), Diagnostics> {
    let mut diagnostics = Diagnostics::default();
    if widget_count < 2 {
        diagnostics
            .errors
            .push("widget count must be at least 2".into());
    }
    param_indices(&fx.params, &mut diagnostics, "source");
    if !diagnostics.errors.is_empty() {
        return Err(diagnostics);
    }
    let reaper = reaper_params(&fx.params, &mut diagnostics);
    let params: Vec<_> = fx
        .params
        .iter()
        .filter(|param| !is_reaper(&param.name))
        .collect();
    let slots_per_layer = widget_count - 1;
    let page_capacity = slots_per_layer.saturating_mul(2);
    let page_count = params.len().div_ceil(page_capacity).max(1);
    if page_count > 1 {
        diagnostics
            .warnings
            .push(format!("layout requires {page_count} pages"));
    }
    let mut pages: Vec<Page> = (0..page_count)
        .map(|_| Page {
            assignments: Vec::new(),
        })
        .collect();
    for (position, param) in params.into_iter().enumerate() {
        let in_page = position % page_capacity;
        let shifted = in_page >= slots_per_layer;
        let gesture = match (shifted, kind(param)) {
            (false, Kind::Toggle) => Gesture::Click,
            (false, _) => Gesture::Normal,
            (true, Kind::Toggle) => Gesture::ShiftClick,
            (true, _) => Gesture::Shift,
        };
        pages[position / page_capacity].assignments.push(assignment(
            in_page % slots_per_layer + 1,
            gesture,
            param.index,
            &param.name,
        ));
    }
    for page in &mut pages {
        for (name, gesture, param) in &reaper {
            page.assignments
                .push(assignment(widget_count, *gesture, *param, name));
        }
    }
    let source_params = fx.params.clone();
    Ok((
        Layout {
            version: 1,
            fx_name: fx.fx_name.clone(),
            widget_count,
            source_params,
            pages,
        },
        diagnostics,
    ))
}

pub fn validate(layout: &Layout, fx: &Fx) -> Diagnostics {
    let mut diagnostics = Diagnostics::default();
    if layout.version != 1 {
        diagnostics
            .errors
            .push(format!("unsupported layout version {}", layout.version));
    }
    if layout.fx_name != fx.fx_name {
        diagnostics.errors.push(format!(
            "layout FX {:?} does not match source {:?}",
            layout.fx_name, fx.fx_name
        ));
    }
    if layout.widget_count < 2 {
        diagnostics
            .errors
            .push("widget count must be at least 2".into());
    }
    if layout.pages.is_empty() {
        diagnostics
            .errors
            .push("layout must contain at least one page".into());
    }
    let current = param_indices(&fx.params, &mut diagnostics, "source");
    let original = param_indices(
        &layout.source_params,
        &mut diagnostics,
        "layout source snapshot",
    );
    let mut names: HashMap<&str, Vec<i32>> = HashMap::new();
    for param in &fx.params {
        if !is_reaper(&param.name) {
            names.entry(&param.name).or_default().push(param.index);
        }
    }
    let mut duplicates: Vec<_> = names
        .into_iter()
        .filter(|(_, indices)| indices.len() > 1)
        .collect();
    duplicates.sort_by_key(|(name, _)| *name);
    for (name, indices) in duplicates {
        diagnostics.warnings.push(format!("duplicate parameter name {name:?} at indices {indices:?}; identify parameters by index"));
    }
    let reaper = reaper_params(&fx.params, &mut diagnostics);
    if layout.source_params != fx.params {
        diagnostics.warnings.push(
            "source parameters changed since layout creation; review the preserved layout".into(),
        );
    }
    let mut used = HashSet::new();
    for (page_index, page) in layout.pages.iter().enumerate() {
        let mut occupied = HashSet::new();
        for binding in &page.assignments {
            let prefix = format!("page {}, widget {}", page_index + 1, binding.widget);
            if binding.widget == 0 || binding.widget > layout.widget_count {
                diagnostics
                    .errors
                    .push(format!("{prefix}: widget out of range"));
            }
            if !occupied.insert((binding.widget, binding.gesture)) {
                diagnostics.errors.push(format!(
                    "{prefix}: duplicate {:?} assignment",
                    binding.gesture
                ));
            }
            let Some(param) = current.get(&binding.param) else {
                diagnostics.errors.push(format!(
                    "{prefix}: parameter index {} is missing from source",
                    binding.param
                ));
                continue;
            };
            let Some(old) = original.get(&binding.param) else {
                diagnostics.errors.push(format!(
                    "{prefix}: parameter index {} is missing from the layout source snapshot",
                    binding.param
                ));
                continue;
            };
            if binding.name != old.name {
                diagnostics.errors.push(format!(
                    "{prefix}: assignment name {:?} does not match parameter {} ({:?})",
                    binding.name, binding.param, old.name
                ));
            }
            if param.name != old.name || kind(param) != kind(old) {
                diagnostics.errors.push(format!(
                    "{prefix}: parameter index {} changed identity or kind ({:?} -> {:?})",
                    binding.param, old.name, param.name
                ));
            }
            if is_reaper(&param.name) {
                let expected = REAPER_CONTROLS
                    .iter()
                    .find(|(name, _)| *name == param.name)
                    .unwrap()
                    .1;
                let unique = reaper
                    .iter()
                    .any(|(name, _, index)| *name == param.name && *index == param.index);
                if !unique || binding.widget != layout.widget_count || binding.gesture != expected {
                    diagnostics.errors.push(format!(
                        "{prefix}: invalid or ambiguous reserved control {}",
                        param.name
                    ));
                }
            } else if binding.widget == layout.widget_count {
                diagnostics.errors.push(format!(
                    "{prefix}: rightmost widget is reserved for REAPER controls"
                ));
            }
            if binding.gesture.is_click() && kind(param) == Kind::Continuous {
                diagnostics.errors.push(format!(
                    "{prefix}: continuous parameter {} ({}) cannot be assigned to a click",
                    param.index, param.name
                ));
            }
            if (binding.ring.is_some() || binding.accel.is_some())
                && (kind(param) != Kind::Continuous || binding.gesture.is_click())
            {
                diagnostics.errors.push(format!(
                    "{prefix}: ring and accel overrides require a continuous turn"
                ));
            }
            if binding.label.as_ref().is_some_and(|label| label.is_empty()) {
                diagnostics
                    .warnings
                    .push(format!("{prefix}: empty label for {}", param.name));
            }
            used.insert(param.index);
        }
        for (name, gesture, index) in &reaper {
            if !page.assignments.iter().any(|binding| {
                binding.widget == layout.widget_count
                    && binding.gesture == *gesture
                    && binding.param == *index
            }) {
                let message = format!(
                    "page {}: {name} is not assigned to its reserved slot",
                    page_index + 1
                );
                if original.get(index).is_some_and(|param| param.name == *name) {
                    diagnostics.errors.push(message);
                } else {
                    diagnostics.warnings.push(message);
                }
            }
        }
    }
    for param in &fx.params {
        if !is_reaper(&param.name) && !used.contains(&param.index) {
            diagnostics.warnings.push(format!(
                "unassigned parameter {} ({})",
                param.index, param.name
            ));
        }
        if param
            .presumed_enum_values
            .iter()
            .any(|choice| choice.name.to_ascii_lowercase().contains("deprecated"))
        {
            diagnostics.warnings.push(format!(
                "parameter {} ({}) contains enum choices marked deprecated; review them",
                param.index, param.name
            ));
        }
    }
    if layout.pages.len() > 1 {
        diagnostics
            .warnings
            .push(format!("layout has {} pages", layout.pages.len()));
    }
    diagnostics
}

/// A readable name and stable identifier; callers must reject collisions.
pub fn filename(fx_name: &str) -> String {
    let mut slug = String::new();
    for ch in fx_name.chars() {
        if slug.len() >= 48 {
            break;
        }
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.ends_with('_') && !slug.is_empty() {
            slug.push('_');
        }
    }
    let mut id = 14_695_981_039_346_656_037u64;
    for byte in fx_name.as_bytes() {
        id = (id ^ u64::from(*byte)).wrapping_mul(1_099_511_628_211);
    }
    format!("fx_{}_{id:016x}.yaml", slug.trim_end_matches('_'))
}
