use crate::ui::theme::Theme;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Renders the "/" filter input bar.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    input: &str,
    match_count: usize,
    total_count: usize,
    theme: &Theme,
) {
    let spans = vec![
        Span::styled("/", theme.command_prompt),
        Span::raw(input),
        Span::raw("  "),
        Span::styled(
            format!("{}/{}", match_count, total_count),
            theme.filter_highlight,
        ),
    ];

    let bar = Paragraph::new(Line::from(spans));
    frame.render_widget(bar, area);
}

/// Returns true if an item's text matches the filter (case-insensitive substring).
pub fn matches_filter(text: &str, filter: &str) -> bool {
    if filter.is_empty() {
        return true;
    }
    text.to_lowercase().contains(&filter.to_lowercase())
}
