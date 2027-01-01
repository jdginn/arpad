use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PluginType {
    VST,
    AU,
    AAX,
    LV2,
    CLAP,
    Container,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DeveloperName {
    Apple,
    Airwindows,
    Cockos,
    Unknown,
}

pub fn split_fx_name(input: &str) -> (String, PluginType, DeveloperName) {
    let s = input.trim();
    if s == "Container" {
        return (
            "Container".to_string(),
            PluginType::Container,
            DeveloperName::Unknown,
        );
    }

    let (plugin_type, rest) = if let Some((prefix, rest)) = s.split_once(':') {
        let plugin_type = match prefix.trim() {
            "VST" | "VST3" => PluginType::VST,
            "AU" | "AUi" => PluginType::AU,
            "AAX" => PluginType::AAX,
            "LV2" => PluginType::LV2,
            "CLAP" => PluginType::CLAP,
            "Container" => PluginType::Container,
            other => PluginType::Other(other.to_string()),
        };
        (plugin_type, rest.trim())
    } else {
        (PluginType::Other(String::new()), s)
    };

    let (name, developer) = if let Some(stripped) = rest.strip_suffix(')') {
        if let Some(open_paren) = stripped.rfind('(') {
            let developer = match stripped[open_paren + 1..].trim() {
                "Apple" => Some(DeveloperName::Apple),
                "Airwindows" => Some(DeveloperName::Airwindows),
                "Cockos" => Some(DeveloperName::Cockos),
                _ => None,
            };
            if let Some(developer) = developer {
                (stripped[..open_paren].trim_end().to_string(), developer)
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

pub fn read_allow_list(path: &Path) -> Result<HashSet<String>, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("reading allow-list {}: {error}", path.display()))?;
    Ok(contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| split_fx_name(line).0)
        .collect())
}
