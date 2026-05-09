use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::git::detector::GitStatus;
use crate::terminal::pane::Pane;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PathStatus {
    Ok,
    NotFound,
    PermissionDenied,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayName {
    pub label: String,
    pub sublabel: Option<String>,
}

pub fn validate_path(path: &Path) -> PathStatus {
    match fs::metadata(path) {
        Ok(metadata) => {
            if metadata.is_dir() {
                match fs::read_dir(path) {
                    Ok(_) => PathStatus::Ok,
                    Err(e) => {
                        if e.kind() == ErrorKind::PermissionDenied {
                            PathStatus::PermissionDenied
                        } else {
                            PathStatus::NotFound
                        }
                    }
                }
            } else {
                PathStatus::NotFound 
            }
        },
        Err(e) => {
            if e.kind() == ErrorKind::PermissionDenied {
                PathStatus::PermissionDenied
            } else {
                PathStatus::NotFound
            }
        }
    }
}

pub fn resolve_display_name(tabs: &[Tab], tab: &Tab) -> DisplayName {
    let conflict = tabs.iter().any(|t| t.id != tab.id && t.name == tab.name);
    
    if conflict {
        let sublabel = tab.path.parent()
            .and_then(|p| p.file_name())
            .map(|parent_name| format!(".../{}/{}", parent_name.to_string_lossy(), tab.name))
            .unwrap_or_else(|| tab.path.to_string_lossy().to_string());
            
        DisplayName {
            label: tab.name.clone(),
            sublabel: Some(sublabel),
        }
    } else {
        DisplayName {
            label: tab.name.clone(),
            sublabel: None,
        }
    }
}

fn default_path_status() -> PathStatus {
    PathStatus::Ok
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    pub id: Uuid,
    pub name: String,
    pub path: PathBuf,
    pub git_status: GitStatus,
    pub panes: Vec<Pane>,
    pub active_pane: usize,
    pub group: Option<String>,
    #[serde(default = "default_path_status")]
    pub path_status: PathStatus,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use crate::terminal::pane::SplitDirection;

    #[test]
    fn tab_can_be_serialized_and_deserialized() {
        let pane = Pane {
            id: Uuid::new_v4(),
            split: SplitDirection::None,
            ratio: 1.0,
            is_crashed: false,
        };

        let tab = Tab {
            id: Uuid::new_v4(),
            name: "termitur".to_string(),
            path: PathBuf::from("/path/to/termitur"),
            git_status: GitStatus::Initialized,
            panes: vec![pane],
            active_pane: 0,
            group: Some("Rust Projects".to_string()),
            path_status: PathStatus::Ok,
        };

        let serialized = toml::to_string(&tab).expect("Failed to serialize Tab");
        let deserialized: Tab = toml::from_str(&serialized).expect("Failed to deserialize Tab");

        assert_eq!(tab, deserialized);
    }

    #[test]
    fn validate_path_returns_ok_for_existing_directory() {
        let temp_dir = TempDir::new().unwrap();
        assert_eq!(validate_path(temp_dir.path()), PathStatus::Ok);
    }

    #[test]
    fn validate_path_returns_not_found_for_missing_directory() {
        let temp_dir = TempDir::new().unwrap();
        let missing_path = temp_dir.path().join("does_not_exist");
        assert_eq!(validate_path(&missing_path), PathStatus::NotFound);
    }

    #[test]
    fn resolve_display_name_no_conflict_returns_no_sublabel() {
        let tab1 = Tab {
            id: Uuid::new_v4(),
            name: "frontend".to_string(),
            path: PathBuf::from("/projects/app/frontend"),
            git_status: GitStatus::NotInitialized,
            panes: vec![],
            active_pane: 0,
            group: None,
            path_status: PathStatus::Ok,
        };

        let tabs = vec![tab1.clone()];
        let display = resolve_display_name(&tabs, &tab1);

        assert_eq!(display.label, "frontend");
        assert_eq!(display.sublabel, None);
    }

    #[test]
    fn resolve_display_name_with_conflict_returns_sublabel() {
        let tab1 = Tab {
            id: Uuid::new_v4(),
            name: "backend".to_string(),
            path: PathBuf::from("/projects/app1/backend"),
            git_status: GitStatus::NotInitialized,
            panes: vec![],
            active_pane: 0,
            group: None,
            path_status: PathStatus::Ok,
        };

        let tab2 = Tab {
            id: Uuid::new_v4(),
            name: "backend".to_string(),
            path: PathBuf::from("/projects/app2/backend"),
            git_status: GitStatus::NotInitialized,
            panes: vec![],
            active_pane: 0,
            group: None,
            path_status: PathStatus::Ok,
        };

        let tabs = vec![tab1.clone(), tab2.clone()];
        
        let display1 = resolve_display_name(&tabs, &tab1);
        assert_eq!(display1.label, "backend");
        assert_eq!(display1.sublabel, Some(".../app1/backend".to_string()));

        let display2 = resolve_display_name(&tabs, &tab2);
        assert_eq!(display2.label, "backend");
        assert_eq!(display2.sublabel, Some(".../app2/backend".to_string()));
    }
}
