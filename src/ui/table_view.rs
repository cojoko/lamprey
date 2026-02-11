use crate::nav::{CachedPage, SortDir};
use crate::scope::{Column, DynScope};
use crate::ui::filter_bar;
use crate::ui::theme::Theme;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Row, Table};
use ratatui::Frame;
use std::sync::Arc;

/// Renders a sortable, scrollable table for the current page.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    page: &mut CachedPage,
    scope: &Arc<dyn DynScope>,
    theme: &Theme,
) {
    let columns = scope.columns();

    // Store visible height (area minus 1 row for the header)
    page.visible_height = area.height.saturating_sub(1) as usize;

    if page.data.is_none() {
        let loading = ratatui::widgets::Paragraph::new("Loading...")
            .style(theme.loading);
        frame.render_widget(loading, area);
        return;
    }

    let data = page.data.as_ref().unwrap();

    // Filter rows
    let filtered_indices: Vec<usize> = if let Some(filter) = &page.filter {
        data.iter()
            .enumerate()
            .filter(|(_, item)| {
                let cells = scope.render_row_dyn(item.as_ref());
                let text: String = cells.iter().map(|c| c.content.as_str()).collect::<Vec<_>>().join(" ");
                filter_bar::matches_filter(&text, filter)
            })
            .map(|(i, _)| i)
            .collect()
    } else {
        (0..data.len()).collect()
    };

    let total_rows = filtered_indices.len();
    page.filtered_count = total_rows;

    // Build header
    let header_cells: Vec<Span> = columns
        .iter()
        .enumerate()
        .map(|(i, col)| {
            let mut label = col.name.clone();
            if let Some((sort_col, sort_dir)) = &page.sort {
                if *sort_col == i {
                    let arrow = match sort_dir {
                        SortDir::Asc => " ▲",
                        SortDir::Desc => " ▼",
                    };
                    label.push_str(arrow);
                }
            }
            Span::styled(label, theme.table_header)
        })
        .collect();
    let header = Row::new(header_cells.into_iter().map(Line::from));

    // Build visible rows (area minus 1 header row, no borders)
    let visible_height = page.visible_height;
    let scroll = page.scroll_offset;
    let end = (scroll + visible_height).min(total_rows);

    let rows: Vec<Row> = filtered_indices[scroll..end]
        .iter()
        .enumerate()
        .map(|(visible_idx, &data_idx)| {
            let cells = scope.render_row_dyn(data[data_idx].as_ref());
            let is_selected = scroll + visible_idx == page.selected_index;

            let styled_cells: Vec<Line> = cells
                .into_iter()
                .map(|cell| {
                    let style = if is_selected {
                        theme.selected
                    } else {
                        cell.style.unwrap_or(theme.normal)
                    };
                    Line::from(Span::styled(cell.content, style))
                })
                .collect();

            let row = Row::new(styled_cells);
            if is_selected {
                row.style(theme.selected)
            } else {
                row
            }
        })
        .collect();

    // Build constraints from column definitions
    let constraints: Vec<Constraint> = compute_column_widths(&columns, area.width.saturating_sub(2));

    let table = Table::new(rows, &constraints)
        .header(header)
        .block(Block::default().borders(Borders::NONE))
        .column_spacing(1)
        .row_highlight_style(theme.selected.add_modifier(Modifier::BOLD));

    frame.render_widget(table, area);

    // Show empty state
    if total_rows == 0 && page.data.is_some() {
        let msg = if page.filter.is_some() {
            "No matching rows"
        } else {
            "No data"
        };
        let empty = ratatui::widgets::Paragraph::new(msg)
            .style(theme.loading)
            .alignment(ratatui::layout::Alignment::Center);
        let centered = Rect {
            y: area.y + area.height / 2,
            height: 1,
            ..area
        };
        frame.render_widget(empty, centered);
    }
}

/// Returns the number of rows that match the current filter.
pub fn filtered_row_count(page: &CachedPage, scope: &Arc<dyn DynScope>) -> usize {
    let data = match &page.data {
        Some(d) => d,
        None => return 0,
    };

    if let Some(filter) = &page.filter {
        data.iter()
            .filter(|item| {
                let cells = scope.render_row_dyn(item.as_ref());
                let text: String = cells.iter().map(|c| c.content.as_str()).collect::<Vec<_>>().join(" ");
                filter_bar::matches_filter(&text, filter)
            })
            .count()
    } else {
        data.len()
    }
}

fn compute_column_widths(columns: &[Column], available: u16) -> Vec<Constraint> {
    let total_min: u16 = columns.iter().map(|c| c.min_width).sum();
    let spacing = columns.len().saturating_sub(1) as u16;

    if total_min + spacing >= available {
        // Not enough space, just use min widths
        columns.iter().map(|c| Constraint::Min(c.min_width)).collect()
    } else {
        let extra = available - total_min - spacing;
        let total_weight: u16 = columns.iter().map(|c| c.weight).sum();

        columns
            .iter()
            .map(|c| {
                let bonus = if total_weight > 0 {
                    (extra as u32 * c.weight as u32 / total_weight as u32) as u16
                } else {
                    0
                };
                Constraint::Length(c.min_width + bonus)
            })
            .collect()
    }
}
