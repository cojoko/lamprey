use crate::ui::theme::Theme;
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher};
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Renders the ":" command input bar with fuzzy-matched suggestions.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    input: &str,
    scope_names: &[&str],
    theme: &Theme,
) {
    let matches = fuzzy_match(input, scope_names);

    let mut spans = vec![
        Span::styled(":", theme.command_prompt),
        Span::raw(input),
    ];

    if !matches.is_empty() {
        spans.push(Span::raw("  "));
        for (i, name) in matches.iter().take(5).enumerate() {
            if i > 0 {
                spans.push(Span::raw(" | "));
            }
            if i == 0 {
                spans.push(Span::styled(*name, theme.filter_highlight));
            } else {
                spans.push(Span::raw(*name));
            }
        }
    }

    let bar = Paragraph::new(Line::from(spans));
    frame.render_widget(bar, area);
}

/// Returns scope names sorted by fuzzy match score (best first).
pub fn fuzzy_match<'a>(input: &str, candidates: &[&'a str]) -> Vec<&'a str> {
    if input.is_empty() {
        return candidates.to_vec();
    }

    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(input, CaseMatching::Ignore, Normalization::Smart);
    let mut scored: Vec<(&str, u32)> = pattern
        .match_list(candidates.iter().copied(), &mut matcher);
    scored.sort_by(|a, b| b.1.cmp(&a.1));
    scored.into_iter().map(|(s, _)| s).collect()
}

/// Returns the best fuzzy match, if any.
pub fn best_match<'a>(input: &str, candidates: &[&'a str]) -> Option<&'a str> {
    fuzzy_match(input, candidates).into_iter().next()
}
