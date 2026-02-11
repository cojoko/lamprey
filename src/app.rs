use crate::action::{Action, ScopeDataPayload};
use crate::config::{Config, Context};
use crate::nav::{PageStack, SortDir};
use crate::scope::registry::ScopeRegistry;
use crate::ui::command_bar;
use crate::ui::theme::Theme;
use crate::ui::yaml_view::YamlViewState;
use std::time::Instant;
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Command,
    Filter,
}

#[derive(Debug)]
pub enum ViewMode {
    Table,
    Detail(YamlViewState),
}

pub struct AppState {
    pub registry: ScopeRegistry,
    pub page_stack: PageStack,
    pub config: Config,
    pub context: Context,
    pub theme: Theme,
    pub input_mode: InputMode,
    pub view_mode: ViewMode,
    pub input_buffer: String,
    pub show_help: bool,
    pub error_message: Option<String>,
    pub should_quit: bool,
}

impl AppState {
    pub fn new(config: Config, registry: ScopeRegistry) -> Self {
        let context = config.active_context();
        let theme = Theme::from_config(&config.theme);
        let default_scope = config.default_scope.clone();

        let mut state = Self {
            registry,
            page_stack: PageStack::new(),
            config,
            context,
            theme,
            input_mode: InputMode::Normal,
            view_mode: ViewMode::Table,
            input_buffer: String::new(),
            show_help: false,
            error_message: None,
            should_quit: false,
        };

        // Push the default scope as the initial page
        state.page_stack.push(default_scope);

        state
    }

    /// Process an action, mutating state and optionally spawning side effects.
    pub fn update(&mut self, action: Action, tx: &mpsc::UnboundedSender<Action>) {
        // Clear error on any action
        self.error_message = None;

        match action {
            Action::Quit => {
                self.should_quit = true;
            }

            // ── Navigation ──────────────────────────────────────
            Action::Push { scope, filter } => {
                if self.registry.get(&scope).is_some() {
                    let scope_id = self.page_stack.push(scope.clone());
                    if let Some(page) = self.page_stack.current_mut() {
                        page.filter = filter;
                    }
                    self.view_mode = ViewMode::Table;
                    self.spawn_fetch(&scope, scope_id, tx);
                } else {
                    self.error_message = Some(format!("Unknown scope: {}", scope));
                }
            }

            Action::Pop => {
                match &self.view_mode {
                    ViewMode::Detail(_) => {
                        // Return to table view
                        self.view_mode = ViewMode::Table;
                    }
                    ViewMode::Table => {
                        if let Some(_popped) = self.page_stack.pop() {
                            // Returned to previous page (cached data shown instantly)
                            if let Some(page) = self.page_stack.current() {
                                // Refresh if stale
                                if page.is_stale(self.config.refresh_interval) {
                                    let scope_name = page.scope_name.clone();
                                    let scope_id = page.scope_id;
                                    self.spawn_fetch(&scope_name, scope_id, tx);
                                }
                            }
                        }
                    }
                }
            }

            Action::GotoScope(scope) => {
                let resolved = self
                    .registry
                    .resolve_name(&scope)
                    .unwrap_or(scope.clone());
                if self.registry.get(&resolved).is_some() {
                    let scope_id = self.page_stack.goto(resolved.clone());
                    self.view_mode = ViewMode::Table;
                    self.spawn_fetch(&resolved, scope_id, tx);
                } else {
                    self.error_message = Some(format!("Unknown scope: {}", scope));
                }
            }

            // ── Selection & scrolling ───────────────────────────
            Action::Up => {
                match &mut self.view_mode {
                    ViewMode::Detail(state) => {
                        state.scroll_up(1);
                    }
                    ViewMode::Table => {
                        if let Some(page) = self.page_stack.current_mut() {
                            if page.selected_index > 0 {
                                page.selected_index -= 1;
                            }
                            page.ensure_visible();
                        }
                    }
                }
            }

            Action::Down => {
                match &mut self.view_mode {
                    ViewMode::Detail(state) => {
                        state.scroll_down(1, 20);
                    }
                    ViewMode::Table => {
                        if let Some(page) = self.page_stack.current_mut() {
                            let count = page.filtered_count;
                            if count > 0 && page.selected_index < count - 1 {
                                page.selected_index += 1;
                            }
                            page.ensure_visible();
                        }
                    }
                }
            }

            Action::PageUp => {
                match &mut self.view_mode {
                    ViewMode::Detail(state) => {
                        state.scroll_up(20);
                    }
                    ViewMode::Table => {
                        if let Some(page) = self.page_stack.current_mut() {
                            let step = page.visible_height.max(1);
                            page.selected_index = page.selected_index.saturating_sub(step);
                            page.ensure_visible();
                        }
                    }
                }
            }

            Action::PageDown => {
                match &mut self.view_mode {
                    ViewMode::Detail(state) => {
                        state.scroll_down(20, 20);
                    }
                    ViewMode::Table => {
                        if let Some(page) = self.page_stack.current_mut() {
                            let count = page.filtered_count;
                            let step = page.visible_height.max(1);
                            page.selected_index = (page.selected_index + step).min(count.saturating_sub(1));
                            page.ensure_visible();
                        }
                    }
                }
            }

            Action::Home => {
                match &mut self.view_mode {
                    ViewMode::Detail(state) => {
                        state.scroll_offset = 0;
                    }
                    ViewMode::Table => {
                        if let Some(page) = self.page_stack.current_mut() {
                            page.selected_index = 0;
                            page.ensure_visible();
                        }
                    }
                }
            }

            Action::End => {
                match &mut self.view_mode {
                    ViewMode::Detail(state) => {
                        state.scroll_offset = state.total_lines;
                    }
                    ViewMode::Table => {
                        if let Some(page) = self.page_stack.current_mut() {
                            let count = page.filtered_count;
                            if count > 0 {
                                page.selected_index = count - 1;
                            }
                            page.ensure_visible();
                        }
                    }
                }
            }

            Action::Select => {
                if let ViewMode::Table = &self.view_mode {
                    self.handle_select(tx);
                }
            }

            // ── Data lifecycle ──────────────────────────────────
            Action::DataReady { scope_id, data } => {
                if let Some(page) = self.page_stack.current_mut() {
                    if page.scope_id == scope_id {
                        page.data = Some(data.rows);
                        page.fetched_at = Some(Instant::now());
                        page.clamp_selection();

                        // Apply sorting if set
                        if let Some((col, dir)) = page.sort {
                            if let Some(scope) = self.registry.get(&page.scope_name) {
                                if let Some(data) = &mut page.data {
                                    scope.sort_data(data, col, dir);
                                }
                            }
                        }
                    }
                }
            }

            Action::DataError { scope_id, error } => {
                if let Some(page) = self.page_stack.current() {
                    if page.scope_id == scope_id {
                        self.error_message = Some(error);
                    }
                }
            }

            Action::Refresh => {
                if let Some(page) = self.page_stack.current() {
                    let scope_name = page.scope_name.clone();
                    let scope_id = page.scope_id;
                    self.spawn_fetch(&scope_name, scope_id, tx);
                }
            }

            // ── Input modes ─────────────────────────────────────
            Action::EnterCommandMode => {
                self.input_mode = InputMode::Command;
                self.input_buffer.clear();
            }

            Action::EnterFilterMode => {
                self.input_mode = InputMode::Filter;
                self.input_buffer.clear();
                // Initialize with existing filter
                if let Some(page) = self.page_stack.current() {
                    if let Some(filter) = &page.filter {
                        self.input_buffer = filter.clone();
                    }
                }
            }

            Action::ExitInputMode => {
                self.input_mode = InputMode::Normal;
                self.input_buffer.clear();
            }

            Action::InputChar(c) => {
                self.input_buffer.push(c);
                // Live filter update
                if self.input_mode == InputMode::Filter {
                    if let Some(page) = self.page_stack.current_mut() {
                        page.filter = Some(self.input_buffer.clone());
                        page.selected_index = 0;
                        page.scroll_offset = 0;
                    }
                }
            }

            Action::InputBackspace => {
                self.input_buffer.pop();
                // Live filter update
                if self.input_mode == InputMode::Filter {
                    if let Some(page) = self.page_stack.current_mut() {
                        page.filter = if self.input_buffer.is_empty() {
                            None
                        } else {
                            Some(self.input_buffer.clone())
                        };
                        page.selected_index = 0;
                        page.scroll_offset = 0;
                    }
                }
            }

            Action::InputSubmit => {
                match self.input_mode {
                    InputMode::Command => {
                        let input = self.input_buffer.clone();
                        self.input_mode = InputMode::Normal;
                        self.input_buffer.clear();

                        // Resolve the command to a scope
                        let scope_names = self.registry.scope_names();
                        let names_ref: Vec<&str> = scope_names.iter().map(|s| s.as_ref()).collect();
                        if let Some(best) = command_bar::best_match(&input, &names_ref) {
                            let _ = tx.send(Action::GotoScope(best.to_string()));
                        } else if let Some(resolved) = self.registry.resolve_name(&input) {
                            let _ = tx.send(Action::GotoScope(resolved));
                        } else {
                            self.error_message = Some(format!("Unknown command: {}", input));
                        }
                    }
                    InputMode::Filter => {
                        // Filter already applied live, just exit input mode
                        self.input_mode = InputMode::Normal;
                        self.input_buffer.clear();
                    }
                    InputMode::Normal => {}
                }
            }

            // ── Sorting ─────────────────────────────────────────
            Action::SortColumn(col) => {
                if let Some(page) = self.page_stack.current_mut() {
                    let new_sort = match page.sort {
                        Some((c, dir)) if c == col => Some((col, dir.toggle())),
                        _ => Some((col, SortDir::Asc)),
                    };
                    page.sort = new_sort;

                    if let Some((sort_col, sort_dir)) = new_sort {
                        if let Some(scope) = self.registry.get(&page.scope_name) {
                            if let Some(data) = &mut page.data {
                                scope.sort_data(data, sort_col, sort_dir);
                            }
                        }
                    }
                }
            }

            Action::ReverseSortDirection => {
                if let Some(page) = self.page_stack.current_mut() {
                    if let Some((col, dir)) = page.sort {
                        page.sort = Some((col, dir.toggle()));
                        if let Some(scope) = self.registry.get(&page.scope_name) {
                            if let Some(data) = &mut page.data {
                                scope.sort_data(data, col, dir.toggle());
                            }
                        }
                    }
                }
            }

            // ── App ─────────────────────────────────────────────
            Action::ToggleHelp => {
                self.show_help = !self.show_help;
            }

            Action::SwitchContext(name) => {
                if self.config.contexts.contains_key(&name) {
                    self.config.context = name;
                    self.context = self.config.active_context();
                    // Re-fetch current scope with new context
                    let _ = tx.send(Action::Refresh);
                } else {
                    self.error_message = Some(format!("Unknown context: {}", name));
                }
            }

            Action::Tick => {
                // Auto-refresh if data is stale
                if let Some(page) = self.page_stack.current() {
                    if let Some(scope) = self.registry.get(&page.scope_name) {
                        if page.is_stale(scope.refresh_interval()) {
                            let scope_name = page.scope_name.clone();
                            let scope_id = page.scope_id;
                            self.spawn_fetch(&scope_name, scope_id, tx);
                        }
                    }
                }
            }

            Action::Resize(_, _) => {
                // Terminal resize is handled automatically by ratatui
            }
        }
    }

    fn handle_select(&mut self, tx: &mpsc::UnboundedSender<Action>) {
        let (scope_name, selected) = match self.page_stack.current() {
            Some(page) => (page.scope_name.clone(), page.selected_index),
            None => return,
        };

        let scope = match self.registry.get(&scope_name) {
            Some(s) => s,
            None => return,
        };

        let page = self.page_stack.current().unwrap();
        let data = match &page.data {
            Some(d) => d,
            None => return,
        };

        if selected >= data.len() {
            return;
        }

        let item = &data[selected];

        // Try drill-down first, then describe
        if let Some(nav) = scope.drill_down_dyn(item.as_ref()) {
            let _ = tx.send(Action::Push {
                scope: nav.scope,
                filter: nav.filter,
            });
        } else if let Some(detail) = scope.describe_dyn(item.as_ref()) {
            let content = match detail {
                crate::scope::DetailContent::Yaml(y) => y,
                crate::scope::DetailContent::Text(t) => t,
            };
            let title = format!(" {} - item {} ", scope_name, selected);
            self.view_mode = ViewMode::Detail(YamlViewState::new(title, content));
        }
    }

    fn spawn_fetch(
        &self,
        scope_name: &str,
        scope_id: u64,
        tx: &mpsc::UnboundedSender<Action>,
    ) {
        let scope = match self.registry.get(scope_name) {
            Some(s) => s,
            None => return,
        };

        let ctx = self.context.clone();
        let tx = tx.clone();

        tokio::spawn(async move {
            match scope.fetch_dyn(&ctx, None).await {
                Ok(rows) => {
                    let _ = tx.send(Action::DataReady {
                        scope_id,
                        data: ScopeDataPayload { rows },
                    });
                }
                Err(e) => {
                    let _ = tx.send(Action::DataError {
                        scope_id,
                        error: e.to_string(),
                    });
                }
            }
        });
    }
}
