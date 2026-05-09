#![allow(clippy::collapsible_if)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

use crate::action::Action;
use crate::config::schema::Config;
use crate::terminal::pane::{Pane, SplitDirection};
use crate::terminal::tab::Tab;
use crate::git::detector::GitStatus;

#[derive(Debug, Clone)]
pub struct AppState {
    pub should_quit: bool,
    pub config: Config,
    pub tabs: Vec<Tab>,
    pub active_tab: usize,
    pub update_message: Arc<Mutex<Option<String>>>,
}

impl AppState {
    pub fn new(config: Config, update_message: Arc<Mutex<Option<String>>>) -> Self {
        let mut tabs = Vec::new();
        for t_state in &config.tabs {
            let path_status = crate::terminal::tab::validate_path(&t_state.path);
            let git_status = crate::git::detector::detect_git(&t_state.path);
            
            let mut panes = vec![Pane {
                id: Uuid::new_v4(),
                split: SplitDirection::None,
                ratio: 1.0,
                is_crashed: false,
            }];

            if let Some(split_state) = &t_state.split {
                if split_state.direction != SplitDirection::None {
                    panes[0].split = split_state.direction;
                    panes[0].ratio = split_state.ratio;
                    panes.push(Pane {
                        id: Uuid::new_v4(),
                        split: split_state.direction,
                        ratio: 1.0 - split_state.ratio,
                        is_crashed: false,
                    });
                }
            }

            tabs.push(Tab {
                id: t_state.id,
                name: t_state.name.clone(),
                path: t_state.path.clone(),
                git_status,
                panes,
                active_pane: 0,
                group: t_state.group.clone(),
                path_status,
            });
        }

        let active_tab = if tabs.is_empty() { 0 } else { config.active_tab.min(tabs.len() - 1) };

        Self {
            should_quit: false,
            config,
            tabs,
            active_tab,
            update_message,
        }
    }

    pub fn run<B: ratatui::backend::Backend>(&mut self, terminal: &mut ratatui::Terminal<B>) -> std::io::Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| crate::ui::tui::draw(frame, self))?;

            if crossterm::event::poll(std::time::Duration::from_millis(50))? {
                let event = crossterm::event::read()?;
                let action = crate::keybinding::handle_event(event, &self.config.keybindings);
                self.dispatch(action);
            }
        }
        Ok(())
    }

    pub fn dispatch(&mut self, action: Action) {
        match action {
            Action::NewTab => {
                let tab = Tab {
                    id: Uuid::new_v4(),
                    name: "New Tab".to_string(),
                    path: PathBuf::from("."),
                    git_status: GitStatus::NotInitialized,
                    panes: vec![Pane {
                        id: Uuid::new_v4(),
                        split: SplitDirection::None,
                        ratio: 1.0,
                        is_crashed: false,
                    }],
                    active_pane: 0,
                    group: None,
                    path_status: crate::terminal::tab::PathStatus::Ok,
                };
                self.tabs.push(tab);
                self.active_tab = self.tabs.len() - 1;
            }
            Action::CloseTab(id) => {
                if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
                    self.tabs.remove(pos);
                    if self.tabs.is_empty() {
                        self.active_tab = 0;
                    } else if self.active_tab >= pos && self.active_tab > 0 {
                        self.active_tab -= 1;
                    }
                }
            }
            Action::RenameTab(id, new_name) => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                    tab.name = new_name;
                }
            }
            Action::SwitchTab(id) => {
                if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
                    self.active_tab = pos;
                }
            }
            Action::NextTab => {
                if !self.tabs.is_empty() {
                    self.active_tab = (self.active_tab + 1) % self.tabs.len();
                }
            }
            Action::PrevTab => {
                if !self.tabs.is_empty() {
                    if self.active_tab == 0 {
                        self.active_tab = self.tabs.len() - 1;
                    } else {
                        self.active_tab -= 1;
                    }
                }
            }
            Action::AddToGroup(id, group) => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                    tab.group = Some(group);
                }
            }
            Action::SplitVertical => {
                if let Some(tab) = self.tabs.get_mut(self.active_tab) {
                    let new_pane = Pane {
                        id: Uuid::new_v4(),
                        split: SplitDirection::Vertical,
                        ratio: 0.5,
                        is_crashed: false,
                    };
                    if let Some(active_pane) = tab.panes.get_mut(tab.active_pane) {
                        active_pane.split = SplitDirection::Vertical;
                        active_pane.ratio = 0.5;
                    }
                    tab.panes.push(new_pane);
                    tab.active_pane = tab.panes.len() - 1;
                }
            }
            Action::SplitHorizontal => {
                if let Some(tab) = self.tabs.get_mut(self.active_tab) {
                    let new_pane = Pane {
                        id: Uuid::new_v4(),
                        split: SplitDirection::Horizontal,
                        ratio: 0.5,
                        is_crashed: false,
                    };
                    if let Some(active_pane) = tab.panes.get_mut(tab.active_pane) {
                        active_pane.split = SplitDirection::Horizontal;
                        active_pane.ratio = 0.5;
                    }
                    tab.panes.push(new_pane);
                    tab.active_pane = tab.panes.len() - 1;
                }
            }
            Action::ClosePane(id) => {
                let target_id = if id == uuid::Uuid::nil() {
                    self.tabs
                        .get(self.active_tab)
                        .and_then(|t| t.panes.get(t.active_pane))
                        .map(|p| p.id)
                        .unwrap_or(id)
                } else {
                    id
                };

                let mut should_close_tab = false;
                if let Some(tab) = self.tabs.get_mut(self.active_tab)
                    && let Some(pos) = tab.panes.iter().position(|p| p.id == target_id)
                {
                    tab.panes.remove(pos);
                    if tab.panes.is_empty() {
                        should_close_tab = true;
                    } else {
                        if tab.active_pane >= pos && tab.active_pane > 0 {
                            tab.active_pane -= 1;
                        }
                        let panes_len = tab.panes.len();
                        for pane in tab.panes.iter_mut() {
                            pane.ratio = 1.0 / panes_len as f32;
                            if panes_len == 1 {
                                pane.split = SplitDirection::None;
                            }
                        }
                    }
                }
                if should_close_tab {
                    let tab_id = self.tabs[self.active_tab].id;
                    self.dispatch(Action::CloseTab(tab_id));
                }
            }
            Action::FocusPane(_direction) => {
            }
            Action::ResizePane(id, ratio) => {
                if let Some(tab) = self.tabs.get_mut(self.active_tab)
                    && let Some(pane) = tab.panes.iter_mut().find(|p| p.id == id)
                {
                    pane.ratio = ratio;
                }
            }
            Action::SendInput(_id, _input) => {
            }
            Action::RestartShell(id) => {
                if let Some(tab) = self.tabs.get_mut(self.active_tab)
                    && let Some(pane) = tab.panes.iter_mut().find(|p| p.id == id)
                {
                    pane.is_crashed = false;
                    tracing::info!("Restarting shell for pane {}", pane.id);
                }
            }
            Action::RelocateFolder(id) => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                    tab.path = PathBuf::from("."); // Fallback
                    tab.path_status = crate::terminal::tab::validate_path(&tab.path);
                    tracing::info!("Relocated folder for tab {} to current directory", id);
                }
            }
            Action::OpenFolder(path) => {
                let folder_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                let name = if folder_name.is_empty() { "New Tab".to_string() } else { folder_name };
                
                let git_status = crate::git::detector::detect_git(&path);
                
                let tab = Tab {
                    id: Uuid::new_v4(),
                    name,
                    path: path.clone(),
                    git_status,
                    panes: vec![Pane {
                        id: Uuid::new_v4(),
                        split: SplitDirection::None,
                        ratio: 1.0,
                        is_crashed: false,
                    }],
                    active_pane: 0,
                    group: None,
                    path_status: crate::terminal::tab::validate_path(&path),
                };
                self.tabs.push(tab);
                self.active_tab = self.tabs.len() - 1;
            }
            Action::CopyToClipboard(text) => {
                let content = if text.is_empty() {
                    self.tabs
                        .get(self.active_tab)
                        .and_then(|t| t.panes.get(t.active_pane))
                        .map(|p| p.id.to_string())
                        .unwrap_or_default()
                } else {
                    text
                };

                if !content.is_empty() {
                    match arboard::Clipboard::new() {
                        Ok(mut clipboard) => {
                            if let Err(e) = clipboard.set_text(content) {
                                tracing::warn!("Gagal copy ke clipboard: {e}");
                            }
                        }
                        Err(e) => {
                            tracing::warn!("Gagal inisialisasi clipboard: {e}");
                        }
                    }
                }
            }
            Action::Exit => {
                self.config.tabs = self.tabs.iter().map(|t| {
                    let split = t.panes.first().map(|p| crate::config::schema::SplitState {
                        direction: p.split,
                        ratio: p.ratio,
                    });
                    crate::config::schema::TabState {
                        id: t.id,
                        name: t.name.clone(),
                        path: t.path.clone(),
                        group: t.group.clone(),
                        split,
                    }
                }).collect();
                self.config.active_tab = self.active_tab;

                if let Err(e) = crate::config::loader::save_config(&self.config) {
                    tracing::error!("Gagal menyimpan config saat exit: {}", e);
                } else {
                    tracing::info!("Berhasil menyimpan config saat exit");
                }
                
                self.should_quit = true;
            }
            Action::NoOp => {
                // Do nothing
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_test_state() -> AppState {
        AppState::new(Config::default(), Arc::new(Mutex::new(None)))
    }

    #[test]
    fn noop_does_not_mutate_state() {
        let mut state = get_test_state();
        let original_state = state.clone();
        
        state.dispatch(Action::NoOp);

        assert_eq!(state.should_quit, original_state.should_quit);
        assert_eq!(state.tabs, original_state.tabs);
        assert_eq!(state.active_tab, original_state.active_tab);
    }

    #[test]
    fn exit_sets_should_quit() {
        let mut state = get_test_state();
        assert!(!state.should_quit);
        
        state.dispatch(Action::Exit);
        assert!(state.should_quit);
    }

    #[test]
    fn new_tab_adds_a_tab_and_focuses_it() {
        let mut state = get_test_state();
        assert_eq!(state.tabs.len(), 0);
        
        state.dispatch(Action::NewTab);
        assert_eq!(state.tabs.len(), 1);
        assert_eq!(state.active_tab, 0);
        assert_eq!(state.tabs[0].panes.len(), 1);
    }

    #[test]
    fn rename_tab_mutates_name() {
        let mut state = get_test_state();
        state.dispatch(Action::NewTab);
        
        let tab_id = state.tabs[0].id;
        state.dispatch(Action::RenameTab(tab_id, "Backend".to_string()));
        
        assert_eq!(state.tabs[0].name, "Backend");
    }

    #[test]
    fn close_tab_removes_tab() {
        let mut state = get_test_state();
        state.dispatch(Action::NewTab);
        state.dispatch(Action::NewTab);
        assert_eq!(state.tabs.len(), 2);
        
        let tab_id_0 = state.tabs[0].id;
        state.dispatch(Action::CloseTab(tab_id_0));
        
        assert_eq!(state.tabs.len(), 1);
        assert_eq!(state.active_tab, 0);
    }

    #[test]
    fn add_to_group_updates_group_field() {
        let mut state = get_test_state();
        state.dispatch(Action::NewTab);
        let tab_id = state.tabs[0].id;
        
        state.dispatch(Action::AddToGroup(tab_id, "Server".to_string()));
        assert_eq!(state.tabs[0].group, Some("Server".to_string()));
    }

    #[test]
    fn split_vertical_adds_pane() {
        let mut state = get_test_state();
        state.dispatch(Action::NewTab);
        
        state.dispatch(Action::SplitVertical);
        assert_eq!(state.tabs[0].panes.len(), 2);
        assert_eq!(state.tabs[0].panes[0].split, SplitDirection::Vertical);
        assert_eq!(state.tabs[0].panes[1].split, SplitDirection::Vertical);
        assert_eq!(state.tabs[0].active_pane, 1);
    }
}
