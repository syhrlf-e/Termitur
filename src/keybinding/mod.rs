use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
    MouseEventKind,
};

use crate::action::{Action, Direction};
use crate::config::schema::KeybindingMap;

pub fn handle_event(event: Event, map: &KeybindingMap) -> Action {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => handle_key(key, map),
        Event::Mouse(mouse) => handle_mouse(mouse),
        _ => Action::NoOp,
    }
}

fn handle_key(key: KeyEvent, map: &KeybindingMap) -> Action {
    let key_str = key_event_to_string(&key);

    if let Some(action) = lookup_keybinding_map(map, &key_str) {
        return action;
    }

    key_event_to_default_action(&key)
}

fn lookup_keybinding_map(map: &KeybindingMap, key_str: &str) -> Option<Action> {
    let action_name = map.iter().find(|(_, v)| v.as_str() == key_str)?.0;

    match action_name.as_str() {
        "new_tab" => Some(Action::NewTab),
        "next_tab" => Some(Action::NextTab),
        "prev_tab" => Some(Action::PrevTab),
        "exit" => Some(Action::Exit),
        "split_vertical" => Some(Action::SplitVertical),
        "split_horizontal" => Some(Action::SplitHorizontal),
        "close_pane" => Some(Action::ClosePane(uuid::Uuid::nil())),
        "copy" => Some(Action::CopyToClipboard(String::new())),
        _ => None,
    }
}

fn key_event_to_string(key: &KeyEvent) -> String {
    let mut parts: Vec<&str> = Vec::new();

    if key.modifiers.contains(KeyModifiers::CONTROL) {
        parts.push("Ctrl");
    }
    if key.modifiers.contains(KeyModifiers::ALT) {
        parts.push("Alt");
    }
    if key.modifiers.contains(KeyModifiers::SHIFT) {
        parts.push("Shift");
    }

    let key_name: String = match key.code {
        KeyCode::Char(c) => {
            c.to_uppercase().to_string()
        }
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::BackTab => "BackTab".to_string(),
        KeyCode::Enter => "Enter".to_string(),
        KeyCode::Esc => "Esc".to_string(),
        KeyCode::Backspace => "Backspace".to_string(),
        KeyCode::Delete => "Delete".to_string(),
        KeyCode::Left => "Left".to_string(),
        KeyCode::Right => "Right".to_string(),
        KeyCode::Up => "Up".to_string(),
        KeyCode::Down => "Down".to_string(),
        KeyCode::Home => "Home".to_string(),
        KeyCode::End => "End".to_string(),
        KeyCode::PageUp => "PageUp".to_string(),
        KeyCode::PageDown => "PageDown".to_string(),
        KeyCode::F(n) => format!("F{}", n),
        _ => String::new(),
    };

    if key_name.is_empty() {
        return String::new();
    }

    parts.push(&key_name);
    parts.join("+")
}

fn key_event_to_default_action(key: &KeyEvent) -> Action {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);

    match key.code {
        KeyCode::Char('n') if ctrl && !alt && !shift => Action::NewTab,

        KeyCode::Tab if ctrl && !alt && !shift => Action::NextTab,
        KeyCode::BackTab if ctrl && !alt => Action::PrevTab,

        KeyCode::Char('e') if ctrl && !alt && !shift => Action::Exit,

        KeyCode::Char('w') if ctrl && !alt && !shift => {
            Action::ClosePane(uuid::Uuid::nil())
        }

        KeyCode::Char('\\') if ctrl && !alt && !shift => Action::SplitVertical,

        KeyCode::Char('-') if ctrl && !alt && !shift => Action::SplitHorizontal,

        KeyCode::Left if alt && !ctrl => Action::FocusPane(Direction::Left),
        KeyCode::Right if alt && !ctrl => Action::FocusPane(Direction::Right),
        KeyCode::Up if alt && !ctrl => Action::FocusPane(Direction::Up),
        KeyCode::Down if alt && !ctrl => Action::FocusPane(Direction::Down),

        KeyCode::Char('c') if ctrl && shift && !alt => {
            Action::CopyToClipboard(String::new())
        }

        _ => Action::NoOp,
    }
}

fn handle_mouse(mouse: MouseEvent) -> Action {
    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            Action::NoOp
        }
        MouseEventKind::ScrollUp => Action::PrevTab,
        MouseEventKind::ScrollDown => Action::NextTab,
        _ => Action::NoOp,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
    use std::collections::HashMap;

    fn make_key(code: KeyCode, mods: KeyModifiers) -> Event {
        Event::Key(KeyEvent {
            code,
            modifiers: mods,
            kind: KeyEventKind::Press,
            state: crossterm::event::KeyEventState::empty(),
        })
    }

    fn empty_map() -> KeybindingMap {
        HashMap::new()
    }

    #[test]
    fn ctrl_e_returns_exit() {
        let event = make_key(KeyCode::Char('e'), KeyModifiers::CONTROL);
        assert_eq!(handle_event(event, &empty_map()), Action::Exit);
    }

    #[test]
    fn ctrl_n_returns_new_tab() {
        let event = make_key(KeyCode::Char('n'), KeyModifiers::CONTROL);
        assert_eq!(handle_event(event, &empty_map()), Action::NewTab);
    }

    #[test]
    fn ctrl_tab_returns_next_tab() {
        let event = make_key(KeyCode::Tab, KeyModifiers::CONTROL);
        assert_eq!(handle_event(event, &empty_map()), Action::NextTab);
    }

    #[test]
    fn ctrl_backslash_returns_split_vertical() {
        let event = make_key(KeyCode::Char('\\'), KeyModifiers::CONTROL);
        assert_eq!(handle_event(event, &empty_map()), Action::SplitVertical);
    }

    #[test]
    fn ctrl_minus_returns_split_horizontal() {
        let event = make_key(KeyCode::Char('-'), KeyModifiers::CONTROL);
        assert_eq!(handle_event(event, &empty_map()), Action::SplitHorizontal);
    }

    #[test]
    fn alt_arrow_returns_focus_pane() {
        let left = make_key(KeyCode::Left, KeyModifiers::ALT);
        let right = make_key(KeyCode::Right, KeyModifiers::ALT);
        let up = make_key(KeyCode::Up, KeyModifiers::ALT);
        let down = make_key(KeyCode::Down, KeyModifiers::ALT);

        assert_eq!(handle_event(left, &empty_map()), Action::FocusPane(Direction::Left));
        assert_eq!(handle_event(right, &empty_map()), Action::FocusPane(Direction::Right));
        assert_eq!(handle_event(up, &empty_map()), Action::FocusPane(Direction::Up));
        assert_eq!(handle_event(down, &empty_map()), Action::FocusPane(Direction::Down));
    }

    #[test]
    fn unknown_key_returns_noop() {
        let event = make_key(KeyCode::F(12), KeyModifiers::empty());
        assert_eq!(handle_event(event, &empty_map()), Action::NoOp);
    }

    #[test]
    fn custom_map_overrides_default() {
        let mut map = HashMap::new();
        map.insert("exit".to_string(), "Ctrl+Q".to_string());

        let ctrl_q = make_key(KeyCode::Char('q'), KeyModifiers::CONTROL);
        assert_eq!(handle_event(ctrl_q, &map), Action::Exit);

        let ctrl_e = make_key(KeyCode::Char('e'), KeyModifiers::CONTROL);
        assert_eq!(handle_event(ctrl_e, &map), Action::Exit);
    }

    #[test]
    fn key_event_to_string_ctrl_n() {
        let key = KeyEvent {
            code: KeyCode::Char('n'),
            modifiers: KeyModifiers::CONTROL,
            kind: KeyEventKind::Press,
            state: crossterm::event::KeyEventState::empty(),
        };
        assert_eq!(key_event_to_string(&key), "Ctrl+N");
    }

    #[test]
    fn key_event_to_string_ctrl_shift_c() {
        let key = KeyEvent {
            code: KeyCode::Char('c'),
            modifiers: KeyModifiers::CONTROL | KeyModifiers::SHIFT,
            kind: KeyEventKind::Press,
            state: crossterm::event::KeyEventState::empty(),
        };
        assert_eq!(key_event_to_string(&key), "Ctrl+Shift+C");
    }

    #[test]
    fn mouse_scroll_up_returns_prev_tab() {
        let event = Event::Mouse(MouseEvent {
            kind: MouseEventKind::ScrollUp,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::empty(),
        });
        assert_eq!(handle_event(event, &empty_map()), Action::PrevTab);
    }

    #[test]
    fn mouse_scroll_down_returns_next_tab() {
        let event = Event::Mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::empty(),
        });
        assert_eq!(handle_event(event, &empty_map()), Action::NextTab);
    }
}
