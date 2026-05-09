use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GitStatus {

    Initialized,
    NotInitialized,
}

pub fn detect_git(path: &Path) -> GitStatus {
    for ancestor in path.ancestors() {
        let git_dir = ancestor.join(".git");
        if git_dir.is_dir() {
            return GitStatus::Initialized;
        }
    }
    GitStatus::NotInitialized
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn git_status_can_be_serialized_and_deserialized() {
        #[derive(Debug, Serialize, Deserialize, PartialEq)]
        struct Wrapper {
            status: GitStatus,
        }
        
        let wrapper = Wrapper { status: GitStatus::Initialized };
        
        let serialized = toml::to_string(&wrapper).expect("Failed to serialize GitStatus");
        let deserialized: Wrapper = toml::from_str(&serialized).expect("Failed to deserialize GitStatus");

        assert_eq!(wrapper, deserialized);
    }

    #[test]
    fn detect_git_returns_initialized_when_git_folder_exists() {
        let temp_dir = TempDir::new().unwrap();
        let git_dir = temp_dir.path().join(".git");
        fs::create_dir(&git_dir).unwrap();

        assert_eq!(detect_git(temp_dir.path()), GitStatus::Initialized);
    }

    #[test]
    fn detect_git_returns_initialized_when_git_folder_is_in_parent() {
        let temp_dir = TempDir::new().unwrap();
        let git_dir = temp_dir.path().join(".git");
        fs::create_dir(&git_dir).unwrap();

        let sub_dir = temp_dir.path().join("src").join("backend");
        fs::create_dir_all(&sub_dir).unwrap();

        assert_eq!(detect_git(&sub_dir), GitStatus::Initialized);
    }

    #[test]
    fn detect_git_returns_not_initialized_when_no_git_folder() {
        let temp_dir = TempDir::new().unwrap();

        assert_eq!(detect_git(temp_dir.path()), GitStatus::NotInitialized);
    }
}
