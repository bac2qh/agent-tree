# agent-tree

A terminal UI for orchestrating multiple Claude Code sessions in parallel. Built with Rust, ratatui, and tmux.

## How it works

agent-tree runs inside a tmux session. Each Claude Code session gets its own tmux window. The TUI polls tmux pane content to show live status, and an HTTP hook server intercepts permission requests so you can approve/deny tools without leaving the dashboard.

```
┌─────────────────────────┬──────────────────────────────────────┐
│  Sessions               │  Detail Panel                        │
│                         │                                      │
│  > refactor auth * RUN  │  (captured tmux pane output)         │
│    ~/Work/proj  main    │                                      │
│                         │                                      │
│    add tests   o PEND   │                                      │
│    ~/Work/proj  main    │                                      │
│                         │                                      │
│    migrate DB  ! PERM   │                                      │
│    ~/Work/beta  dev ?1  │                                      │
│                         │                                      │
└─────────────────────────┴──────────────────────────────────────┘
 [j/k] Navigate  [s] Start  [S] Start all  [Enter] Zoom in  ...
```

## Requirements

- Rust 1.85+ (edition 2024)
- tmux
- Claude Code CLI (`claude`) — or use mock scripts for testing

## Install

```sh
cargo build --release
cp target/release/agent-tree ~/.local/bin/
```

## Configuration

Create an `orchestrator.toml`:

```toml
hook_port = 19280

[[sessions]]
name = "refactor auth"
project_dir = "/path/to/project"
prompt = "Refactor the auth module"
allowed_tools = ["Read", "Edit", "Bash"]
group = "project-alpha"
auto_start = false

[[sessions]]
name = "add tests"
project_dir = "/path/to/project"
prompt = "Add unit tests for the utils module"
group = "project-alpha"
auto_start = false
```

### Config fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `hook_port` | `u16` | `19280` | Port for the permission hook HTTP server |
| `sessions[].name` | `string` | required | Display name for the session |
| `sessions[].project_dir` | `string` | required | Working directory for Claude |
| `sessions[].prompt` | `string` | required | Prompt to send to Claude |
| `sessions[].allowed_tools` | `string[]` | `[]` | Tools to pass via `--allowedTools` |
| `sessions[].group` | `string` | `"default"` | Group label (for display) |
| `sessions[].auto_start` | `bool` | `false` | Start automatically on launch |
| `sessions[].command` | `string` | `None` | Override the command (use for mock testing) |

## Usage

```sh
# Run with default config (orchestrator.toml)
agent-tree

# Run with a specific config
agent-tree -c my-config.toml

# Test with mock sessions (no Claude CLI needed)
agent-tree -c test.toml
```

## Key bindings

| Key | Action |
|-----|--------|
| `j` / `k` | Navigate up/down |
| `Enter` | Zoom into session's tmux window |
| `s` | Start selected session |
| `S` | Start all pending sessions |
| `n` | New session dialog |
| `D` | Delete selected session (kills tmux window) |
| `a` | Approve pending permission |
| `d` | Deny pending permission |
| `y` | Copy session output to clipboard |
| `q` | Quit |

## Architecture

```
src/
├── main.rs           # Entry point: outer tmux setup or inner TUI
├── app.rs            # App state, key handling, draw orchestration
├── config.rs         # TOML config parsing (clap CLI)
├── events.rs         # AppEvent enum (keys, ticks, permissions)
├── hook_server.rs    # Axum HTTP server for permission hooks
├── colors.rs         # Catppuccin Frappe color palette
├── session/
│   ├── manager.rs    # Session lifecycle, git info polling
│   ├── process.rs    # Tmux window creation, Claude CLI invocation
│   └── types.rs      # Session, SessionStatus, PendingPermission
├── tmux.rs           # TmuxOps trait + real/mock implementations
├── tree/
│   ├── render.rs     # Build flat list of RenderedLines from sessions
│   └── node.rs       # Tree node types
└── ui/
    ├── tree_panel.rs   # Left panel: session list with subtitles
    ├── detail_panel.rs # Right panel: captured pane content
    └── status_bar.rs   # Bottom bar: key hints
```

### Permission flow

1. Claude Code's pre-tool-use hook sends a POST to `http://127.0.0.1:{hook_port}/hooks/permission`
2. The axum server forwards it as an `AppEvent::PermissionRequest` via mpsc channel
3. The TUI shows the session as `! PERM` and waits for `a` (approve) or `d` (deny)
4. The HTTP response is sent back to the hook, which tells Claude to proceed or abort

### Session info

Each session row shows two lines:
- **Line 1:** Name + status icon + status label
- **Line 2:** Tilde-collapsed path + git branch + dirty markers (`?` untracked, `!` modified, `*` staged)

Git info refreshes every ~10 seconds (every 5th poll cycle).

## Testing

```sh
# Run all tests
cargo test

# Test with mock sessions (no Claude needed)
cargo run -- -c test.toml
```

The test suite covers NDJSON deserialization, config parsing, tmux operations (via `MockTmuxOps`), and tree rendering.

## License

MIT
