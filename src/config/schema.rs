use std::collections::HashMap;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::terminal::pane::SplitDirection;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
#[allow(clippy::enum_variant_names)]
pub enum Shell {
    #[default]
    Bash,
    Zsh,
    PowerShell,
    Fish,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GeneralConfig {
    pub default_shell: Shell,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplitState {
    pub direction: SplitDirection,
    pub ratio: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TabState {
    pub id: Uuid,
    pub name: String,
    pub path: PathBuf,
    pub group: Option<String>,
    pub split: Option<SplitState>,
}

pub type KeybindingMap = HashMap<String, String>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Config {
    pub general: GeneralConfig,
    pub keybindings: KeybindingMap,
    #[serde(default)]
    pub tabs: Vec<TabState>,
    #[serde(default)]
    pub active_tab: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_can_be_serialized_and_deserialized() {
        let mut keybindings = HashMap::new();
        keybindings.insert("new_tab".to_string(), "Ctrl+N".to_string());

        let config = Config {
            general: GeneralConfig { default_shell: Shell::Bash },
            tabs: vec![
                TabState {
                    id: Uuid::new_v4(),
                    name: "backend".to_string(),
                    path: PathBuf::from("/opt/backend"),
                    group: None,
                    split: None,
                }
            ],
            keybindings,
            active_tab: 0,
        };

        let serialized = toml::to_string(&config).expect("Failed to serialize Config");
        let deserialized: Config = toml::from_str(&serialized).expect("Failed to deserialize Config");

        assert_eq!(config, deserialized);
    }
}
