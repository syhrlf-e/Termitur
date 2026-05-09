use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
struct General {
    default_shell: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    general: General,
    keybindings: HashMap<String, String>,
    tabs: Vec<String>,
}

fn main() {
    let mut keybindings = HashMap::new();
    keybindings.insert("new_tab".to_string(), "Ctrl+N".to_string());
    
    let config = Config {
        general: General { default_shell: "bash".to_string() },
        keybindings,
        tabs: vec![],
    };
    
    println!("{}", toml::to_string_pretty(&config).unwrap());
}
