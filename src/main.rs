mod app;
mod colors;
mod config;
mod events;
mod git;
mod hook_server;
mod session;
mod tmux;
mod tree;
mod ui;


use anyhow::Result;
use clap::Parser;
use crossterm::{
    event::{self, DisableFocusChange, DisableMouseCapture, EnableFocusChange, EnableMouseCapture, Event, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

use app::App;
use config::{Cli, Config};
use events::AppEvent;
use tmux::{RealTmuxOps, TmuxOps, TMUX_SERVER, TMUX_SESSION, TUI_WINDOW};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::load(&cli.config)?;
    let tmux: Arc<dyn TmuxOps> = Arc::new(RealTmuxOps);

    if cli.inner {
        // Inner mode: running inside tmux, start the actual TUI
        run_tui(config, tmux).await
    } else if std::env::var("TMUX").is_ok() {
        // Already inside tmux — run TUI directly (no nesting)
        run_tui(config, tmux).await
    } else {
        // Outer mode: set up tmux session and attach
        run_outer(&cli, tmux)
    }
}

/// Outer launch: create tmux session, launch TUI as window 0, attach.
fn run_outer(cli: &Cli, tmux: Arc<dyn TmuxOps>) -> Result<()> {
    // Check tmux is available
    let status = std::process::Command::new("tmux")
        .arg("-V")
        .output();
    if status.is_err() {
        anyhow::bail!("tmux is not installed or not in PATH");
    }

    let cwd = std::env::current_dir()?.to_string_lossy().to_string();

    // Kill existing session if any
    if tmux.has_session(TMUX_SERVER, TMUX_SESSION)? {
        std::process::Command::new("tmux")
            .args(["-L", TMUX_SERVER, "kill-session", "-t", TMUX_SESSION])
            .output()?;
    }

    // Create fresh tmux session with the TUI window
    tmux.create_session(TMUX_SERVER, TMUX_SESSION, TUI_WINDOW, &cwd)?;

    // Enable truecolor support in the tmux server
    std::process::Command::new("tmux")
        .args(["-L", TMUX_SERVER, "set-option", "-g", "default-terminal", "tmux-256color"])
        .output()?;
    std::process::Command::new("tmux")
        .args(["-L", TMUX_SERVER, "set-option", "-ga", "terminal-overrides", ",*:Tc"])
        .output()?;
    std::process::Command::new("tmux")
        .args(["-L", TMUX_SERVER, "set-option", "-g", "focus-events", "on"])
        .output()?;

    // Absolutize config path so the inner process can find it
    let config_path = if cli.config.exists() {
        std::fs::canonicalize(&cli.config)?
            .to_string_lossy()
            .to_string()
    } else {
        cli.config.to_string_lossy().to_string()
    };
    let exe = std::env::current_exe()?.to_string_lossy().to_string();

    // Send keys to run ourselves in --inner mode inside the tmux window
    // Set TERM and COLORTERM so the TUI gets truecolor support inside tmux
    let inner_cmd = format!(
        "TERM=tmux-256color COLORTERM=truecolor {} -c '{}' --inner",
        exe, config_path
    );
    tmux.send_keys(TMUX_SERVER, &tmux::session_target(TUI_WINDOW), &inner_cmd)?;

    // Attach to the tmux session
    tmux.attach(TMUX_SERVER, TMUX_SESSION)?;

    Ok(())
}

/// Inner TUI: the actual ratatui event loop running inside tmux.
async fn run_tui(config: Config, tmux: Arc<dyn TmuxOps>) -> Result<()> {
    let (tx, mut rx) = mpsc::unbounded_channel::<AppEvent>();

    // Start the hook server in background
    let hook_port = config.hook_port;
    let hook_tx = tx.clone();
    tokio::spawn(async move {
        if let Err(e) = hook_server::run_hook_server(hook_port, hook_tx).await {
            eprintln!("Hook server error: {}", e);
        }
    });

    // Start poll timer (every 2 seconds)
    let poll_tx = tx.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(2));
        loop {
            interval.tick().await;
            if poll_tx.send(AppEvent::PollTick).is_err() {
                break;
            }
        }
    });

    let mut app = App::new(&config, tx.clone(), tmux);

    // Start auto-start sessions
    app.session_manager.start_all_sessions()?;
    app.rebuild_tree();

    // Set up Tab binding for focus toggle and dock first selected session
    app.setup_tab_binding()?;
    app.sync_docked_session()?;

    // Terminal setup
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture, EnableFocusChange)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Main event loop
    let result = run_loop(&mut terminal, &mut app, &mut rx).await;

    // Cleanup
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
        DisableFocusChange
    )?;
    terminal.show_cursor()?;

    result
}

async fn run_loop<B: ratatui::backend::Backend + io::Write>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    rx: &mut mpsc::UnboundedReceiver<AppEvent>,
) -> Result<()> {
    loop {
        terminal.draw(|f| app.draw(f))?;

        tokio::select! {
            _ = tokio::task::spawn_blocking(|| event::poll(Duration::from_millis(50))) => {
                while event::poll(Duration::from_millis(0))? {
                    match event::read()? {
                        Event::Key(key) => {
                            if key.kind == KeyEventKind::Press {
                                app.handle_key(key.code)?;
                                if app.should_quit {
                                    return Ok(());
                                }
                            }
                        }
                        Event::Mouse(mouse) => {
                            app.handle_mouse(mouse)?;
                        }
                        Event::FocusGained => {
                            app.tui_active = true;
                        }
                        Event::FocusLost => {
                            app.tui_active = false;
                        }
                        _ => {}
                    }
                }
            }
            Some(event) = rx.recv() => {
                app.handle_app_event(event);
            }
        }
    }
}
