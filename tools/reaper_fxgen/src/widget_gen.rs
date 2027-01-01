use super::{
    apply_keyword_suffix, format_code, make_unique, pascal_to_snake, rust_keywords, Fx, FxParam,
    ParamKind,
};
use reaper_fxgen::layout::{self, Accel, Assignment, Gesture, Layout, Ring};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

struct Selected<'a> {
    fx: &'a Fx,
    layout: Layout,
    module: String,
    custom_rust: bool,
}

fn read_layout(path: &Path) -> Result<Layout, String> {
    let data = fs::read_to_string(path)
        .map_err(|error| format!("reading layout {}: {error}", path.display()))?;
    serde_yaml::from_str(&data)
        .map_err(|error| format!("parsing layout {}: {error}", path.display()))
}

fn check_layout(layout: &Layout, source: &layout::Fx, path: &Path) -> Result<(), String> {
    let diagnostics = layout::validate(layout, source);
    for warning in diagnostics.warnings {
        eprintln!(
            "warning: validating layout {} for {:?}: {warning}",
            path.display(),
            source.fx_name
        );
    }
    if diagnostics.errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "validating layout {} for {:?}: {}",
            path.display(),
            source.fx_name,
            diagnostics.errors.join("; ")
        ))
    }
}

pub(super) fn regular_file_exists(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => Ok(true),
        Ok(_) => Err(format!("{} is not a regular file", path.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("inspecting file {}: {error}", path.display())),
    }
}

pub(super) fn check_optional_dir(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(_) if path.is_dir() => Ok(()),
        Ok(_) => Err(format!(
            "checking directory {}: not a directory",
            path.display()
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("checking directory {}: {error}", path.display())),
    }
}

pub(super) fn generate(
    effects: &[Fx],
    source: &[layout::Fx],
    layouts: &Path,
    custom_layouts: &Path,
    output: &Path,
) -> Result<(), String> {
    if layouts == custom_layouts {
        return Err("generated and custom layout directories must differ".into());
    }
    let metadata = fs::metadata(layouts).map_err(|error| {
        format!(
            "inspecting generated layout directory {}: {error}",
            layouts.display()
        )
    })?;
    if !metadata.is_dir() {
        return Err(format!(
            "checking generated layouts: {} is not a layout directory",
            layouts.display()
        ));
    }
    check_optional_dir(custom_layouts)?;
    check_optional_dir(&output.join("custom"))?;
    if custom_layouts.is_dir() {
        let generated = fs::canonicalize(layouts).map_err(|error| {
            format!("resolving layout directory {}: {error}", layouts.display())
        })?;
        let custom = fs::canonicalize(custom_layouts).map_err(|error| {
            format!(
                "resolving custom layout directory {}: {error}",
                custom_layouts.display()
            )
        })?;
        if generated == custom {
            return Err("generated and custom layout directories must differ".into());
        }
    }

    let mut sources = HashMap::new();
    for fx in source {
        if sources.insert(fx.fx_name.as_str(), fx).is_some() {
            return Err(format!("duplicate FX name {:?}", fx.fx_name));
        }
    }
    let mut module_names = HashMap::new();
    let mut layout_names = HashMap::new();
    for fx in effects {
        let module = pascal_to_snake(&fx.repr);
        if rust_keywords().contains(&module.as_str()) {
            return Err(format!(
                "invalid FX module name {module:?} for {:?}",
                fx.fx_name
            ));
        }
        if let Some(other) = module_names.insert(module.clone(), &fx.fx_name) {
            return Err(format!(
                "duplicate FX module name {module:?} for {other:?} and {:?}",
                fx.fx_name
            ));
        }
        let filename = layout::filename(&fx.fx_name);
        if let Some(other) = layout_names.insert(filename.clone(), &fx.fx_name) {
            return Err(format!(
                "FX names {other:?} and {:?} produce the same layout filename",
                fx.fx_name
            ));
        }
    }

    let mut selected = Vec::new();
    for fx in effects {
        let module = pascal_to_snake(&fx.repr);
        let filename = layout::filename(&fx.fx_name);
        let source_fx = sources
            .get(fx.fx_name.as_str())
            .ok_or_else(|| format!("missing source FX {:?}", fx.fx_name))?;
        let generated_path = layouts.join(&filename);
        let generated = read_layout(&generated_path)
            .map_err(|error| format!("selecting layout for {:?}: {error}", fx.fx_name))?;
        check_layout(&generated, source_fx, &generated_path)?;
        let custom_path = custom_layouts.join(&filename);
        let chosen = if regular_file_exists(&custom_path)? {
            let custom = read_layout(&custom_path).map_err(|error| {
                format!("selecting custom layout for {:?}: {error}", fx.fx_name)
            })?;
            check_layout(&custom, source_fx, &custom_path)?;
            custom
        } else {
            generated
        };
        let custom_rust = regular_file_exists(&output.join("custom").join(format!("{module}.rs")))?;
        selected.push(Selected {
            fx,
            layout: chosen,
            module,
            custom_rust,
        });
    }

    let generated_dir = output.join("generated");
    fs::create_dir_all(&generated_dir).map_err(|error| {
        format!(
            "creating widget output directory {}: {error}",
            generated_dir.display()
        )
    })?;
    let metadata = fs::symlink_metadata(&generated_dir).map_err(|error| {
        format!(
            "inspecting widget output directory {}: {error}",
            generated_dir.display()
        )
    })?;
    if !metadata.file_type().is_dir() {
        return Err(format!(
            "{} is not a regular directory",
            generated_dir.display()
        ));
    }
    let custom_dir = output.join("custom");
    if custom_dir.is_dir() {
        let generated = fs::canonicalize(&generated_dir).map_err(|error| {
            format!(
                "resolving widget output directory {}: {error}",
                generated_dir.display()
            )
        })?;
        let custom = fs::canonicalize(&custom_dir).map_err(|error| {
            format!(
                "resolving custom widget directory {}: {error}",
                custom_dir.display()
            )
        })?;
        if generated == custom {
            return Err("generated and custom Rust directories must differ".into());
        }
    }

    let mut files: Vec<(PathBuf, String)> = Vec::new();
    let mut registry = String::new();
    writeln!(registry, "// Generated by reaper_fxgen; do not edit.").unwrap();
    for item in &selected {
        let dir = if item.custom_rust {
            "custom"
        } else {
            "generated"
        };
        writeln!(
            registry,
            "#[path = {path:?}] pub mod {module};",
            path = format!("{dir}/{}.rs", item.module),
            module = item.module,
        )
        .unwrap();
        files.push((
            generated_dir.join(format!("{}.rs", item.module)),
            render(item.fx, &item.layout, &item.module).map_err(|error| {
                format!(
                    "generating widget module for {:?}: {error}",
                    item.fx.fx_name
                )
            })?,
        ));
    }
    writeln!(
        registry,
        "pub fn page_count(fx_name: &str) -> Option<usize> {{ match fx_name {{"
    )
    .unwrap();
    for item in &selected {
        writeln!(
            registry,
            "{:?} => Some({}::PAGE_COUNT),",
            item.fx.fx_name, item.module
        )
        .unwrap();
    }
    writeln!(registry, "_ => None, }} }}").unwrap();
    writeln!(registry, "pub fn create_page(fx_name: &str, page: usize) -> Option<Box<dyn crate::modes::plugin_widget_bank::PluginWidgetBank>> {{ match fx_name {{").unwrap();
    for item in &selected {
        writeln!(
            registry,
            "{:?} => {}::create_page(page),",
            item.fx.fx_name, item.module
        )
        .unwrap();
    }
    writeln!(registry, "_ => None, }} }}").unwrap();
    let registry_path = output.join("mod.rs");
    let registry = format_code(&registry).map_err(|error| {
        format!(
            "formatting widget registry {}: {error}",
            registry_path.display()
        )
    })?;
    files.push((registry_path, registry));
    for (path, _) in &files {
        regular_file_exists(path)
            .map_err(|error| format!("checking widget output {}: {error}", path.display()))?;
    }
    for (path, contents) in files {
        fs::write(&path, contents)
            .map_err(|error| format!("writing widget output {}: {error}", path.display()))?;
    }
    Ok(())
}

fn type_name(param: &FxParam) -> &str {
    match &param.kind {
        ParamKind::Continuous => &param.repr,
        ParamKind::Toggle { enum_name, .. } | ParamKind::Enum { enum_name, .. } => enum_name,
    }
}

// Unlike module names, fields also split words after digits: Comp1Type -> comp1_type.
fn field_name(type_name: &str) -> String {
    let chars: Vec<char> = type_name.chars().collect();
    let mut name = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 && c.is_ascii_uppercase() {
            let prev = chars[i - 1];
            let ends_acronym =
                prev.is_ascii_uppercase() && chars.get(i + 1).is_some_and(char::is_ascii_lowercase);
            if prev.is_ascii_lowercase() || prev.is_ascii_digit() || ends_acronym {
                name.push('_');
            }
        }
        name.push(c.to_ascii_lowercase());
    }
    apply_keyword_suffix(&name)
}

// Named after the normal-turn parameter, falling back to any other assignment.
fn widget_name(
    assignments: &[&Assignment],
    params: &HashMap<&str, &FxParam>,
    used: &mut HashSet<String>,
) -> Result<String, String> {
    let assignment = [
        Gesture::Normal,
        Gesture::Shift,
        Gesture::Click,
        Gesture::ShiftClick,
    ]
    .iter()
    .find_map(|gesture| assignments.iter().find(|a| a.gesture == *gesture))
    .ok_or_else(|| "cannot name a widget with no assignments".to_string())?;
    let param = params
        .get(assignment.param.as_str())
        .ok_or_else(|| format!("missing generated FX parameter {:?}", assignment.param))?;
    Ok(make_unique(format!("{}Widget", param.repr), used))
}

fn is_float_toggle(param: &FxParam) -> bool {
    matches!(param.name.as_str(), "ReaperBypass" | "ReaperDelta")
        && matches!(param.kind, ParamKind::Continuous)
}

fn binding_kind(param: &FxParam) -> &'static str {
    if is_float_toggle(param) {
        "toggle"
    } else {
        match param.kind {
            ParamKind::Continuous => "continuous",
            ParamKind::Toggle { .. } => "toggle",
            ParamKind::Enum { .. } => "enum",
        }
    }
}

fn initial_value(param: &FxParam) -> Result<String, String> {
    match &param.kind {
        ParamKind::Continuous => Ok("0.0".into()),
        ParamKind::Toggle {
            enum_name,
            true_repr,
            ..
        } => Ok(format!("fx::{enum_name}::{true_repr}")),
        ParamKind::Enum {
            enum_name,
            variants,
        } => variants
            .first()
            .map(|variant| format!("fx::{enum_name}::{}", variant.repr))
            .ok_or_else(|| format!("{}: enum has no values", param.name)),
    }
}

fn gesture_name(gesture: Gesture) -> &'static str {
    match gesture {
        Gesture::Normal => "normal",
        Gesture::Shift => "shift",
        Gesture::Click => "click",
        Gesture::ShiftClick => "shift_click",
    }
}

fn render(fx: &Fx, layout: &Layout, module: &str) -> Result<String, String> {
    let params: HashMap<_, _> = fx
        .params
        .iter()
        .map(|param| (param.name.as_str(), param))
        .collect();
    let mut code = String::new();
    writeln!(
        code,
        "// Generated by reaper_fxgen; copy to custom before editing."
    )
    .unwrap();
    writeln!(code, "use crate::fx::params::{module} as fx;").unwrap();
    writeln!(
        code,
        "use crate::modes::bound_param::{{BoundParam, TryExtractImpl}};"
    )
    .unwrap();
    writeln!(code, "use crate::modes::plugin_widget_bank::{{ParamEdit, PluginWidgetBank, TypedPluginWidgetBank}};").unwrap();
    writeln!(
        code,
        "use crate::widget::{{Layer, Widget, WidgetBase, WidgetView, WidgetViewBuilder}};"
    )
    .unwrap();
    writeln!(code, "use crate::track;").unwrap();
    writeln!(
        code,
        "use widget_macros::{{gesture_bindings, upstream_bindings}};"
    )
    .unwrap();
    writeln!(
        code,
        "#[derive(Clone, Debug)] struct Message(BoundParam<fx::Param>);"
    )
    .unwrap();
    writeln!(code, "impl From<fx::Param> for Message {{ fn from(param: fx::Param) -> Self {{ Self(BoundParam::raw_only(param)) }} }}").unwrap();
    writeln!(code, "impl TryExtractImpl<fx::Param> for Message {{ fn try_extract_impl(&self) -> Option<BoundParam<fx::Param>> {{ Some(self.0.clone()) }} }}").unwrap();
    writeln!(code, "fn decode(msg: &track::FXParamValue) -> Option<Message> {{ Some(Message(BoundParam::with_formatted(fx::decode_trackmsg(msg.clone())?, msg.formatted_value.clone()))) }}").unwrap();
    writeln!(code, "fn encode(msg: Message) -> ParamEdit {{ match fx::encode_trackmsg(uuid::Uuid::nil(), 0, msg.0.raw) {{ track::TrackMsg::FXParamValue(value) => ParamEdit {{ param_index: value.param_index, value: value.value }}, _ => unreachable!(\"FX encoder must return FXParamValue\"), }} }}").unwrap();
    if layout.pages.iter().flat_map(|p| &p.assignments).any(|a| {
        params
            .get(a.param.as_str())
            .is_some_and(|p| is_float_toggle(p))
    }) {
        writeln!(code, "trait NormalizedToggle {{ fn next(self) -> Self; }}").unwrap();
        writeln!(code, "impl NormalizedToggle for f32 {{ fn next(self) -> Self {{ if self >= 0.5 {{ 0.0 }} else {{ 1.0 }} }} }}").unwrap();
    }
    let mut used_names = HashSet::new();
    let mut page_widgets = Vec::new();
    for page in &layout.pages {
        let mut names = Vec::new();
        for widget in 1..=layout.widget_count {
            let assignments: Vec<_> = page
                .assignments
                .iter()
                .filter(|a| a.widget == widget)
                .collect();
            if assignments.is_empty() {
                names.push(None);
            } else {
                let name = widget_name(&assignments, &params, &mut used_names)?;
                render_widget(&mut code, &name, &assignments, &params)?;
                names.push(Some(name));
            }
        }
        page_widgets.push(names);
    }
    writeln!(
        code,
        "pub const PAGE_COUNT: usize = {};",
        layout.pages.len()
    )
    .unwrap();
    writeln!(
        code,
        "pub fn create_page(page: usize) -> Option<Box<dyn PluginWidgetBank>> {{"
    )
    .unwrap();
    writeln!(
        code,
        "let mut bank = TypedPluginWidgetBank::new(decode, encode); match page {{"
    )
    .unwrap();
    for (page, names) in page_widgets.iter().enumerate() {
        writeln!(code, "{page} => {{").unwrap();
        for name in names {
            if let Some(name) = name {
                writeln!(code, "bank.push(WidgetBase::from({name}::new()));").unwrap();
            } else {
                writeln!(code, "bank.skip();").unwrap();
            }
        }
        writeln!(code, "}},").unwrap();
    }
    writeln!(code, "_ => return None, }} Some(Box::new(bank)) }}").unwrap();
    format_code(&code).map_err(|error| format!("formatting generated widgets: {error}"))
}

fn render_widget(
    code: &mut String,
    name: &str,
    assignments: &[&Assignment],
    params: &HashMap<&str, &FxParam>,
) -> Result<(), String> {
    let mut fields = BTreeMap::new();
    for assignment in assignments {
        let param = params
            .get(assignment.param.as_str())
            .ok_or_else(|| format!("missing generated FX parameter {:?}", assignment.param))?;
        fields.insert(param.index, *param);
    }
    let mut used_fields = HashSet::new();
    let field_names: HashMap<_, _> = fields
        .values()
        .map(|param| {
            let name = make_unique(field_name(type_name(param)), &mut used_fields);
            (param.index, name)
        })
        .collect();
    let field = |param: &FxParam| field_names[&param.index].as_str();
    writeln!(code, "struct {name} {{").unwrap();
    for param in fields.values() {
        writeln!(code, "{}: fx::{},", field(param), type_name(param)).unwrap();
    }
    writeln!(
        code,
        "}} impl Widget for {name} {{ type UpstreamMsg = Message;"
    )
    .unwrap();
    writeln!(code, "fn new() -> (Self, WidgetView) {{ (Self {{").unwrap();
    for param in fields.values() {
        writeln!(code, "{}: {},", field(param), initial_value(param)?).unwrap();
    }
    writeln!(
        code,
        "}}, WidgetViewBuilder::new().starting_layer(Layer::Normal)"
    )
    .unwrap();
    for assignment in assignments {
        let method = match assignment.gesture {
            Gesture::Normal => "line1_normal",
            Gesture::Shift => "line1_shift",
            Gesture::Click => "line2_normal",
            Gesture::ShiftClick => "line2_shift",
        };
        let label = assignment
            .name_override
            .as_deref()
            .unwrap_or(&assignment.param);
        writeln!(code, ".{method}({label:?})").unwrap();
    }
    writeln!(code, ".build()) }}").unwrap();
    if !assignments.is_empty() {
        writeln!(code, "    gesture_bindings! {{").unwrap();
        for assignment in assignments {
            let param = params[assignment.param.as_str()];
            let gesture = gesture_name(assignment.gesture);
            let kind = binding_kind(param);
            write!(
                code,
                "        {gesture} => {kind} {}: fx::Param::{}",
                field(param),
                param.repr
            )
            .unwrap();
            if let Some(accel) = assignment.accel {
                let accel = match accel {
                    Accel::Left => "left",
                    Accel::Center => "center_normalized",
                };
                write!(code, " {{ accel: {accel} }}").unwrap();
            }
            writeln!(code, ",").unwrap();
        }
        writeln!(code, "    }}\n    upstream_bindings! {{\n        state {{").unwrap();
        for param in fields.values() {
            writeln!(
                code,
                "            fx::Param::{} => {},",
                param.repr,
                field(param)
            )
            .unwrap();
        }
        writeln!(code, "        }}").unwrap();
        for (layer, gestures) in [
            ("normal", [Gesture::Normal, Gesture::Click]),
            ("shift", [Gesture::Shift, Gesture::ShiftClick]),
        ] {
            writeln!(code, "        {layer} {{").unwrap();
            for assignment in assignments.iter().filter(|a| gestures.contains(&a.gesture)) {
                let param = params[assignment.param.as_str()];
                let is_turn = matches!(assignment.gesture, Gesture::Normal | Gesture::Shift);
                let line = if is_turn { "line1" } else { "line2" };
                let controls_ring =
                    is_turn || !assignments.iter().any(|a| a.gesture == gestures[0]);
                if controls_ring {
                    let mode = match assignment.ring.unwrap_or(Ring::FromLeft) {
                        Ring::FromLeft => "FromLeft",
                        Ring::FromCenter => "FromCenter",
                        Ring::Point => "Point",
                        Ring::Width => "Width",
                    };
                    let normalized = if matches!(assignment.ring, Some(Ring::FromCenter)) {
                        ", normalized: true"
                    } else {
                        ""
                    };
                    let value_method = if matches!(param.kind, ParamKind::Continuous) {
                        ""
                    } else {
                        ", value: to_raw"
                    };
                    writeln!(
                        code,
                        "            ring => fx::Param::{} {{ mode: {mode}{normalized}{value_method} }},",
                        param.repr
                    )
                    .unwrap();
                }
                if is_turn {
                    writeln!(code, "            {line} => fx::Param::{},", param.repr).unwrap();
                } else {
                    writeln!(code, "            {line} => fx::Param::{} {{ duration: std::time::Duration::from_secs(2) }},", param.repr).unwrap();
                }
            }
            writeln!(code, "        }}").unwrap();
        }
        writeln!(code, "    }}").unwrap();
    }
    writeln!(code, "}}").unwrap();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_generated_fields_and_widgets() {
        for (ty, field) in [
            ("HIGHFreq", "high_freq"),
            ("Comp1Type", "comp1_type"),
            ("_1176Mode", "_1176_mode"),
            ("Type", "type_"),
        ] {
            assert_eq!(field_name(ty), field);
        }
    }
}
