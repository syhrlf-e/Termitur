pub mod components;
pub mod welcome;

use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::app::AppState;

const MIN_TERMINAL_WIDTH: u16 = 60;
const MIN_TERMINAL_HEIGHT: u16 = 15;

pub fn draw(frame: &mut Frame, state: &AppState) {
    let area = frame.size();

    if area.width < MIN_TERMINAL_WIDTH || area.height < MIN_TERMINAL_HEIGHT {
        let msg = format!(
            "Window too small to render Termitur\nMinimum: {}x{}\nCurrent: {}x{}",
            MIN_TERMINAL_WIDTH, MIN_TERMINAL_HEIGHT, area.width, area.height
        );
        let paragraph = Paragraph::new(msg).block(Block::default().borders(Borders::ALL));
        frame.render_widget(paragraph, area);
        return;
    }

    let root_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),      
            Constraint::Length(1),
        ])
        .split(area);

    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(80),
        ])
        .split(root_chunks[0]);

    components::sidebar::render(frame, main_chunks[0], state);
    components::terminal::render(frame, main_chunks[1], state);
    components::status_bar::render(frame, root_chunks[1], state);
}
