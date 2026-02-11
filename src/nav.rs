use crate::action::ScopeData;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

impl SortDir {
    pub fn toggle(self) -> Self {
        match self {
            SortDir::Asc => SortDir::Desc,
            SortDir::Desc => SortDir::Asc,
        }
    }
}

pub struct CachedPage {
    pub scope_name: String,
    pub data: Option<ScopeData>,
    pub scroll_offset: usize,
    pub selected_index: usize,
    pub filter: Option<String>,
    pub sort: Option<(usize, SortDir)>,
    pub fetched_at: Option<Instant>,
    /// Unique id to correlate async fetch results with the right page
    pub scope_id: u64,
    /// Number of table rows visible in the last render. Set by table_view::render().
    pub visible_height: usize,
    /// Number of rows after filtering. Set by table_view::render().
    pub filtered_count: usize,
}

impl CachedPage {
    pub fn new(scope_name: String, scope_id: u64) -> Self {
        Self {
            scope_name,
            data: None,
            scroll_offset: 0,
            selected_index: 0,
            filter: None,
            sort: None,
            fetched_at: None,
            scope_id,
            visible_height: 0,
            filtered_count: 0,
        }
    }

    /// Adjust scroll_offset so that selected_index is visible.
    pub fn ensure_visible(&mut self) {
        if self.visible_height == 0 {
            return;
        }
        if self.selected_index < self.scroll_offset {
            self.scroll_offset = self.selected_index;
        } else if self.selected_index >= self.scroll_offset + self.visible_height {
            self.scroll_offset = self.selected_index - self.visible_height + 1;
        }
    }

    pub fn is_stale(&self, max_age: std::time::Duration) -> bool {
        match self.fetched_at {
            Some(t) => t.elapsed() > max_age,
            None => true,
        }
    }

    pub fn row_count(&self) -> usize {
        self.data.as_ref().map(|d| d.len()).unwrap_or(0)
    }

    /// Clamp selected_index to valid range
    pub fn clamp_selection(&mut self) {
        let count = self.row_count();
        if count == 0 {
            self.selected_index = 0;
            self.scroll_offset = 0;
        } else if self.selected_index >= count {
            self.selected_index = count - 1;
        }
    }
}

pub struct PageStack {
    pages: Vec<CachedPage>,
    next_scope_id: u64,
}

impl PageStack {
    pub fn new() -> Self {
        Self {
            pages: Vec::new(),
            next_scope_id: 1,
        }
    }

    pub fn next_id(&mut self) -> u64 {
        let id = self.next_scope_id;
        self.next_scope_id += 1;
        id
    }

    pub fn push(&mut self, scope_name: String) -> u64 {
        let id = self.next_id();
        self.pages.push(CachedPage::new(scope_name, id));
        id
    }

    pub fn pop(&mut self) -> Option<CachedPage> {
        if self.pages.len() > 1 {
            self.pages.pop()
        } else {
            None
        }
    }

    pub fn current(&self) -> Option<&CachedPage> {
        self.pages.last()
    }

    pub fn current_mut(&mut self) -> Option<&mut CachedPage> {
        self.pages.last_mut()
    }

    pub fn goto(&mut self, scope_name: String) -> u64 {
        self.pages.clear();
        self.push(scope_name)
    }

    pub fn depth(&self) -> usize {
        self.pages.len()
    }

    pub fn breadcrumbs(&self) -> Vec<&str> {
        self.pages.iter().map(|p| p.scope_name.as_str()).collect()
    }
}
