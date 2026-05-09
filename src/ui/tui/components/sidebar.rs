use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};

use crate::app::AppState;
use crate::git::detector::GitStatus;
use crate::terminal::tab::resolve_display_name;

#[allow(dead_code)]
const GIT_BADGE: &str = "🟢";

const OPEN_FOLDER_LABEL: &str = "+ Open Folder";

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    
            Constraint::Length(3),
        ])
        .split(area);

    render_tab_list(frame, chunks[0], state);
    render_open_folder_button(frame, chunks[1]);
}

fn render_tab_list(frame: &mut Frame, area: Rect, state: &AppState) {
    let visible_height = area.height.saturating_sub(2) as usize;
    let total_tabs = state.tabs.len();

    let title = if total_tabs > visible_height && visible_height > 0 {
        let scroll_offset = state.active_tab.saturating_sub(visible_height / 2);
        let max_offset = total_tabs.saturating_sub(visible_height);
        let clamped = scroll_offset.min(max_offset);

        let pct = if max_offset == 0 {
            100
        } else {
            ((clamped * 100) / max_offset).min(100)
        };
        format!(" Tabs ({}/{}) ▕{}%▏", state.active_tab + 1, total_tabs, pct)
    } else if total_tabs > 0 {
        format!(" Tabs ({}/{}) ", state.active_tab + 1, total_tabs)
    } else {
        " Tabs ".to_string()
    };

    let items: Vec<ListItem> = state
        .tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            let display = resolve_display_name(&state.tabs, tab);
            let is_active = i == state.active_tab;

            let name_style = if is_active {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let is_error = tab.path_status != crate::terminal::tab::PathStatus::Ok;
            let show_git = tab.git_status == GitStatus::Initialized;
            
            let badge_str = if is_error {
                "🔴"
            } else if show_git {
                "🟢"
            } else {
                ""
            };

            let label_line = if !badge_str.is_empty() {
                let available = area.width.saturating_sub(4) as usize;
                let badge_width = 2;
                let name_max = available.saturating_sub(badge_width);
                let name_truncated = truncate_str(&display.label, name_max);
                let padding = " ".repeat(
                    available
                        .saturating_sub(name_truncated.chars().count() + badge_width),
                );
                Line::from(vec![
                    Span::styled(name_truncated, name_style),
                    Span::raw(padding),
                    Span::styled(badge_str, Style::default()),
                ])
            } else {
                Line::from(Span::styled(display.label.clone(), name_style))
            };

            if let Some(sublabel) = display.sublabel {
                let sublabel_style = Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::ITALIC);
                let sublabel_truncated =
                    truncate_str(&sublabel, area.width.saturating_sub(4) as usize);
                ListItem::new(vec![
                    label_line,
                    Line::from(Span::styled(sublabel_truncated, sublabel_style)),
                ])
            } else {
                ListItem::new(vec![label_line])
            }
        })
        .collect();

    let list = if items.is_empty() {
        let empty_item = ListItem::new(Line::from(Span::styled(
            "  (no tabs open)",
            Style::default().fg(Color::DarkGray),
        )));
        List::new(vec![empty_item])
            .block(
                Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray)),
            )
    } else {
        List::new(items)
            .block(
                Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::White)),
            )
            .highlight_style(
                Style::default()
                    .bg(Color::Rgb(40, 40, 40))
                    .add_modifier(Modifier::BOLD),
            )
    };

    let mut list_state = ListState::default();
    if !state.tabs.is_empty() {
        list_state.select(Some(state.active_tab));
    }

    frame.render_stateful_widget(list, area, &mut list_state);
}

fn render_open_folder_button(frame: &mut Frame, area: Rect) {
    let button = Paragraph::new(Line::from(vec![
        Span::styled(
            OPEN_FOLDER_LABEL,
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );

    frame.render_widget(button, area);
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let char_count = s.chars().count();
    if char_count <= max_chars {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{}…", truncated)
    }
}
