# Lamprey

A template for building k9s-style terminal monitoring apps with Rust. Fork it, define your data sources, and you get a fully interactive TUI with table views, fuzzy command navigation, filtering, detail views, and a page stack -- out of the box.

Built on [ratatui](https://ratatui.rs) 0.30 + [tokio](https://tokio.rs).

## Quick start

```
cargo run
```

You'll see a table of example data. Use `j`/`k` to move, `Enter` to view details, `/` to filter, `:` to switch scopes, `?` for help, `q` to quit.

### CLI flags

```
lamprey [OPTIONS]

Options:
  -c, --config <PATH>      Path to config file (default: ./lamprey.yaml)
      --context <NAME>      Override the active context
```

## What you get

Everything outside `src/resources/` is framework. You shouldn't need to touch it to build a new monitoring app.

| Feature | How it works |
|---------|-------------|
| Sortable, scrollable table | Arrow keys / `j`/`k`, sort by column with `1`-`9` |
| Fuzzy command mode | Press `:`, type a scope name, fuzzy-matched via [nucleo](https://github.com/helix-editor/nucleo) |
| Live row filtering | Press `/`, type to filter (case-insensitive substring) |
| Detail view | Press `Enter` on a row to see its `describe()` output with YAML syntax highlighting |
| Page stack with caching | Navigate into sub-scopes, press `Esc` to go back instantly (cached data) |
| Async data fetching | `fetch()` runs in a spawned tokio task; UI never blocks |
| Auto-refresh | Stale data is re-fetched at each scope's `refresh_interval()` |
| Configurable keybindings | Override any key in `lamprey.yaml` |
| Configurable theme | Colors (named or hex), bold/italic, per UI element |
| Multiple contexts | Switch between environments (prod/staging/etc.) |
| File-based logging | `tracing` output goes to `~/.local/share/lamprey/logs/` |

## Adding a scope

A **scope** is one "view" in the app -- like `pods`, `deployments`, or `services` in k9s. To add one:

### 1. Define your item type and implement `ResourceScope`

Create a new file in `src/resources/`:

```rust
// src/resources/widgets.rs
use async_trait::async_trait;
use color_eyre::Result;
use crate::config::Context;
use crate::scope::{Cell, Column, DetailContent, FetchResult, ResourceScope};

#[derive(Debug, Clone)]
pub struct Widget {
    pub id: String,
    pub name: String,
    pub status: String,
}

pub struct WidgetScope;

#[async_trait]
impl ResourceScope for WidgetScope {
    type Item = Widget;

    fn name(&self) -> &str { "widgets" }

    fn short_names(&self) -> Vec<&str> { vec!["wg"] }

    fn columns(&self) -> Vec<Column> {
        vec![
            Column::new("ID", 12),
            Column::new("NAME", 20).with_weight(3),
            Column::new("STATUS", 10),
        ]
    }

    fn render_row(&self, item: &Widget) -> Vec<Cell> {
        vec![
            Cell::new(&item.id),
            Cell::new(&item.name),
            Cell::new(&item.status),
        ]
    }

    fn sort_key(&self, item: &Widget, col: usize) -> String {
        match col {
            0 => item.id.clone(),
            1 => item.name.clone(),
            2 => item.status.clone(),
            _ => String::new(),
        }
    }

    fn describe(&self, item: &Widget) -> Option<DetailContent> {
        Some(DetailContent::Yaml(format!(
            "id: {}\nname: {}\nstatus: {}",
            item.id, item.name, item.status,
        )))
    }

    async fn fetch(&self, ctx: &Context, _page_token: Option<&str>) -> Result<FetchResult<Widget>> {
        // Use ctx.get_str("endpoint") to read from the active context.
        // This runs in a spawned tokio task -- you can make HTTP calls, query databases, etc.
        let endpoint = ctx.get_str("endpoint").unwrap_or("http://localhost:8080");
        let _url = format!("{}/api/widgets", endpoint);

        // Replace with your real data fetching:
        Ok(FetchResult {
            items: vec![
                Widget { id: "w-001".into(), name: "Sprocket".into(), status: "active".into() },
                Widget { id: "w-002".into(), name: "Gizmo".into(), status: "inactive".into() },
            ],
            next_page: None,
        })
    }
}
```

### 2. Register it

```rust
// src/resources/mod.rs
pub mod example;
pub mod widgets;

use crate::scope::registry::ScopeRegistry;

pub fn register_all(registry: &mut ScopeRegistry) {
    registry.register(example::ExampleScope);
    registry.register(widgets::WidgetScope);
}
```

### 3. Set it as default (optional)

In `lamprey.yaml`:

```yaml
default_scope: widgets
```

That's it. Run the app and you can switch between scopes with `:widgets` or `:wg`.

## ResourceScope trait reference

Required methods:

| Method | Purpose |
|--------|---------|
| `name()` | Primary name used in commands (e.g. `"pods"`) |
| `columns()` | Table column headers with min widths and optional weights |
| `render_row(&self, item) -> Vec<Cell>` | Convert an item into styled table cells |
| `sort_key(&self, item, col) -> String` | Return the string to sort by for a given column index |
| `fetch(&self, ctx, page_token) -> Result<FetchResult<Item>>` | Async data fetching. Runs in a background tokio task. |

Optional methods (have defaults):

| Method | Default | Purpose |
|--------|---------|---------|
| `short_names()` | `vec![]` | Aliases for command mode (e.g. `["po"]`) |
| `describe(item)` | `None` | Detail view content shown on `Enter` |
| `drill_down(item)` | `None` | Navigate into a sub-scope from a selected row |
| `shortcuts()` | `vec![]` | Scope-specific keybindings shown in the status bar |
| `refresh_interval()` | `5s` | How often to auto-refresh data |

### Cell styling

```rust
Cell::new("plain text")
Cell::styled("colored", Style::default().fg(Color::Green))
```

### Column widths

Columns have a `min_width` and a `weight`. Extra horizontal space is distributed proportionally by weight:

```rust
Column::new("NAME", 20).with_weight(3)  // gets 3x the extra space
Column::new("STATUS", 10)               // weight defaults to 1
```

### Detail content

`describe()` returns `Option<DetailContent>`:
- `DetailContent::Yaml(string)` -- displayed with key/value syntax highlighting
- `DetailContent::Text(string)` -- displayed as plain text

### Drill-down

`drill_down()` pushes a new scope onto the page stack. If both `drill_down` and `describe` are implemented, drill-down takes priority on `Enter`.

```rust
fn drill_down(&self, item: &Self::Item) -> Option<Navigation> {
    Some(Navigation {
        scope: "sub-widgets".to_string(),
        filter: Some(item.id.clone()),
    })
}
```

## Configuration

Config is loaded from (in order): `./lamprey.yaml`, then `~/.config/lamprey/lamprey.yaml`.

### Contexts

Contexts let you switch between environments. All values are available in `fetch()` via `ctx.get_str("key")` or the raw `ctx.values` HashMap.

```yaml
context: production
contexts:
  production:
    endpoint: "https://api.example.com"
    token: "prod-token"
  staging:
    endpoint: "https://staging.example.com"
    token: "staging-token"
```

### Keybindings

Override defaults under `keybindings.global` or `keybindings.table`:

```yaml
keybindings:
  global:
    q: quit
    ":": command_mode
    "/": filter_mode
    "?": help
    Esc: back
  table:
    j: down
    k: up
    Enter: select
```

Available actions: `quit`, `command_mode`, `filter_mode`, `help`, `back`, `up`, `down`, `home`, `end`, `page_up`, `page_down`, `select`, `refresh`.

### Theme

Style any UI element with `fg`, `bg` (named color or `"#rrggbb"`), `bold`, and `italic`:

```yaml
theme:
  header:     { fg: yellow, bold: true }
  selected:   { bg: "#3a3a5a" }
  error:      { fg: red }
  breadcrumb: { fg: cyan }
  status_bar: { fg: white, bg: "#2a2a3a" }
  filter_highlight: { fg: green, bold: true }
```

Named colors: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`, `gray`, `darkgray`.

## Architecture

```
Terminal Events ──→ map_event() ──→ Action ──→ update() ──→ state mutation
                                      ↑                        │
Background tasks ─────────────────────┘          spawns ←──────┘
(fetch data, timers)                           tokio tasks
```

- **Elm-inspired loop**: actions in, state mutation, render. No shared mutable state.
- **Single `mpsc` channel**: all events (keyboard, data results, ticks) flow through one `Action` enum.
- **`tokio::select!`** in the main loop multiplexes terminal events, the action channel, and a tick timer.
- **Type-erased scope layer**: you implement the typed `ResourceScope<Item=T>` trait; the framework wraps it into an object-safe `DynScope` for heterogeneous storage. You never see this layer.
- **Page stack**: each page caches its data, scroll position, filter, and sort state. Going back is instant.

## Project structure

```
src/
├── main.rs                 # Entry point, terminal setup, event loop
├── app.rs                  # AppState, update() dispatch
├── action.rs               # Action enum
├── config.rs               # YAML config, Context
├── event.rs                # Crossterm event → Action mapping
├── nav.rs                  # PageStack, CachedPage
├── scope/
│   ├── mod.rs              # ResourceScope trait, type erasure
│   └── registry.rs         # Scope lookup by name/alias
├── ui/
│   ├── mod.rs              # Top-level render
│   ├── theme.rs            # Config → ratatui styles
│   ├── header.rs           # Breadcrumb bar
│   ├── status_bar.rs       # Bottom shortcut hints
│   ├── command_bar.rs      # ":" fuzzy command input
│   ├── filter_bar.rs       # "/" filter input
│   ├── table_view.rs       # Sortable, scrollable table
│   ├── yaml_view.rs        # Detail/describe view
│   └── help_overlay.rs     # "?" help panel
└── resources/              # ← YOU EDIT THIS
    ├── mod.rs              # Register scopes here
    └── example.rs          # Example scope (delete or keep as reference)
```

## Requirements

Rust 1.86+
