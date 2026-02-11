use crate::config::{StyleDef, ThemeConfig};
use ratatui::style::{Color, Modifier, Style};

/// Resolved theme with ratatui styles
pub struct Theme {
    pub header: Style,
    pub selected: Style,
    pub error: Style,
    pub breadcrumb: Style,
    pub status_bar: Style,
    pub filter_highlight: Style,
    pub table_header: Style,
    pub normal: Style,
    pub loading: Style,
    pub command_prompt: Style,
    pub help_border: Style,
    pub help_title: Style,
}

impl Theme {
    pub fn from_config(config: &ThemeConfig) -> Self {
        Self {
            header: resolve_style(&config.header, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            selected: resolve_style(&config.selected, Style::default().bg(Color::Rgb(58, 58, 90))),
            error: resolve_style(&config.error, Style::default().fg(Color::Red)),
            breadcrumb: resolve_style(&config.breadcrumb, Style::default().fg(Color::Cyan)),
            status_bar: resolve_style(&config.status_bar, Style::default().fg(Color::White).bg(Color::Rgb(42, 42, 58))),
            filter_highlight: resolve_style(&config.filter_highlight, Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            table_header: Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            normal: Style::default(),
            loading: Style::default().fg(Color::DarkGray),
            command_prompt: Style::default().fg(Color::Cyan),
            help_border: Style::default().fg(Color::Cyan),
            help_title: Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        }
    }
}

fn resolve_style(def: &StyleDef, default: Style) -> Style {
    let mut style = Style::default();
    let has_any = def.fg.is_some() || def.bg.is_some() || def.bold || def.italic;
    if !has_any {
        return default;
    }

    if let Some(fg) = &def.fg {
        if let Some(color) = parse_color(fg) {
            style = style.fg(color);
        }
    }
    if let Some(bg) = &def.bg {
        if let Some(color) = parse_color(bg) {
            style = style.bg(color);
        }
    }
    if def.bold {
        style = style.add_modifier(Modifier::BOLD);
    }
    if def.italic {
        style = style.add_modifier(Modifier::ITALIC);
    }
    style
}

fn parse_color(s: &str) -> Option<Color> {
    match s.to_lowercase().as_str() {
        "black" => Some(Color::Black),
        "red" => Some(Color::Red),
        "green" => Some(Color::Green),
        "yellow" => Some(Color::Yellow),
        "blue" => Some(Color::Blue),
        "magenta" => Some(Color::Magenta),
        "cyan" => Some(Color::Cyan),
        "white" => Some(Color::White),
        "gray" | "grey" => Some(Color::Gray),
        "darkgray" | "darkgrey" => Some(Color::DarkGray),
        s if s.starts_with('#') && s.len() == 7 => {
            let r = u8::from_str_radix(&s[1..3], 16).ok()?;
            let g = u8::from_str_radix(&s[3..5], 16).ok()?;
            let b = u8::from_str_radix(&s[5..7], 16).ok()?;
            Some(Color::Rgb(r, g, b))
        }
        _ => None,
    }
}
