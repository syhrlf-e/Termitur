mod app;
mod action;
mod config;
mod git;
mod keybinding;
mod logging;
mod terminal;
mod ui;
mod updater;

use std::env;
use std::io::{self, stdout};
use std::sync::{Arc, Mutex};
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::app::AppState;
use crate::config::loader::{config_exists, create_default_config, load_config, save_config};
use crate::config::schema::Shell;

#[tokio::main]
async fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let plain_mode = args.contains(&"--plain".to_string());
    let update_mode = args.contains(&"--update".to_string());
    let debug_mode = args.as_slice().windows(2).any(|w| w[0] == "--log-level" && w[1] == "debug");

    if update_mode {
        println!("Termitur Update Instructions:");
        println!("Currently, updates are performed manually.");
        println!("Please visit https://github.com/syahrul-efendi/termitur/releases/latest to download the latest release.");
        return Ok(());
    }

    let _guard = logging::init_logging(debug_mode).unwrap_or_else(|e| {
        eprintln!("Warning: Failed to initialize logging - {}", e);
        std::process::exit(1);
    });

    tracing::info!("Starting Termitur...");

    let update_message = Arc::new(Mutex::new(None));
    let update_msg_clone = update_message.clone();
    tokio::spawn(async move {
        let current_version = env!("CARGO_PKG_VERSION");
        if let Some(new_version) = updater::check_update(current_version)
            && let Ok(mut msg) = update_msg_clone.lock()
        {
            *msg = Some(format!(
                "New version available: {} — Run 'termitur --update' to update.",
                new_version
            ));
        }
    });

    let config = if !config_exists() {

        let shell = if plain_mode {
            crate::ui::plain::welcome::run()?
        } else {
            enable_raw_mode()?;
            stdout().execute(EnterAlternateScreen)?;
            let mut term = Terminal::new(CrosstermBackend::new(stdout()))?;
            crate::ui::tui::welcome::run(&mut term)?
        };
        
        let new_config = create_default_config(shell);
        if let Err(e) = save_config(&new_config) {
            eprintln!("Warning: Failed to save config - {}", e);
        }
        new_config
    } else {
        load_config().unwrap_or_else(|_| create_default_config(Shell::Bash))
    };

    if plain_mode {
        println!("Running in Plain Mode");
        return Ok(());
    }

    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    stdout().execute(EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stdout());
    let mut term = Terminal::new(backend)?;

    let mut app_state = AppState::new(config, update_message);

    let res = app_state.run(&mut term);

    disable_raw_mode()?;
    stdout().execute(DisableMouseCapture)?;
    stdout().execute(LeaveAlternateScreen)?;

    res
}
