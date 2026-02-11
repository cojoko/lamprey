use std::any::Any;

/// Wrapper for type-erased scope data rows
pub type ScopeData = Vec<Box<dyn Any + Send + Sync>>;

/// All actions flow through this enum via a single mpsc channel.
#[derive(Debug)]
#[allow(dead_code)]
pub enum Action {
    // Navigation
    Push {
        scope: String,
        filter: Option<String>,
    },
    Pop,
    GotoScope(String),

    // Selection & scrolling
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    Select,

    // Data lifecycle
    DataReady {
        scope_id: u64,
        data: ScopeDataPayload,
    },
    DataError {
        scope_id: u64,
        error: String,
    },
    Refresh,

    // Input modes
    EnterCommandMode,
    EnterFilterMode,
    ExitInputMode,
    InputChar(char),
    InputBackspace,
    InputSubmit,

    // Sorting
    SortColumn(usize),
    ReverseSortDirection,

    // App
    Quit,
    ToggleHelp,
    SwitchContext(String),
    Tick,
    Resize(u16, u16),
}

// Debug can't auto-derive for Box<dyn Any>, so we wrap it
pub struct ScopeDataPayload {
    pub rows: ScopeData,
}

impl std::fmt::Debug for ScopeDataPayload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScopeDataPayload")
            .field("row_count", &self.rows.len())
            .finish()
    }
}
