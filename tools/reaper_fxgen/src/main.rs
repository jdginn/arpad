use clap::Parser;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod widget_gen;

#[derive(Parser)]
struct Cli {
    /// Path to the fx_dump yaml file
    spec: PathBuf,
    /// Optional path to a text file containing an allow‑list of FX base names to include
    #[clap(short, long)]
    allow_list: Option<PathBuf>,
    /// Root directory for FX parameter modules and their registry.
    #[clap(short, long, default_value = "src/fx/params")]
    out_dir: PathBuf,
    /// Generate widget banks instead of parameter modules.
    #[clap(long)]
    widgets: bool,
    /// Generate widget banks in this directory (also selects widget generation).
    #[clap(long)]
    widget_output_dir: Option<PathBuf>,
    /// Directory containing generated YAML layouts.
    #[clap(long)]
    layout_generated_dir: Option<PathBuf>,
    /// Directory containing optional custom YAML layouts.
    #[clap(long)]
    layout_custom_dir: Option<PathBuf>,
}

#[derive(Debug, Deserialize, Clone)]
struct RawFx {
    fx_name: String,
    #[serde(default)]
    params: Vec<RawFxParam>,
}

#[derive(Debug, Deserialize, Clone)]
struct RawEnumValue {
    index: usize,
    name: String,
}

#[derive(Debug, Deserialize, Clone)]
struct RawFxParam {
    name: String,
    index: i32,
    min: f32,
    max: f32,
    #[serde(default)]
    is_toggle: bool,
    #[serde(default)]
    toggle_true_variant: Option<String>,
    #[serde(default)]
    toggle_false_variant: Option<String>,
    #[serde(default)]
    presumed_enum_values: Vec<RawEnumValue>,
}

#[derive(Debug, Clone)]
struct Fx {
    fx_name: String,
    repr: String,
    params: Vec<FxParam>,
    plugin_type: PluginType,
    developer: DeveloperName,
}

#[derive(Debug, Clone, PartialEq)]
struct FxParam {
    name: String,
    repr: String,
    index: i32,
    min: f32,
    max: f32,
    kind: ParamKind,
}

#[derive(Debug, Clone, PartialEq)]
enum ParamKind {
    Continuous,
    Toggle {
        enum_name: String,
        true_repr: String,
        false_repr: String,
    },
    Enum {
        enum_name: String,
        variants: Vec<EnumVariant>,
    },
}

#[derive(Debug, Clone, PartialEq)]
struct EnumVariant {
    repr: String,
    raw_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum PluginType {
    VST,
    AU,
    AAX,
    LV2,
    CLAP,
    Container,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum DeveloperName {
    Apple,
    Airwindows,
    Cockos,
    Unknown,
}

fn plugin_type_from_prefix(prefix: &str) -> PluginType {
    match prefix {
        "VST" | "VST3" => PluginType::VST,
        "AU" | "AUi" => PluginType::AU,
        "AAX" => PluginType::AAX,
        "LV2" => PluginType::LV2,
        "CLAP" => PluginType::CLAP,
        "Container" => PluginType::Container,
        other => PluginType::Other(other.to_string()),
    }
}

fn developer_from_str(s: &str) -> Option<DeveloperName> {
    Some(match s {
        "Apple" => DeveloperName::Apple,
        "Airwindows" => DeveloperName::Airwindows,
        "Cockos" => DeveloperName::Cockos,
        _ => return None,
    })
}

fn split_fx_name(input: &str) -> (String, PluginType, DeveloperName) {
    let s = input.trim();

    if s == "Container" {
        return (
            "Container".to_string(),
            PluginType::Container,
            DeveloperName::Unknown,
        );
    }

    let (plugin_type, rest) = if let Some((prefix, rest)) = s.split_once(':') {
        (plugin_type_from_prefix(prefix.trim()), rest.trim())
    } else {
        (PluginType::Other(String::new()), s)
    };

    let (name, developer) = if let Some(stripped) = rest.strip_suffix(')') {
        if let Some(open_paren) = stripped.rfind('(') {
            let dev_candidate = stripped[open_paren + 1..].trim();
            if let Some(dev) = developer_from_str(dev_candidate) {
                let name = stripped[..open_paren].trim_end().to_string();
                (name, dev)
            } else {
                (rest.to_string(), DeveloperName::Unknown)
            }
        } else {
            (rest.to_string(), DeveloperName::Unknown)
        }
    } else {
        (rest.to_string(), DeveloperName::Unknown)
    };

    (name, plugin_type, developer)
}

fn params_equal(p1: &[FxParam], p2: &[RawFxParam]) -> bool {
    if p1.len() != p2.len() {
        return false;
    }
    for (param1, param2) in p1.iter().zip(p2.iter()) {
        if param1.name != param2.name
            || param1.index != param2.index
            || (param1.min - param2.min).abs() > f32::EPSILON
            || (param1.max - param2.max).abs() > f32::EPSILON
        {
            return false;
        }
    }
    true
}

fn plugin_type_suffix(pt: &PluginType) -> &'static str {
    match pt {
        PluginType::VST => "VST",
        PluginType::AU => "AU",
        PluginType::AAX => "AAX",
        PluginType::LV2 => "LV2",
        PluginType::CLAP => "CLAP",
        PluginType::Container => "Container",
        PluginType::Other(_) => "Other",
    }
}

fn rust_keywords() -> &'static [&'static str] {
    &[
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
        "for", "gen", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
        "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
        "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box",
        "do", "final", "macro", "override", "priv", "try", "typeof", "unsized", "virtual", "yield",
    ]
}

fn apply_keyword_suffix(ident: &str) -> String {
    if rust_keywords().contains(&ident) {
        format!("{ident}_")
    } else {
        ident.to_string()
    }
}

fn make_unique(base: String, used: &mut HashSet<String>) -> String {
    if used.insert(base.clone()) {
        return base;
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{base}{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}

fn sanitize_enum(input: &str) -> String {
    let s = input.trim();

    if s == "-" {
        return "Minus".to_string();
    }
    if s == "+" {
        return "Plus".to_string();
    }

    let mut no_parens = String::with_capacity(s.len());
    let mut depth: usize = 0;
    for ch in s.chars() {
        match ch {
            '(' => depth = depth.saturating_add(1),
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => no_parens.push(ch),
            _ => {}
        }
    }

    let mut out = String::new();
    let mut new_word = true;

    // FIX: tokenize from no_parens (not s)
    for ch in no_parens.chars() {
        if ch.is_ascii_alphanumeric() {
            if new_word {
                out.extend(ch.to_uppercase());
                new_word = false;
            } else {
                out.push(ch);
            }
        } else {
            new_word = true;
        }
    }

    if out.is_empty() {
        out = "Unnamed".to_string();
    }

    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }

    apply_keyword_suffix(&out)
}

fn pascal_to_snake(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 8);

    for i in 0..chars.len() {
        let c = chars[i];
        let prev = i.checked_sub(1).map(|j| chars[j]);
        let next = if i + 1 < chars.len() {
            Some(chars[i + 1])
        } else {
            None
        };

        let is_boundary = c.is_uppercase()
            && i > 0
            && match (prev, next) {
                (Some(p), Some(n)) => p.is_lowercase() || (p.is_uppercase() && n.is_lowercase()),
                (Some(p), None) => p.is_lowercase(),
                _ => false,
            };

        if is_boundary {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }

    apply_keyword_suffix(&out)
}

fn build_param_kind(param: &RawFxParam, used_type_names: &mut HashSet<String>) -> ParamKind {
    if param.is_toggle {
        return ParamKind::Toggle {
            enum_name: format!(
                "{}",
                make_unique(sanitize_enum(&param.name), used_type_names)
            ),
            true_repr: param
                .toggle_true_variant
                .as_ref()
                .map(|s| sanitize_enum(s))
                .unwrap_or_else(|| "On".to_string()),
            false_repr: param
                .toggle_false_variant
                .as_ref()
                .map(|s| sanitize_enum(s))
                .unwrap_or_else(|| "Off".to_string()),
        };
    }

    if !param.presumed_enum_values.is_empty() {
        let base_enum_name = sanitize_enum(&param.name);
        let enum_name = make_unique(base_enum_name, used_type_names);

        let mut used_variants = HashSet::new();
        let mut values = param.presumed_enum_values.clone();
        values.sort_by_key(|v| v.index);

        let variants = values
            .into_iter()
            .map(|v| {
                let variant_base = sanitize_enum(&v.name);
                let repr = make_unique(variant_base, &mut used_variants);
                EnumVariant {
                    repr,
                    raw_index: v.index,
                }
            })
            .collect();

        return ParamKind::Enum {
            enum_name,
            variants,
        };
    }

    ParamKind::Continuous
}

fn process_yaml_fx(
    raw_yaml_fx_list: Vec<RawFx>,
    allow_names: Option<HashSet<String>>,
) -> Result<Vec<Fx>, String> {
    let mut plugin_names: HashMap<String, HashMap<PluginType, Fx>> = HashMap::new();

    for raw_fx in &raw_yaml_fx_list {
        let (base_name, plugin_type, developer) = split_fx_name(&raw_fx.fx_name);

        if let Some(allowed) = &allow_names {
            if !allowed.contains(&base_name) {
                continue;
            }
        }

        let base_repr = sanitize_enum(&base_name);
        let per_name = plugin_names.entry(base_name.clone()).or_default();

        let needs_disambiguation = per_name
            .values()
            .any(|existing| !params_equal(&existing.params, &raw_fx.params));

        if let Some(existing) = per_name.get(&plugin_type) {
            return Err(format!(
                "duplicate plugin type {plugin_type:?} for base name {base_name:?}: {:?} and {:?}",
                existing.fx_name, raw_fx.fx_name
            ));
        }

        if needs_disambiguation {
            for fx in per_name.values_mut() {
                fx.repr = format!("{}_{}", base_repr, plugin_type_suffix(&fx.plugin_type));
            }
        }

        use std::collections::hash_map::Entry;
        match per_name.entry(plugin_type.clone()) {
            Entry::Vacant(v) => {
                let repr = if needs_disambiguation {
                    format!("{}_{}", base_repr, plugin_type_suffix(&plugin_type))
                } else {
                    base_repr.clone()
                };

                let mut used_param_names = HashSet::new();
                let mut used_type_names = HashSet::new();

                let mut raw_params = raw_fx.params.clone();
                raw_params.sort_by_key(|p| p.index);

                let params = raw_params
                    .into_iter()
                    .map(|p| {
                        let param_base = sanitize_enum(&p.name);
                        let param_repr = make_unique(param_base, &mut used_param_names);
                        let kind = build_param_kind(&p, &mut used_type_names);
                        if matches!(kind, ParamKind::Continuous) {
                            used_type_names.insert(param_repr.clone());
                        }
                        FxParam {
                            name: p.name,
                            repr: param_repr,
                            index: p.index,
                            min: p.min,
                            max: p.max,
                            kind,
                        }
                    })
                    .collect();

                v.insert(Fx {
                    fx_name: raw_fx.fx_name.clone(),
                    repr,
                    params,
                    plugin_type,
                    developer,
                });
            }
            Entry::Occupied(_) => {}
        }
    }

    let mut out: Vec<Fx> = plugin_names
        .into_values()
        .flat_map(|type_map| type_map.into_values())
        .collect();

    out.sort_by(|a, b| a.repr.cmp(&b.repr));
    Ok(out)
}

fn write_name_fn(code: &mut String, yaml_fx: &Fx) {
    writeln!(code, "pub const FX_NAME: &str = {:?};\n", yaml_fx.fx_name).unwrap();
}

fn write_param_type_for_continuous(code: &mut String, param: &FxParam) {
    // writeln!(code, "#[derive(Debug, Clone, Copy, PartialEq)]").unwrap();
    writeln!(code, "pub type {} = f32;", param.repr).unwrap();
    writeln!(code, "").unwrap();
    // writeln!(code, "impl Kind for {} {{", param.repr).unwrap();
    // writeln!(code, "    fn kind(&self) -> ParamKind {{").unwrap();
    // writeln!(code, "        ParamKind::Continuous").unwrap();
    // writeln!(code, "    }}").unwrap();
    // writeln!(code, "}}").unwrap();
    // writeln!(code, "").unwrap();
}

fn write_param_enums_for_enum(code: &mut String, param: &FxParam) {
    if let ParamKind::Enum {
        enum_name,
        variants,
    } = &param.kind
    {
        let last_index = variants
            .iter()
            .map(|variant| variant.raw_index)
            .max()
            .unwrap_or(0);
        writeln!(code, "#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]").unwrap();
        writeln!(code, "pub enum {} {{", enum_name).unwrap();
        for v in variants {
            writeln!(code, "    {},", v.repr).unwrap();
        }
        writeln!(code, "}}").unwrap();

        writeln!(code, "impl {} {{", enum_name).unwrap();
        writeln!(code, "pub fn to_raw(self) -> f32 {{").unwrap();
        writeln!(code, "    match self {{").unwrap();
        for v in variants {
            if last_index == 0 {
                writeln!(code, "        Self::{} => 0.0,", v.repr).unwrap();
            } else {
                writeln!(
                    code,
                    "        Self::{} => {}f32 / {}f32,",
                    v.repr, v.raw_index, last_index
                )
                .unwrap();
            }
        }
        writeln!(code, "    }}").unwrap();
        writeln!(code, "}}").unwrap();

        writeln!(code, "pub fn from_raw(value: f32) -> Option<Self> {{").unwrap();
        writeln!(
            code,
            "    if !value.is_finite() || !(0.0..=1.0).contains(&value) {{ return None; }}"
        )
        .unwrap();
        writeln!(
            code,
            "    let rounded = (value * {}f32).round() as isize;",
            last_index
        )
        .unwrap();
        writeln!(code, "    match rounded {{").unwrap();
        for v in variants {
            writeln!(
                code,
                "        {} => Some(Self::{}),",
                v.raw_index as isize, v.repr
            )
            .unwrap();
        }
        writeln!(code, "        _ => None,").unwrap();
        writeln!(code, "    }}").unwrap();
        writeln!(code, "}}").unwrap();
        writeln!(code, "}}\n").unwrap();
        writeln!(code, "impl Kind for {} {{", enum_name).unwrap();
        writeln!(code, "    fn kind(&self) -> ParamKind {{").unwrap();
        writeln!(code, "        ParamKind::Enum").unwrap();
        writeln!(code, "    }}").unwrap();
        writeln!(code, "}}").unwrap();
        writeln!(code, "").unwrap();
    }
}

fn write_param_enums_for_toggle(code: &mut String, param: &FxParam) {
    if let ParamKind::Toggle {
        enum_name,
        true_repr,
        false_repr,
    } = &param.kind
    {
        writeln!(code, "#[derive(Debug, Clone, Copy, PartialEq, RotaryEnum)]").unwrap();
        writeln!(code, "pub enum {} {{", enum_name).unwrap();
        writeln!(code, "    {},", true_repr).unwrap();
        writeln!(code, "    {},", false_repr).unwrap();
        writeln!(code, "}}").unwrap();

        writeln!(code, "impl {} {{", enum_name).unwrap();
        writeln!(code, "pub fn to_raw(self) -> f32 {{").unwrap();
        writeln!(code, "    match self {{").unwrap();
        writeln!(code, "        Self::{} => 0.0,", true_repr).unwrap();
        writeln!(code, "        Self::{} => 1.0,", false_repr).unwrap();
        writeln!(code, "    }}").unwrap();
        writeln!(code, "}}").unwrap();

        writeln!(code, "pub fn from_raw(value: f32) -> Self {{").unwrap();
        writeln!(
            code,
            "    if value >= 0.5 {{ Self::{} }} else {{ Self::{} }}",
            false_repr, true_repr,
        )
        .unwrap();
        writeln!(code, "}}").unwrap();
        writeln!(code, "}}\n").unwrap();
        writeln!(code, "impl Kind for {} {{", enum_name).unwrap();
        writeln!(code, "    fn kind(&self) -> ParamKind {{").unwrap();
        writeln!(code, "        ParamKind::Toggle").unwrap();
        writeln!(code, "    }}").unwrap();
        writeln!(code, "}}").unwrap();
        writeln!(code, "").unwrap();
    }
}

fn write_param_types(code: &mut String, yaml_fx: &Fx) {
    for param in &yaml_fx.params {
        match &param.kind {
            ParamKind::Continuous => write_param_type_for_continuous(code, param),
            ParamKind::Toggle { .. } => write_param_enums_for_toggle(code, param),
            ParamKind::Enum { .. } => write_param_enums_for_enum(code, param),
        }
    }
}

fn write_param_enum(code: &mut String, yaml_fx: &Fx) {
    writeln!(code, "#[derive(Debug, Clone, PartialEq)]").unwrap();
    writeln!(code, "pub enum Param {{").unwrap();

    for param in &yaml_fx.params {
        let ty = match &param.kind {
            ParamKind::Toggle { enum_name, .. } => enum_name.to_string(),
            ParamKind::Enum { enum_name, .. } => enum_name.clone(),
            ParamKind::Continuous => param.repr.to_string(),
        };
        writeln!(code, "{}({}),", param.repr, ty).unwrap();
    }

    writeln!(code, "}}").unwrap();
}

fn write_encode_trackmsg(code: &mut String, yaml_fx: &Fx) {
    writeln!(
        code,
        "pub fn encode_trackmsg(track_guid: Uuid, fx_index: i32, param: Param) -> track::TrackMsg {{"
    )
    .unwrap();
    writeln!(code, "match param {{").unwrap();

    for param in &yaml_fx.params {
        match &param.kind {
            ParamKind::Continuous => {
                writeln!(
                    code,
                    "        Param::{}(value) => track::FXParamValue {{",
                    param.repr
                )
                .unwrap();
                writeln!(code, "            track_guid,").unwrap();
                writeln!(code, "            fx_index,").unwrap();
                writeln!(code, "            param_index: {},", param.index).unwrap();
                writeln!(code, "            value: value,").unwrap();
                writeln!(code, "            formatted_value: None,").unwrap();
                writeln!(code, "        }}").unwrap();
                writeln!(code, "        .into(),").unwrap();
            }
            ParamKind::Toggle { .. } => {
                writeln!(
                    code,
                    "        Param::{}(value) => track::FXParamValue {{",
                    param.repr
                )
                .unwrap();
                writeln!(code, "            track_guid,").unwrap();
                writeln!(code, "            fx_index,").unwrap();
                writeln!(code, "            param_index: {},", param.index).unwrap();
                writeln!(code, "            value: value.to_raw(),").unwrap();
                writeln!(code, "            formatted_value: None,").unwrap();
                writeln!(code, "        }}").unwrap();
                writeln!(code, "        .into(),").unwrap();
            }
            ParamKind::Enum { .. } => {
                writeln!(
                    code,
                    "        Param::{}(value) => track::FXParamValue {{",
                    param.repr
                )
                .unwrap();
                writeln!(code, "            track_guid,").unwrap();
                writeln!(code, "            fx_index,").unwrap();
                writeln!(code, "            param_index: {},", param.index).unwrap();
                writeln!(code, "            value: value.to_raw(),").unwrap();
                writeln!(code, "            formatted_value: None,").unwrap();
                writeln!(code, "        }}").unwrap();
                writeln!(code, "        .into(),").unwrap();
            }
        }
    }

    writeln!(code, "    }}").unwrap();
    writeln!(code, "}}").unwrap();
}

fn write_decode_trackmsg(code: &mut String, yaml_fx: &Fx) {
    writeln!(
        code,
        "pub fn decode_trackmsg(msg: track::FXParamValue) -> Option<Param> {{"
    )
    .unwrap();
    writeln!(code, "    match msg.param_index {{").unwrap();

    for param in &yaml_fx.params {
        match &param.kind {
            ParamKind::Continuous => {
                writeln!(
                    code,
                    "        {} => Some(Param::{}(msg.value)),",
                    param.index, param.repr
                )
                .unwrap();
            }
            ParamKind::Toggle { enum_name, .. } => {
                writeln!(
                    code,
                    "        {} => Some(Param::{}({}::from_raw(msg.value))),",
                    param.index, param.repr, enum_name,
                )
                .unwrap();
            }
            ParamKind::Enum { enum_name, .. } => {
                writeln!(
                    code,
                    "        {} => if let Some(value) = {}::from_raw(msg.value) {{ Some(Param::{}(value)) }} else {{ None }},",
                    // "        {} => Some(Param::{}(BoundParam::<{}>{{raw: {}::from_raw(msg.value), formatted: msg.formatted_value}})),",
                    param.index, enum_name, param.repr
                )
                .unwrap();
            }
        }
    }

    writeln!(code, "        _ => None,").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code, "}}").unwrap();
}

fn write_adapter(code: &mut String, yaml_fx: &Fx) {
    writeln!(code, "pub struct Adapter {{}}").unwrap();
    writeln!(code, "").unwrap();
    writeln!(code, "impl FxAdapterTyped for Adapter {{").unwrap();
    writeln!(code, "    type Msg = Param;").unwrap();
    writeln!(code, "    fn id(&self) -> &'static str {{").unwrap();
    writeln!(code, "        FX_NAME").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code, "    fn fx_names(&self) -> &'static [&'static str] {{").unwrap();
    writeln!(code, "        &[FX_NAME]").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code, "    fn to_track_typed(&self, track: Uuid, fx_index: i32, msg: Self::Msg) -> Vec<track::TrackMsg> {{").unwrap();
    writeln!(code, "        vec![encode_trackmsg(track, fx_index, msg)]").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(
        code,
        "    fn from_track_typed(&self, msg: track::FXParamValue) -> Vec<Self::Msg> {{"
    )
    .unwrap();
    writeln!(code, "        if let Some(param) = decode_trackmsg(msg) {{").unwrap();
    writeln!(code, "            vec![param]").unwrap();
    writeln!(code, "        }} else {{").unwrap();
    writeln!(code, "            vec![]").unwrap();
    writeln!(code, "        }}").unwrap();
    writeln!(code, "    }}").unwrap();
    writeln!(code, "}}").unwrap();
}

fn write_imports(code: &mut String) {
    writeln!(code, "use uuid::Uuid;").unwrap();
    writeln!(code, "").unwrap();
    writeln!(
        code,
        "use crate::fx::channel_strip_adapters::FxAdapterTyped;"
    )
    .unwrap();
    writeln!(code, "use rotary_enum_derive::RotaryEnum;").unwrap();
    writeln!(code, "use crate::widget::EncoderTurn;").unwrap();
    writeln!(code, "use crate::track;").unwrap();
    writeln!(code, "use crate::modes::bound_param::{{Kind, ParamKind}};").unwrap();
}

fn write_fx_file_content(yaml_fx: &Fx) -> Result<String, String> {
    let mut code = String::new();
    write_imports(&mut code);
    writeln!(code).unwrap();

    // same body you currently emit inside module, but now at file scope
    write_name_fn(&mut code, yaml_fx);
    writeln!(code).unwrap();
    write_param_types(&mut code, yaml_fx);
    write_param_enum(&mut code, yaml_fx);
    write_encode_trackmsg(&mut code, yaml_fx);
    write_decode_trackmsg(&mut code, yaml_fx);
    write_adapter(&mut code, yaml_fx);

    format_code(&code).map_err(|error| format!("formatting FX {:?}: {error}", yaml_fx.fx_name))
}

fn write_mod_rs(out_dir: &Path, effects: &[Fx]) -> Result<(), String> {
    let mut code = String::new();
    write_imports(&mut code);
    writeln!(code).unwrap();

    for fx in effects {
        let module = pascal_to_snake(&fx.repr);
        let custom = out_dir.join("custom").join(format!("{module}.rs"));
        let dir = if widget_gen::regular_file_exists(&custom)? {
            "custom"
        } else {
            "generated"
        };
        writeln!(
            code,
            "#[path = {:?}] pub mod {module};",
            format!("{dir}/{module}.rs")
        )
        .unwrap();
    }
    writeln!(code).unwrap();

    writeln!(code, "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]").unwrap();
    writeln!(code, "pub enum FxId {{").unwrap();
    for fx in effects {
        writeln!(code, "    {},", fx.repr).unwrap();
    }
    writeln!(code, "}}").unwrap();

    let path = out_dir.join("mod.rs");
    let mod_rs = format_code(&code)
        .map_err(|error| format!("formatting FX module registry {}: {error}", path.display()))?;
    fs::write(&path, mod_rs)
        .map_err(|error| format!("writing FX module registry {}: {error}", path.display()))
}

fn format_code(code: &str) -> Result<String, String> {
    let mut rustfmt = Command::new("rustfmt")
        .arg("--emit")
        .arg("stdout")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("starting rustfmt: {error}"))?;

    let write_result = rustfmt
        .stdin
        .take()
        .ok_or_else(|| "opening rustfmt stdin: pipe unavailable".to_string())?
        .write_all(code.as_bytes());

    let output = rustfmt
        .wait_with_output()
        .map_err(|error| format!("waiting for rustfmt: {error}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "rustfmt failed ({}): {}",
            output.status,
            err.trim()
        ));
    }

    write_result.map_err(|error| format!("writing generated code to rustfmt: {error}"))?;
    String::from_utf8(output.stdout)
        .map_err(|error| format!("decoding rustfmt output as UTF-8: {error}"))
}

fn read_allow_list(path: &Path) -> Result<HashSet<String>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("reading allow-list {}: {error}", path.display()))?;
    let mut allow_names = HashSet::new();

    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, _, _) = split_fx_name(line);
        allow_names.insert(name);
    }

    Ok(allow_names)
}

fn collect_files_recursively(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    if !dir.exists() {
        return Ok(out);
    }

    for entry in fs::read_dir(dir)
        .map_err(|error| format!("listing output directory {}: {error}", dir.display()))?
    {
        let entry =
            entry.map_err(|error| format!("reading entry in {}: {error}", dir.display()))?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)
            .map_err(|error| format!("inspecting output entry {}: {error}", path.display()))?;
        if meta.file_type().is_symlink() {
            return Err(format!(
                "refusing symlink in output directory: {}",
                path.display()
            ));
        }
        if meta.is_dir() {
            out.extend(collect_files_recursively(&path)?);
        } else if meta.is_file() {
            out.push(path);
        }
    }
    Ok(out)
}

fn prompt_yes_no(prompt: &str) -> io::Result<bool> {
    print!("{prompt} [y/N]: ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let s = input.trim().to_ascii_lowercase();
    Ok(s == "y" || s == "yes")
}

fn prepare_output_directory(out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir)
        .map_err(|error| format!("creating output directory {}: {error}", out_dir.display()))?;

    let existing_files = collect_files_recursively(out_dir)?;
    if existing_files.is_empty() {
        return Ok(());
    }

    println!("Warning: about to delete the following files:");
    for p in &existing_files {
        println!("  {}", p.display());
    }

    if !prompt_yes_no("Are you sure you wish to continue?")
        .map_err(|error| format!("reading confirmation for {}: {error}", out_dir.display()))?
    {
        return Err(format!(
            "preparing output directory {}: aborted by user",
            out_dir.display()
        ));
    }

    for p in existing_files {
        fs::remove_file(&p)
            .map_err(|error| format!("removing output file {}: {error}", p.display()))?;
    }

    // optionally remove empty subdirs
    fn remove_empty_dirs(dir: &Path) -> Result<(), String> {
        for entry in fs::read_dir(dir)
            .map_err(|error| format!("listing output directory {}: {error}", dir.display()))?
        {
            let entry =
                entry.map_err(|error| format!("reading entry in {}: {error}", dir.display()))?;
            let p = entry.path();
            if p.is_dir() {
                remove_empty_dirs(&p)?;
                let mut entries = fs::read_dir(&p).map_err(|error| {
                    format!("listing output directory {}: {error}", p.display())
                })?;
                match entries.next() {
                    None => fs::remove_dir(&p).map_err(|error| {
                        format!("removing output directory {}: {error}", p.display())
                    })?,
                    Some(Err(error)) => {
                        return Err(format!("reading entry in {}: {error}", p.display()))
                    }
                    Some(Ok(_)) => {}
                }
            }
        }
        Ok(())
    }
    remove_empty_dirs(out_dir)?;

    Ok(())
}

fn run(cli: Cli) -> Result<(), String> {
    let yaml = fs::read_to_string(&cli.spec)
        .map_err(|error| format!("reading FX source {}: {error}", cli.spec.display()))?;
    let allow_names = cli.allow_list.as_deref().map(read_allow_list).transpose()?;

    let raw_fx_list: Vec<RawFx> = serde_yaml::from_str(&yaml)
        .map_err(|error| format!("parsing FX source {}: {error}", cli.spec.display()))?;
    let processed_fx_list = process_yaml_fx(raw_fx_list, allow_names)
        .map_err(|error| format!("processing FX source {}: {error}", cli.spec.display()))?;

    if cli.widgets || cli.widget_output_dir.is_some() {
        let source_fx: Vec<reaper_fxgen::layout::Fx> = serde_yaml::from_str(&yaml)
            .map_err(|error| format!("parsing layout source {}: {error}", cli.spec.display()))?;
        return widget_gen::generate(
            &processed_fx_list,
            &source_fx,
            cli.layout_generated_dir
                .as_deref()
                .unwrap_or_else(|| Path::new("src/fx/layouts/generated")),
            cli.layout_custom_dir
                .as_deref()
                .unwrap_or_else(|| Path::new("src/fx/layouts/custom")),
            cli.widget_output_dir
                .as_deref()
                .unwrap_or_else(|| Path::new("src/fx/widgets")),
        )
        .map_err(|error| format!("generating widget banks: {error}"));
    }

    if cli.layout_generated_dir.is_some() || cli.layout_custom_dir.is_some() {
        return Err("layout directories require --widgets or --widget-output-dir".into());
    }

    let mut module_names = HashMap::new();
    for fx in &processed_fx_list {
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
    }
    let generated_dir = cli.out_dir.join("generated");
    let custom_dir = cli.out_dir.join("custom");
    for path in [&generated_dir, &custom_dir] {
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.file_type().is_dir() => {}
            Ok(_) => return Err(format!("{} is not a regular directory", path.display())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("inspecting {}: {error}", path.display())),
        }
    }
    for fx in &processed_fx_list {
        let module = pascal_to_snake(&fx.repr);
        widget_gen::regular_file_exists(&custom_dir.join(format!("{module}.rs")))?;
    }
    widget_gen::regular_file_exists(&cli.out_dir.join("mod.rs"))?;
    prepare_output_directory(&generated_dir)?;

    for fx in &processed_fx_list {
        let module_name = pascal_to_snake(&fx.repr);
        let file_path = generated_dir.join(format!("{module_name}.rs"));
        let code = write_fx_file_content(fx)
            .map_err(|error| format!("generating FX module {}: {error}", file_path.display()))?;
        fs::write(&file_path, code).map_err(|error| {
            format!(
                "writing FX module {} for {:?}: {error}",
                file_path.display(),
                fx.fx_name
            )
        })?;
    }

    write_mod_rs(&cli.out_dir, &processed_fx_list)
}

fn main() {
    if let Err(error) = run(Cli::parse()) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_normalized_enum_and_toggle_conversions() {
        let input: Vec<RawFx> =
            serde_yaml::from_str(include_str!("../tests/fixtures/layout_fx.yaml")).unwrap();
        let effects = process_yaml_fx(input, None).unwrap();
        let fx = effects
            .iter()
            .find(|fx| fx.fx_name == "AU: MJUCjr (Klanghelm)")
            .unwrap();
        let mut code = String::new();
        write_param_types(&mut code, fx);
        assert!(code.contains("Self::Slow => 1f32 / 2f32"));
        assert!(code.contains("Self::Auto => 2f32 / 2f32"));
        assert!(code.contains("(value * 2f32).round() as isize"));
        assert!(code.contains("!(0.0..=1.0).contains(&value)"));
        assert!(code.contains("Self::On => 0.0"));
        assert!(code.contains("Self::Off => 1.0"));
        assert!(code.contains("if value >= 0.5 { Self::Off } else { Self::On }"));
    }

    #[test]
    fn parameter_type_and_variant_names_survive_sanitization_collisions() {
        assert_eq!(pascal_to_snake("Gen"), "gen_");
        let input: Vec<RawFx> = serde_yaml::from_str(
            r#"
- fx_name: "JS: Example"
  params:
  - {name: "Mode", index: 0, min: 0.0, max: 1.0}
  - name: "Mode!"
    index: 1
    min: 0.0
    max: 2.0
    presumed_enum_values:
    - {index: 0, name: "first"}
    - {index: 1, name: "second"}
    - {index: 2, name: "third"}
"#,
        )
        .unwrap();
        let fx = process_yaml_fx(input, None).unwrap().pop().unwrap();
        assert_eq!(fx.params[1].repr, "Mode2");
        assert!(
            matches!(&fx.params[1].kind, ParamKind::Enum { enum_name, .. } if enum_name == "Mode2")
        );
        let code = write_fx_file_content(&fx).unwrap();
        assert!(code.contains("pub type Mode = f32"));
        assert!(code.contains("pub enum Mode2"));
        assert!(code.contains("Mode2::from_raw(msg.value)"));
        assert!(code.contains("Some(Param::Mode2(value))"));
    }
}
