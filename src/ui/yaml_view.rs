use crate::ui::theme::Theme;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

/// State for the scrollable YAML/text detail view.
#[derive(Debug)]
pub struct YamlViewState {
    pub content: String,
    pub title: String,
    pub scroll_offset: u16,
    pub total_lines: u16,
}

impl YamlViewState {
    pub fn new(title: String, content: String) -> Self {
        let total_lines = content.lines().count() as u16;
        Self {
            content,
            title,
            scroll_offset: 0,
            total_lines,
        }
    }

    pub fn scroll_up(&mut self, amount: u16) {
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
    }

    pub fn scroll_down(&mut self, amount: u16, visible_height: u16) {
        let max_scroll = self.total_lines.saturating_sub(visible_height);
        self.scroll_offset = (self.scroll_offset + amount).min(max_scroll);
    }
}

/// Renders a scrollable text/YAML detail view.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    state: &YamlViewState,
    theme: &Theme,
) {
    let block = Block::default()
        .title(state.title.as_str())
        .title_style(theme.header)
        .borders(Borders::ALL)
        .border_style(theme.breadcrumb);

    let inner = block.inner(area);

    let lines: Vec<Line> = state
        .content
        .lines()
        .map(|line| {
            // Basic YAML syntax highlighting
            if let Some((key, value)) = line.split_once(':') {
                Line::from(vec![
                    ratatui::text::Span::styled(
                        format!("{}:", key),
                        theme.breadcrumb,
                    ),
                    ratatui::text::Span::raw(value),
                ])
            } else {
                Line::from(line)
            }
        })
        .collect();

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((state.scroll_offset, 0));

    frame.render_widget(paragraph, area);

    // Scroll indicator
    if state.total_lines > inner.height {
        let pct = if state.total_lines == 0 {
            0
        } else {
            (state.scroll_offset as usize * 100) / state.total_lines as usize
        };
        let indicator = format!(" {}% ", pct);
        let indicator_widget = ratatui::widgets::Paragraph::new(indicator)
            .style(theme.breadcrumb);
        let indicator_area = Rect {
            x: area.x + area.width.saturating_sub(8),
            y: area.y + area.height.saturating_sub(1),
            width: 6,
            height: 1,
        };
        frame.render_widget(indicator_widget, indicator_area);
    }
}
