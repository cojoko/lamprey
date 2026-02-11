pub mod registry;

use crate::action::ScopeData;
use crate::config::Context;
use crate::nav::SortDir;
use async_trait::async_trait;
use color_eyre::Result;
use ratatui::style::Style;
use std::any::Any;
use std::time::Duration;

/// Column definition for table display
#[derive(Debug, Clone)]
pub struct Column {
    pub name: String,
    pub min_width: u16,
    /// Proportional weight for distributing extra space
    pub weight: u16,
}

impl Column {
    pub fn new(name: impl Into<String>, min_width: u16) -> Self {
        Self {
            name: name.into(),
            min_width,
            weight: 1,
        }
    }

    pub fn with_weight(mut self, weight: u16) -> Self {
        self.weight = weight;
        self
    }
}

/// A styled cell in a table row
#[derive(Debug, Clone)]
pub struct Cell {
    pub content: String,
    pub style: Option<Style>,
}

impl Cell {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            style: None,
        }
    }

    pub fn styled(content: impl Into<String>, style: Style) -> Self {
        Self {
            content: content.into(),
            style: Some(style),
        }
    }
}

/// Content for the detail/describe view
#[derive(Debug, Clone)]
pub enum DetailContent {
    Yaml(String),
    Text(String),
}

/// Navigation target from drill-down
#[derive(Debug, Clone)]
pub struct Navigation {
    pub scope: String,
    pub filter: Option<String>,
}

/// A keyboard shortcut specific to a scope
#[derive(Debug, Clone)]
pub struct Shortcut {
    pub key: char,
    pub label: String,
    pub action: ShortcutAction,
}

#[derive(Debug, Clone)]
pub enum ShortcutAction {
    DrillDown(Navigation),
    Describe,
    Custom(String),
}

/// Result from a data fetch
pub struct FetchResult<T> {
    pub items: Vec<T>,
    pub next_page: Option<String>,
}

/// The main trait users implement. Each ResourceScope defines one "view"
/// in the TUI (e.g., pods, deployments, services).
#[async_trait]
pub trait ResourceScope: Send + Sync + 'static {
    type Item: Clone + Send + Sync + 'static;

    fn name(&self) -> &str;
    fn short_names(&self) -> Vec<&str> {
        vec![]
    }
    fn columns(&self) -> Vec<Column>;
    fn render_row(&self, item: &Self::Item) -> Vec<Cell>;
    fn sort_key(&self, item: &Self::Item, col: usize) -> String;

    fn describe(&self, item: &Self::Item) -> Option<DetailContent> {
        let _ = item;
        None
    }

    fn drill_down(&self, item: &Self::Item) -> Option<Navigation> {
        let _ = item;
        None
    }

    fn shortcuts(&self) -> Vec<Shortcut> {
        vec![]
    }

    async fn fetch(
        &self,
        ctx: &Context,
        page_token: Option<&str>,
    ) -> Result<FetchResult<Self::Item>>;

    fn refresh_interval(&self) -> Duration {
        Duration::from_secs(5)
    }
}

// ── Type erasure layer ────────────────────────────────────────────

/// Object-safe trait that the framework uses internally.
/// Users never interact with this directly.
#[async_trait]
pub trait DynScope: Send + Sync {
    fn name(&self) -> &str;
    fn short_names(&self) -> Vec<&str>;
    fn columns(&self) -> Vec<Column>;
    fn shortcuts(&self) -> Vec<Shortcut>;
    fn refresh_interval(&self) -> Duration;

    fn render_row_dyn(&self, item: &dyn Any) -> Vec<Cell>;
    fn sort_key_dyn(&self, item: &dyn Any, col: usize) -> String;
    fn describe_dyn(&self, item: &dyn Any) -> Option<DetailContent>;
    fn drill_down_dyn(&self, item: &dyn Any) -> Option<Navigation>;

    fn sort_data(&self, data: &mut ScopeData, col: usize, dir: SortDir);

    async fn fetch_dyn(&self, ctx: &Context, page_token: Option<&str>) -> Result<ScopeData>;
}

/// Wraps a concrete ResourceScope into a DynScope.
pub struct ScopeWrapper<S: ResourceScope> {
    inner: S,
}

impl<S: ResourceScope> ScopeWrapper<S> {
    pub fn new(scope: S) -> Self {
        Self { inner: scope }
    }

    fn downcast<'a>(&self, item: &'a dyn Any) -> &'a S::Item {
        item.downcast_ref::<S::Item>()
            .expect("ScopeWrapper: type mismatch in downcast")
    }
}

#[async_trait]
impl<S: ResourceScope> DynScope for ScopeWrapper<S> {
    fn name(&self) -> &str {
        self.inner.name()
    }

    fn short_names(&self) -> Vec<&str> {
        self.inner.short_names()
    }

    fn columns(&self) -> Vec<Column> {
        self.inner.columns()
    }

    fn shortcuts(&self) -> Vec<Shortcut> {
        self.inner.shortcuts()
    }

    fn refresh_interval(&self) -> Duration {
        self.inner.refresh_interval()
    }

    fn render_row_dyn(&self, item: &dyn Any) -> Vec<Cell> {
        self.inner.render_row(self.downcast(item))
    }

    fn sort_key_dyn(&self, item: &dyn Any, col: usize) -> String {
        self.inner.sort_key(self.downcast(item), col)
    }

    fn describe_dyn(&self, item: &dyn Any) -> Option<DetailContent> {
        self.inner.describe(self.downcast(item))
    }

    fn drill_down_dyn(&self, item: &dyn Any) -> Option<Navigation> {
        self.inner.drill_down(self.downcast(item))
    }

    fn sort_data(&self, data: &mut ScopeData, col: usize, dir: SortDir) {
        data.sort_by(|a, b| {
            let ka = self.inner.sort_key(self.downcast(a.as_ref()), col);
            let kb = self.inner.sort_key(self.downcast(b.as_ref()), col);
            match dir {
                SortDir::Asc => ka.cmp(&kb),
                SortDir::Desc => kb.cmp(&ka),
            }
        });
    }

    async fn fetch_dyn(&self, ctx: &Context, page_token: Option<&str>) -> Result<ScopeData> {
        let result = self.inner.fetch(ctx, page_token).await?;
        let rows: ScopeData = result
            .items
            .into_iter()
            .map(|item| Box::new(item) as Box<dyn Any + Send + Sync>)
            .collect();
        Ok(rows)
    }
}
