use crate::ui::theme::Theme;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use ratatui::Frame;

/// Renders a floating help panel showing all available keybindings.
pub fn render(frame: &mut Frame, area: Rect, theme: &Theme) {
    // Center the overlay, taking 60% width and 70% height
    let overlay = centered_rect(60, 70, area);

    // Clear the area behind the overlay
    frame.render_widget(Clear, overlay);

    let block = Block::default()
        .title(" Help ")
        .title_style(theme.help_title)
        .borders(Borders::ALL)
        .border_style(theme.help_border);

    let keybindings = vec![
        ("Navigation", vec![
            ("j / ↓", "Move down"),
            ("k / ↑", "Move up"),
            ("g / Home", "Go to top"),
            ("G / End", "Go to bottom"),
            ("PgUp", "Page up"),
            ("PgDn", "Page down"),
            ("Enter", "Select / Describe"),
            ("Esc", "Go back"),
        ]),
        ("Modes", vec![
            (":", "Command mode (switch scope)"),
            ("/", "Filter mode (search rows)"),
            ("?", "Toggle this help"),
        ]),
        ("Sorting", vec![
            ("1-9", "Sort by column N"),
        ]),
        ("General", vec![
            ("q", "Quit"),
            ("Ctrl+C", "Force quit"),
        ]),
    ];

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    for (section, bindings) in &keybindings {
        lines.push(Line::from(Span::styled(
            format!("  {}", section),
            theme.help_title,
        )));
        lines.push(Line::from(""));

        for (key, desc) in bindings {
            lines.push(Line::from(vec![
                Span::raw("    "),
                Span::styled(format!("{:<16}", key), theme.breadcrumb),
                Span::raw(*desc),
            ]));
        }
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled(
        "  Press ? or Esc to close",
        theme.loading,
    )));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, overlay);
}

/// Returns a centered Rect using percentage of the parent area.
fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
