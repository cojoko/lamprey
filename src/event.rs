use crate::action::Action;
use crate::app::InputMode;
use crate::config::KeybindingsConfig;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

/// Maps a crossterm terminal event to an Action based on current input mode.
pub fn map_event(
    event: Event,
    mode: &InputMode,
    keybindings: &KeybindingsConfig,
) -> Option<Action> {
    match event {
        Event::Key(key) => map_key(key, mode, keybindings),
        Event::Resize(w, h) => Some(Action::Resize(w, h)),
        _ => None,
    }
}

fn map_key(
    key: KeyEvent,
    mode: &InputMode,
    keybindings: &KeybindingsConfig,
) -> Option<Action> {
    // Ctrl-C always quits
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Some(Action::Quit);
    }

    match mode {
        InputMode::Normal => map_normal_key(key, keybindings),
        InputMode::Command | InputMode::Filter => map_input_key(key),
    }
}

fn map_normal_key(key: KeyEvent, keybindings: &KeybindingsConfig) -> Option<Action> {
    // First try config-based keybindings
    let key_str = key_to_string(&key);

    // Check global keybindings
    if let Some(action) = keybindings.global.get(&key_str) {
        return action_from_string(action);
    }

    // Check table keybindings
    if let Some(action) = keybindings.table.get(&key_str) {
        return action_from_string(action);
    }

    // Default keybindings (fallback)
    match key.code {
        KeyCode::Char('q') => Some(Action::Quit),
        KeyCode::Char(':') => Some(Action::EnterCommandMode),
        KeyCode::Char('/') => Some(Action::EnterFilterMode),
        KeyCode::Char('?') => Some(Action::ToggleHelp),
        KeyCode::Esc => Some(Action::Pop),
        KeyCode::Char('j') | KeyCode::Down => Some(Action::Down),
        KeyCode::Char('k') | KeyCode::Up => Some(Action::Up),
        KeyCode::Char('g') | KeyCode::Home => Some(Action::Home),
        KeyCode::Char('G') | KeyCode::End => Some(Action::End),
        KeyCode::PageUp => Some(Action::PageUp),
        KeyCode::PageDown => Some(Action::PageDown),
        KeyCode::Enter => Some(Action::Select),
        // Number keys for sort columns
        KeyCode::Char(c) if c.is_ascii_digit() => {
            let col = c.to_digit(10).unwrap() as usize;
            if col > 0 {
                Some(Action::SortColumn(col - 1))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn map_input_key(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Esc => Some(Action::ExitInputMode),
        KeyCode::Enter => Some(Action::InputSubmit),
        KeyCode::Backspace => Some(Action::InputBackspace),
        KeyCode::Char(c) => Some(Action::InputChar(c)),
        _ => None,
    }
}

fn key_to_string(key: &KeyEvent) -> String {
    match key.code {
        KeyCode::Char(c) => c.to_string(),
        KeyCode::Enter => "Enter".to_string(),
        KeyCode::Esc => "Esc".to_string(),
        KeyCode::Up => "Up".to_string(),
        KeyCode::Down => "Down".to_string(),
        KeyCode::Left => "Left".to_string(),
        KeyCode::Right => "Right".to_string(),
        KeyCode::Home => "Home".to_string(),
        KeyCode::End => "End".to_string(),
        KeyCode::PageUp => "PageUp".to_string(),
        KeyCode::PageDown => "PageDown".to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::Backspace => "Backspace".to_string(),
        _ => format!("{:?}", key.code),
    }
}

fn action_from_string(s: &str) -> Option<Action> {
    match s {
        "quit" => Some(Action::Quit),
        "command_mode" => Some(Action::EnterCommandMode),
        "filter_mode" => Some(Action::EnterFilterMode),
        "help" => Some(Action::ToggleHelp),
        "back" => Some(Action::Pop),
        "up" => Some(Action::Up),
        "down" => Some(Action::Down),
        "home" => Some(Action::Home),
        "end" => Some(Action::End),
        "page_up" => Some(Action::PageUp),
        "page_down" => Some(Action::PageDown),
        "select" => Some(Action::Select),
        "refresh" => Some(Action::Refresh),
        _ => None,
    }
}
