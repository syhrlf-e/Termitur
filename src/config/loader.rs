use std::fs;
use std::path::PathBuf;

use thiserror::Error;

use crate::config::schema::{Config, GeneralConfig, KeybindingMap, Shell};

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Gagal mendapatkan path konfigurasi (OS tidak didukung atau directory tidak ditemukan)")]
    PathNotFound,

    #[error("Gagal membaca file config dari {path}: {source}")]
    ReadError {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("Gagal menyimpan file config ke {path}: {source}")]
    WriteError {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("Config TOML tidak valid: {0}")]
    ParseError(#[from] toml::de::Error),

    #[error("Gagal serialize config: {0}")]
    SerializeError(#[from] toml::ser::Error),
}

pub fn get_config_path() -> Result<PathBuf, ConfigError> {
    if let Some(mut path) = dirs::config_dir() {
        path.push("termitur");
        path.push("config.toml");
        Ok(path)
    } else {
        Err(ConfigError::PathNotFound)
    }
}

pub fn config_exists() -> bool {
    get_config_path().map(|p| p.exists()).unwrap_or(false)
}

pub fn load_config() -> Result<Config, ConfigError> {
    let path = get_config_path()?;
    let content = fs::read_to_string(&path).map_err(|e| {
        tracing::error!("Gagal membaca config dari {}: {}", path.display(), e);
        ConfigError::ReadError {
            path: path.clone(),
            source: e,
        }
    })?;
    let config: Config = toml::from_str(&content).map_err(|e| {
        tracing::error!("Config TOML tidak valid di {}: {}", path.display(), e);
        ConfigError::ParseError(e)
    })?;
    tracing::info!("Berhasil memuat konfigurasi dari {}", path.display());
    Ok(config)
}

pub fn save_config(config: &Config) -> Result<(), ConfigError> {
    let path = get_config_path()?;
    
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| ConfigError::WriteError {
            path: parent.to_path_buf(),
            source: e,
        })?;
    }

    let content = toml::to_string(config)?;
    let tmp_path = path.with_extension("toml.tmp");
    
    fs::write(&tmp_path, content).map_err(|e| ConfigError::WriteError {
        path: tmp_path.clone(),
        source: e,
    })?;

    fs::rename(&tmp_path, &path).map_err(|e| ConfigError::WriteError {
        path,
        source: e,
    })?;

    Ok(())
}

pub fn create_default_config(shell: Shell) -> Config {
    let mut keybindings = KeybindingMap::new();
    keybindings.insert("new_tab".to_string(), "Ctrl+N".to_string());
    keybindings.insert("close_pane".to_string(), "Ctrl+W".to_string());
    keybindings.insert("split_vertical".to_string(), "Ctrl+\\".to_string());
    keybindings.insert("split_horizontal".to_string(), "Ctrl+-".to_string());
    keybindings.insert("exit".to_string(), "Ctrl+E".to_string());
    keybindings.insert("rename_tab".to_string(), "Ctrl+R".to_string());
    keybindings.insert("add_group".to_string(), "Ctrl+G".to_string());
    keybindings.insert("copy".to_string(), "Ctrl+Shift+C".to_string());
    keybindings.insert("next_tab".to_string(), "Ctrl+Tab".to_string());
    keybindings.insert("prev_tab".to_string(), "Ctrl+Shift+Tab".to_string());

    Config {
        general: GeneralConfig {
            default_shell: shell,
        },
        keybindings,
        tabs: Vec::new(),
        active_tab: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_can_be_serialized() {
        let config = create_default_config(Shell::Bash);
        let serialized = toml::to_string(&config).expect("Serialize default config failed");
        
        let deserialized: Config = toml::from_str(&serialized).expect("Deserialize default config failed");
        assert_eq!(config, deserialized);
    }
}
