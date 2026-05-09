use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::app::AppState;
use crate::git::detector::GitStatus;

const SEP: &str = " │ ";

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let line = if state.tabs.is_empty() {
        build_empty_status_line()
    } else {
        build_active_status_line(state)
    };

    let update_msg_opt = state.update_message.lock().ok().and_then(|m| m.clone());

    let final_line = if let Some(msg) = update_msg_opt {
        let mut spans = line.spans;
        spans.push(Span::styled(SEP, Style::default().fg(Color::Rgb(80, 80, 80))));
        spans.push(Span::styled(msg, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
        Line::from(spans)
    } else {
        line
    };

    let status_bar = Paragraph::new(final_line).style(
        Style::default()
            .bg(Color::Rgb(30, 30, 30))
            .fg(Color::White),
    );

    frame.render_widget(status_bar, area);
}

fn build_active_status_line(state: &AppState) -> Line<'static> {
    let active_tab = &state.tabs[state.active_tab];

    let git_str = match active_tab.git_status {
        GitStatus::Initialized => "git ✓",
        GitStatus::NotInitialized => "no git",
    };

    let path_str = {
        let raw = active_tab.path.display().to_string();

        if let Some(home) = dirs::home_dir() {
            let home_str = home.display().to_string();
            if raw.starts_with(&home_str) {
                format!("~{}", &raw[home_str.len()..])
            } else {
                raw
            }
        } else {
            raw
        }
    };

    let tab_indicator = format!("[{}/{}]", state.active_tab + 1, state.tabs.len());

    Line::from(vec![
        Span::styled(
            " Termitur",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(SEP, Style::default().fg(Color::Rgb(80, 80, 80))),
        Span::styled(tab_indicator, Style::default().fg(Color::Rgb(150, 150, 150))),
        Span::styled(SEP, Style::default().fg(Color::Rgb(80, 80, 80))),
        Span::styled(
            active_tab.name.clone(),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(SEP, Style::default().fg(Color::Rgb(80, 80, 80))),
        Span::styled(path_str, Style::default().fg(Color::Rgb(160, 160, 160))),
        Span::styled(SEP, Style::default().fg(Color::Rgb(80, 80, 80))),
        Span::styled(
            git_str,
            if matches!(active_tab.git_status, GitStatus::Initialized) {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::DarkGray)
            },
        ),
        Span::styled(SEP, Style::default().fg(Color::Rgb(80, 80, 80))),
        Span::styled(
            "TUI ",
            Style::default().fg(Color::Rgb(100, 100, 100)),
        ),
    ])
}

fn build_empty_status_line() -> Line<'static> {
    Line::from(vec![
        Span::styled(
            " Termitur",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(SEP, Style::default().fg(Color::Rgb(80, 80, 80))),
        Span::styled(
            "No active tabs",
            Style::default().fg(Color::DarkGray),
        ),
        Span::styled(SEP, Style::default().fg(Color::Rgb(80, 80, 80))),
        Span::styled(
            "TUI ",
            Style::default().fg(Color::Rgb(100, 100, 100)),
        ),
    ])
}
