use ratatui::{
    layout::{Constraint, Direction, Layout, Rect, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::AppState;
use crate::terminal::pane::{Pane, SplitDirection};

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    if state.tabs.is_empty() {
        render_empty_state(frame, area);
        return;
    }

    let active_tab = &state.tabs[state.active_tab];

    if active_tab.panes.is_empty() {
        render_empty_state(frame, area);
        return;
    }

    render_panes(frame, area, &active_tab.panes, active_tab.active_pane, 0, active_tab);
}

fn render_panes(
    frame: &mut Frame,
    area: Rect,
    panes: &[Pane],
    active_pane: usize,
    index: usize,
    tab: &crate::terminal::tab::Tab,
) {
    if index >= panes.len() {
        return;
    }

    let pane = &panes[index];
    let is_active = index == active_pane;
    let is_last = index == panes.len() - 1;

    if is_last {
        render_single_pane(frame, area, pane, index, is_active, tab);
        return;
    }

    let next_pane = &panes[index + 1];
    let split_direction = match next_pane.split {
        SplitDirection::Vertical => Direction::Horizontal,   
        SplitDirection::Horizontal => Direction::Vertical,  
        SplitDirection::None => Direction::Horizontal,
    };

    let ratio_pct = (pane.ratio * 100.0).clamp(10.0, 90.0) as u16;

    let chunks = Layout::default()
        .direction(split_direction)
        .constraints([
            Constraint::Percentage(ratio_pct),
            Constraint::Percentage(100 - ratio_pct),
        ])
        .split(area);

    render_single_pane(frame, chunks[0], pane, index, is_active, tab);

    render_panes(frame, chunks[1], panes, active_pane, index + 1, tab);
}

fn render_single_pane(
    frame: &mut Frame,
    area: Rect,
    pane: &Pane,
    index: usize,
    is_active: bool,
    tab: &crate::terminal::tab::Tab,
) {
    let (border_style, title_style) = if is_active {
        (
            Style::default().fg(Color::Yellow),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        (
            Style::default().fg(Color::Rgb(80, 80, 80)),
            Style::default().fg(Color::DarkGray),
        )
    };

    let pane_label = if is_active {
        format!(" Pane {} [active] ", index + 1)
    } else {
        format!(" Pane {} ", index + 1)
    };

    let block = Block::default()
        .title(Span::styled(pane_label, title_style))
        .borders(Borders::ALL)
        .border_style(border_style);

    use crate::terminal::tab::PathStatus;
    if tab.path_status != PathStatus::Ok {
        let lines = match tab.path_status {
            PathStatus::NotFound => vec![
                Line::from(""),
                Line::from(Span::styled(format!("⚠ Folder tidak ditemukan: {}", tab.path.display()), Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))),
                Line::from(""),
                Line::from(vec![
                    Span::styled(" [Relocate Folder] ", Style::default().fg(Color::Yellow).bg(Color::Rgb(40,40,40))),
                    Span::raw("  "),
                    Span::styled(" [Close Tab] ", Style::default().fg(Color::White).bg(Color::Rgb(40,40,40))),
                ]),
            ],
            PathStatus::PermissionDenied => vec![
                Line::from(""),
                Line::from(Span::styled(format!("⚠ Permission denied: {}", tab.path.display()), Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))),
                Line::from(""),
                Line::from(vec![
                    Span::styled(" [Close Tab] ", Style::default().fg(Color::White).bg(Color::Rgb(40,40,40))),
                ]),
            ],
            _ => vec![],
        };
        let paragraph = Paragraph::new(lines).block(block).alignment(Alignment::Center);
        frame.render_widget(paragraph, area);
        return;
    }

    if pane.is_crashed {
        let lines = vec![
            Line::from(""),
            Line::from(Span::styled("⚠ Shell process terminated unexpectedly", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))),
            Line::from(""),
            Line::from(vec![
                Span::styled(" [Restart Shell] ", Style::default().fg(Color::Yellow).bg(Color::Rgb(40,40,40))),
                Span::raw("  "),
                Span::styled(" [Close Pane] ", Style::default().fg(Color::White).bg(Color::Rgb(40,40,40))),
            ]),
        ];
        let paragraph = Paragraph::new(lines).block(block).alignment(Alignment::Center);
        frame.render_widget(paragraph, area);
        return;
    }

    let split_info = match pane.split {
        SplitDirection::Vertical => "split: vertical",
        SplitDirection::Horizontal => "split: horizontal",
        SplitDirection::None => "no split",
    };

    let content = vec![
        Line::from(vec![
            Span::styled("  Shell: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                "(awaiting PTY session)",
                Style::default().fg(Color::Rgb(80, 80, 80)),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Pane ID: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                pane.id.to_string(),
                Style::default().fg(Color::Rgb(60, 60, 60)),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Layout: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}, ratio: {:.0}%", split_info, pane.ratio * 100.0),
                Style::default().fg(Color::Rgb(60, 60, 60)),
            ),
        ]),
    ];

    let paragraph = Paragraph::new(content).block(block);
    frame.render_widget(paragraph, area);
}

fn render_empty_state(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "  No terminal session active.",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  Press Ctrl+N to open a new tab,",
            Style::default().fg(Color::Rgb(80, 80, 80)),
        )),
        Line::from(Span::styled(
            "  or use '+ Open Folder' in the sidebar.",
            Style::default().fg(Color::Rgb(80, 80, 80)),
        )),
    ];

    let paragraph = Paragraph::new(lines).block(
        Block::default()
            .title(" Terminal ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Rgb(60, 60, 60))),
    );

    frame.render_widget(paragraph, area);
}
