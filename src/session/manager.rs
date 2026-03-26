use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

use crate::config::{Config, SessionConfig};
use crate::session::process;
use crate::session::types::{Session, SessionStatus};
use crate::tmux::{self, TmuxOps, TMUX_SERVER};

pub struct SessionManager {
    pub sessions: Vec<Session>,
    id_index: HashMap<Uuid, usize>,
    hook_port: u16,
    pub tmux: Arc<dyn TmuxOps>,
    poll_count: u32,
}

impl SessionManager {
    pub fn new(config: &Config, tmux: Arc<dyn TmuxOps>) -> Self {
        let sessions: Vec<Session> = config
            .sessions
            .iter()
            .map(|sc| Session::new(sc.clone()))
            .collect();
        let id_index = sessions
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id, i))
            .collect();
        Self {
            sessions,
            id_index,
            hook_port: config.hook_port,
            tmux,
            poll_count: 0,
        }
    }

    pub fn get(&self, id: Uuid) -> Option<&Session> {
        self.id_index.get(&id).map(|&i| &self.sessions[i])
    }

    pub fn get_mut(&mut self, id: Uuid) -> Option<&mut Session> {
        self.id_index.get(&id).copied().map(|i| &mut self.sessions[i])
    }

    /// Start a session by UUID. Creates a tmux window.
    pub fn start_session(&mut self, id: Uuid) -> Result<()> {
        let session = self
            .get_mut(id)
            .ok_or_else(|| anyhow::anyhow!("Session not found"))?;

        if session.status != SessionStatus::Pending {
            return Ok(());
        }

        session.status = SessionStatus::Starting;
        session.start_time = Some(std::time::Instant::now());

        let config = session.config.clone();
        let hook_port = self.hook_port;

        match process::start_session_in_tmux(id, &config, hook_port, self.tmux.as_ref()) {
            Ok(win_name) => {
                let session = self.get_mut(id).unwrap();
                session.tmux_window_name = Some(win_name);
                session.status = SessionStatus::Running;
            }
            Err(e) => {
                let session = self.get_mut(id).unwrap();
                session.status = SessionStatus::Error(e.to_string());
            }
        }

        Ok(())
    }

    /// Start all sessions.
    pub fn start_all_sessions(&mut self) -> Result<()> {
        let ids: Vec<Uuid> = self.sessions.iter().map(|s| s.id).collect();
        for id in ids {
            self.start_session(id)?;
        }
        Ok(())
    }

    /// Add a new session at runtime.
    pub fn add_session(&mut self, config: SessionConfig) -> Uuid {
        let session = Session::new(config);
        let id = session.id;
        let idx = self.sessions.len();
        self.sessions.push(session);
        self.id_index.insert(id, idx);
        id
    }

    /// Poll all running sessions by capturing their tmux pane content.
    pub fn poll_sessions(&mut self) {
        self.poll_count += 1;

        // Refresh git info every 5th poll (~10s)
        if self.poll_count % 5 == 0 {
            self.refresh_git_info();
        }

        let running_ids: Vec<(Uuid, String, bool)> = self
            .sessions
            .iter()
            .filter(|s| {
                matches!(
                    s.status,
                    SessionStatus::Running
                        | SessionStatus::Idle
                        | SessionStatus::Starting
                        | SessionStatus::ToolUse(_)
                        | SessionStatus::SubagentRunning(_)
                        | SessionStatus::PermissionNeeded
                )
            })
            .filter_map(|s| {
                s.tmux_window_name
                    .as_ref()
                    .map(|w| (s.id, w.clone(), s.docked))
            })
            .collect();

        for (id, win_name, docked) in running_ids {
            if docked {
                // Docked session: its pane lives inside the TUI window as pane 1
                let target = tmux::tui_pane(1);
                if let Ok(content) = self.tmux.capture_pane(TMUX_SERVER, &target, 200) {
                    if let Some(session) = self.get_mut(id) {
                        session.update_captured_content(content);
                    }
                }
                continue;
            }

            let target = tmux::session_target(&win_name);

            // Check if window still exists
            match self.tmux.window_exists(TMUX_SERVER, &target) {
                Ok(true) => {
                    // Capture pane content
                    if let Ok(content) = self.tmux.capture_pane(TMUX_SERVER, &target, 200) {
                        if let Some(session) = self.get_mut(id) {
                            session.update_captured_content(content);
                        }
                    }
                }
                _ => {
                    // Window gone — mark completed
                    if let Some(session) = self.get_mut(id) {
                        session.status = SessionStatus::Completed;
                        session.tmux_window_name = None;
                    }
                }
            }
        }
    }

    /// Handle status change.
    pub fn set_status(&mut self, session_id: Uuid, status: SessionStatus) {
        if let Some(session) = self.get_mut(session_id) {
            session.status = status;
        }
    }

    /// Handle session exit.
    pub fn handle_exit(&mut self, session_id: Uuid, exit_code: Option<i32>) {
        if let Some(session) = self.get_mut(session_id) {
            match exit_code {
                Some(0) | None => {
                    if session.status != SessionStatus::Completed {
                        session.status = SessionStatus::Completed;
                    }
                }
                Some(code) => {
                    session.status =
                        SessionStatus::Error(format!("Exited with code {}", code));
                }
            }
        }
    }

    /// Refresh git branch and dirty status for all sessions.
    fn refresh_git_info(&mut self) {
        for session in &mut self.sessions {
            let dir = &session.config.project_dir;

            session.git_branch = crate::git::git_branch(dir);
            session.git_repo_name = crate::git::git_repo_name(dir);
            session.git_worktree = crate::git::git_worktree_name(dir);

            // Get dirty status from porcelain output
            session.git_dirty = std::process::Command::new("git")
                .args(["-C", dir, "status", "--porcelain"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| {
                    let text = String::from_utf8_lossy(&o.stdout).to_string();
                    if text.trim().is_empty() {
                        return None;
                    }
                    let mut untracked = 0u32;
                    let mut modified = 0u32;
                    let mut staged = 0u32;
                    for line in text.lines() {
                        if line.starts_with("??") {
                            untracked += 1;
                        } else if line.starts_with(' ') {
                            modified += 1;
                        } else {
                            staged += 1;
                        }
                    }
                    let mut parts = Vec::new();
                    if untracked > 0 {
                        parts.push(format!("?{}", untracked));
                    }
                    if modified > 0 {
                        parts.push(format!("!{}", modified));
                    }
                    if staged > 0 {
                        parts.push(format!("*{}", staged));
                    }
                    if parts.is_empty() { None } else { Some(parts.join(" ")) }
                });
        }
    }

    /// Remove a session by UUID. Kills the tmux window if it exists.
    pub fn remove_session(&mut self, id: Uuid) -> Result<()> {
        let idx = self
            .id_index
            .get(&id)
            .copied()
            .ok_or_else(|| anyhow::anyhow!("Session not found"))?;

        // Kill tmux window if it exists
        if let Some(ref win_name) = self.sessions[idx].tmux_window_name {
            let target = tmux::session_target(win_name);
            let _ = self.tmux.kill_window(TMUX_SERVER, &target);
        }

        self.sessions.remove(idx);

        // Rebuild index since indices shifted
        self.id_index.clear();
        for (i, s) in self.sessions.iter().enumerate() {
            self.id_index.insert(s.id, i);
        }

        Ok(())
    }

}
