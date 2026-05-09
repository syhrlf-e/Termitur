use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crate::config::schema::Shell;

pub fn run<B: ratatui::backend::Backend>(terminal: &mut ratatui::Terminal<B>) -> std::io::Result<Shell> {
    let shells = [Shell::Bash, Shell::Zsh, Shell::PowerShell, Shell::Fish];
    let mut selected = if cfg!(target_os = "windows") { 2 } else { 0 };

    loop {
        terminal.draw(|f| draw(f, selected))?;

        if crossterm::event::poll(std::time::Duration::from_millis(50))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Up => {
                    selected = selected.saturating_sub(1);
                }
                KeyCode::Down => {
                    if selected < shells.len() - 1 { selected += 1; }
                }
                KeyCode::Enter => {
                    return Ok(shells[selected]);
                }
                _ => {}
            }
        }
    }
}

fn draw(frame: &mut Frame, selected: usize) {
    let area = frame.size();
    
    let vertical_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Length(14),
            Constraint::Percentage(25),
        ])
        .split(area);
        
    let horizontal_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Length(40),
            Constraint::Percentage(25),
        ])
        .split(vertical_chunks[1]);
        
    let center_area = horizontal_chunks[1];
    frame.render_widget(Clear, center_area);
    
    let block = Block::default()
        .title(" Welcome to Termitur ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
        
    let shells = ["bash", "zsh", "powershell", "fish"];
    let mut lines = vec![
        Line::from(Span::styled("Your terminal, now structured.", Style::default().add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from("Choose your default shell:"),
        Line::from(""),
    ];
    
    for (i, shell) in shells.iter().enumerate() {
        let prefix = if i == selected { "●" } else { "○" };
        let style = if i == selected {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(format!("  {} {}", prefix, shell), style)));
    }
    
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("      [ Get Started ]      ", Style::default().bg(Color::Blue).fg(Color::White))));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .alignment(Alignment::Center);
        
    frame.render_widget(paragraph, center_area);
}
