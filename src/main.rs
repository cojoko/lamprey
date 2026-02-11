#![allow(dead_code)]

mod action;
mod app;
mod config;
mod event;
mod nav;
mod resources;
mod scope;
mod ui;

use crate::action::Action;
use crate::app::AppState;
use crate::config::Config;
use crate::scope::registry::ScopeRegistry;

use clap::Parser;
use color_eyre::Result;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use futures::StreamExt;
use ratatui::prelude::*;
use std::path::PathBuf;
use tokio::sync::mpsc;

#[derive(Parser, Debug)]
#[command(name = "lamprey", about = "k9s-style TUI monitoring template")]
struct Cli {
    /// Path to config file
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Override the active context
    #[arg(long)]
    context: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Install color-eyre panic handler
    color_eyre::install()?;

    let cli = Cli::parse();

    // Set up file-based tracing
    let log_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("lamprey")
        .join("logs");
    std::fs::create_dir_all(&log_dir)?;
    let file_appender = tracing_appender::rolling::daily(&log_dir, "lamprey.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("lamprey starting");

    // Load config
    let mut config = Config::load(cli.config.as_deref())?;
    if let Some(ctx) = cli.context {
        config.context = ctx;
    }

    // Register scopes
    let mut registry = ScopeRegistry::new();
    resources::register_all(&mut registry);

    // Initialize app state
    let mut state = AppState::new(config, registry);

    // Create action channel
    let (action_tx, mut action_rx) = mpsc::unbounded_channel::<Action>();

    // Trigger initial data fetch
    let _ = action_tx.send(Action::Refresh);

    // Set up terminal
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Set up panic hook to restore terminal
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(std::io::stdout(), LeaveAlternateScreen);
        original_hook(info);
    }));

    // Event stream
    let mut event_stream = crossterm::event::EventStream::new();

    // Tick interval for auto-refresh
    let mut tick_interval = tokio::time::interval(std::time::Duration::from_secs(1));

    // Main event loop
    loop {
        // 1. Render
        terminal.draw(|frame| ui::render(frame, &mut state))?;

        // 2. Wait for next event
        tokio::select! {
            // Terminal events (key press, resize, etc.)
            maybe_event = event_stream.next() => {
                if let Some(Ok(evt)) = maybe_event {
                    if let Some(action) = event::map_event(
                        evt,
                        &state.input_mode,
                        &state.config.keybindings,
                    ) {
                        // If help is shown and we get a non-help action, close help first
                        if state.show_help {
                            match &action {
                                Action::ToggleHelp | Action::Quit => {
                                    state.update(action, &action_tx);
                                }
                                _ => {
                                    // Close help, swallow the key
                                    state.show_help = false;
                                }
                            }
                        } else {
                            state.update(action, &action_tx);
                        }
                    }
                } else {
                    // Stream ended or error
                    break;
                }
            }

            // Actions from background tasks
            Some(action) = action_rx.recv() => {
                state.update(action, &action_tx);
            }

            // Periodic tick
            _ = tick_interval.tick() => {
                state.update(Action::Tick, &action_tx);
            }
        }

        if state.should_quit {
            break;
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    tracing::info!("lamprey exiting");
    Ok(())
}
