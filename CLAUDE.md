# agent-tree

TUI app for orchestrating multiple Claude Code CLI sessions via tmux.

## Build / Test / Lint

```bash
cargo build          # build
cargo test           # run tests
cargo clippy         # lint
cargo fmt --check    # format check
```

## Architecture

```
src/
  main.rs            -- CLI parsing, tmux outer/inner launch, TUI event loop
  app.rs             -- App struct, draw(), key handling, docking logic
  config.rs          -- CLI args (clap), TOML config parsing
  events.rs          -- AppEvent enum, PermissionResponse
  colors.rs          -- Catppuccin Frappe color palette
  hook_server.rs     -- axum HTTP server for Claude Code hooks
  tmux/
    mod.rs           -- TmuxOps trait, constants, RealTmuxOps, MockTmuxOps
  session/
    types.rs         -- Session, SessionStatus, PendingPermission
    manager.rs       -- SessionManager (poll, start, add, remove sessions)
    process.rs       -- start_session_in_tmux, window naming
  tree/
    render.rs        -- build_flat_lines() for tree panel
  ui/
    tree_panel.rs    -- left panel: session list
    detail_panel.rs  -- right panel: session detail + captured output
    status_bar.rs    -- bottom bar: key hints
```

## Key Patterns

- **Tmux abstraction**: `TmuxOps` trait with `RealTmuxOps` / `MockTmuxOps` for testability
- **Event-driven**: `mpsc::UnboundedSender<AppEvent>` channels between hook server, poll timer, and TUI
- **Docking**: Selected session's tmux pane is joined into the TUI window as a side panel
- **Status detection**: Pane content parsing (`detect_activity_from_content`) + hook-driven status updates
