use crate::ui::theme::Theme;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Renders the breadcrumb header bar: context > scope > scope > ...
pub fn render(
    frame: &mut Frame,
    area: Rect,
    context_name: &str,
    breadcrumbs: &[&str],
    theme: &Theme,
) {
    let mut spans = vec![
        Span::styled(context_name, theme.breadcrumb),
    ];

    for crumb in breadcrumbs {
        spans.push(Span::raw(" > "));
        spans.push(Span::styled(*crumb, theme.header));
    }

    let line = Line::from(spans);
    let header = Paragraph::new(line);
    frame.render_widget(header, area);
}
