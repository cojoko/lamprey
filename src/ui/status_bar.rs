use crate::app::InputMode;
use crate::scope::Shortcut;
use crate::ui::theme::Theme;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Renders the bottom status bar showing mode and available shortcuts.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    mode: &InputMode,
    shortcuts: &[Shortcut],
    row_count: usize,
    selected: usize,
    theme: &Theme,
) {
    let mode_str = match mode {
        InputMode::Normal => "",
        InputMode::Command => "COMMAND",
        InputMode::Filter => "FILTER",
    };

    let mut spans = vec![];

    if !mode_str.is_empty() {
        spans.push(Span::styled(
            format!(" {} ", mode_str),
            theme.filter_highlight,
        ));
        spans.push(Span::raw(" "));
    }

    // Default shortcuts
    let hints = [
        ("q", "Quit"),
        (":", "Command"),
        ("/", "Filter"),
        ("?", "Help"),
        ("Esc", "Back"),
    ];

    for (key, label) in &hints {
        spans.push(Span::styled(format!("<{}>", key), theme.breadcrumb));
        spans.push(Span::raw(format!(" {} ", label)));
    }

    // Scope-specific shortcuts
    for shortcut in shortcuts {
        spans.push(Span::styled(
            format!("<{}>", shortcut.key),
            theme.breadcrumb,
        ));
        spans.push(Span::raw(format!(" {} ", shortcut.label)));
    }

    // Row count on the right side
    let position_info = if row_count > 0 {
        format!(" {}/{} ", selected + 1, row_count)
    } else {
        " 0/0 ".to_string()
    };

    // Fill remaining space then show position
    let hints_width: usize = spans.iter().map(|s| s.content.len()).sum();
    let remaining = area.width as usize - hints_width.min(area.width as usize);
    let padding = remaining.saturating_sub(position_info.len());
    spans.push(Span::raw(" ".repeat(padding)));
    spans.push(Span::styled(position_info, theme.breadcrumb));

    let bar = Paragraph::new(Line::from(spans)).style(theme.status_bar);
    frame.render_widget(bar, area);
}
