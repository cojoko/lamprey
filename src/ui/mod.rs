pub mod command_bar;
pub mod filter_bar;
pub mod header;
pub mod help_overlay;
pub mod status_bar;
pub mod table_view;
pub mod theme;
pub mod yaml_view;

use crate::app::{AppState, InputMode, ViewMode};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::Frame;

/// Top-level render function. Draws the full UI based on current app state.
pub fn render(frame: &mut Frame, state: &mut AppState) {
    let area = frame.area();

    // Layout: header (1 line) | main content | status/input bar (1 line)
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),  // header
            Constraint::Min(3),    // main content
            Constraint::Length(1), // status bar / input bar
        ])
        .split(area);

    let header_area = chunks[0];
    let main_area = chunks[1];
    let bottom_area = chunks[2];

    // Header breadcrumbs
    let breadcrumbs = state.page_stack.breadcrumbs();
    header::render(
        frame,
        header_area,
        &state.context.name,
        &breadcrumbs,
        &state.theme,
    );

    // Main content area
    match &state.view_mode {
        ViewMode::Table => {
            let scope = state.page_stack.current()
                .and_then(|p| state.registry.get(&p.scope_name));
            if let Some(scope) = scope {
                let page = state.page_stack.current_mut().unwrap();
                table_view::render(frame, main_area, page, &scope, &state.theme);
            }
        }
        ViewMode::Detail(yaml_state) => {
            yaml_view::render(frame, main_area, yaml_state, &state.theme);
        }
    }

    // Bottom bar: depends on input mode
    match &state.input_mode {
        InputMode::Command => {
            let scope_names = state.registry.scope_names();
            let names_ref: Vec<&str> = scope_names.iter().map(|s| s.as_ref()).collect();
            command_bar::render(
                frame,
                bottom_area,
                &state.input_buffer,
                &names_ref,
                &state.theme,
            );
        }
        InputMode::Filter => {
            let (match_count, total_count) = if let Some(page) = state.page_stack.current() {
                if let Some(scope) = state.registry.get(&page.scope_name) {
                    let total = page.data.as_ref().map(|d| d.len()).unwrap_or(0);
                    let matches = table_view::filtered_row_count(page, &scope);
                    (matches, total)
                } else {
                    (0, 0)
                }
            } else {
                (0, 0)
            };
            filter_bar::render(
                frame,
                bottom_area,
                &state.input_buffer,
                match_count,
                total_count,
                &state.theme,
            );
        }
        InputMode::Normal => {
            let shortcuts = state
                .page_stack
                .current()
                .and_then(|p| state.registry.get(&p.scope_name))
                .map(|s| s.shortcuts())
                .unwrap_or_default();
            let (row_count, selected) = state
                .page_stack
                .current()
                .map(|p| (p.filtered_count, p.selected_index))
                .unwrap_or((0, 0));
            status_bar::render(
                frame,
                bottom_area,
                &state.input_mode,
                &shortcuts,
                row_count,
                selected,
                &state.theme,
            );
        }
    }

    // Help overlay (on top of everything)
    if state.show_help {
        help_overlay::render(frame, area, &state.theme);
    }

    // Error toast
    if let Some(error) = &state.error_message {
        let error_area = ratatui::layout::Rect {
            x: area.x + 1,
            y: area.y + area.height.saturating_sub(2),
            width: area.width.saturating_sub(2),
            height: 1,
        };
        let error_widget = ratatui::widgets::Paragraph::new(error.as_str())
            .style(state.theme.error);
        frame.render_widget(error_widget, error_area);
    }
}
