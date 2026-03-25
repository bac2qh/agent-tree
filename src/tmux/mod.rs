mod mock;
mod real;

#[allow(unused_imports)] // used by integration tests
pub use mock::MockTmuxOps;
pub use real::RealTmuxOps;

use anyhow::Result;

pub const TMUX_SERVER: &str = "agent-tree";
pub const TMUX_SESSION: &str = "main";
pub const TUI_WINDOW: &str = "tree";

/// Format a pane target within the TUI window, e.g. "main:tree.0"
pub fn tui_pane(idx: u8) -> String {
    format!("{}:{}.{}", TMUX_SESSION, TUI_WINDOW, idx)
}

/// Format a session window target, e.g. "main:win-name"
pub fn session_target(win: &str) -> String {
    format!("{}:{}", TMUX_SESSION, win)
}

pub trait TmuxOps: Send + Sync {
    fn has_session(&self, server: &str, session: &str) -> Result<bool>;
    fn create_session(
        &self,
        server: &str,
        session: &str,
        window_name: &str,
        working_dir: &str,
    ) -> Result<()>;
    fn create_window(
        &self,
        server: &str,
        session: &str,
        window_name: &str,
        working_dir: &str,
        command: Option<&str>,
    ) -> Result<()>;
    fn kill_window(&self, server: &str, target: &str) -> Result<()>;
    fn window_exists(&self, server: &str, target: &str) -> Result<bool>;
    fn capture_pane(&self, server: &str, target: &str, lines: u16) -> Result<String>;
    fn send_keys(&self, server: &str, target: &str, keys: &str) -> Result<()>;
    fn attach(&self, server: &str, session: &str) -> Result<()>;
    fn join_pane(&self, server: &str, src: &str, dst: &str, size_percent: u16) -> Result<()>;
    fn break_pane(&self, server: &str, src: &str, new_window_name: &str) -> Result<()>;
    fn select_pane(&self, server: &str, target: &str) -> Result<()>;
    fn bind_key_root(&self, server: &str, key: &str, args: &[&str]) -> Result<()>;
    fn kill_server(&self, server: &str) -> Result<()>;
    fn swap_pane(&self, server: &str, src: &str, dst: &str) -> Result<()>;
    fn display_popup(&self, server: &str, width: &str, height: &str, command: &str) -> Result<()>;
}
