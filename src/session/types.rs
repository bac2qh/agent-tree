use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Instant;
use uuid::Uuid;

use crate::config::SessionConfig;

#[derive(Debug, Clone, PartialEq)]
pub enum SessionStatus {
    Pending,
    Starting,
    Running,
    Idle,
    PermissionNeeded,
    Completed,
    Error(String),
}

impl SessionStatus {
    pub fn icon(&self) -> &str {
        match self {
            SessionStatus::Pending => "o",
            SessionStatus::Starting => "~",
            SessionStatus::Running => "*",
            SessionStatus::Idle => "-",
            SessionStatus::PermissionNeeded => "!",
            SessionStatus::Completed => "v",
            SessionStatus::Error(_) => "x",
        }
    }

    pub fn label(&self) -> &str {
        match self {
            SessionStatus::Pending => "PEND",
            SessionStatus::Starting => "START",
            SessionStatus::Running => "RUN",
            SessionStatus::Idle => "IDLE",
            SessionStatus::PermissionNeeded => "PERM",
            SessionStatus::Completed => "DONE",
            SessionStatus::Error(_) => "ERR",
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct PendingPermission {
    pub tool_name: String,
    pub tool_input: String,
}

const IDLE_THRESHOLD_SECS: u64 = 15;

#[derive(Debug, Clone)]
pub struct Session {
    pub id: Uuid,
    pub config: SessionConfig,
    pub status: SessionStatus,
    pub start_time: Option<Instant>,
    pub pending_permission: Option<PendingPermission>,
    pub tmux_window_name: Option<String>,
    pub captured_content: String,
    pub docked: bool,
    content_hash: Option<u64>,
    content_hash_since: Option<Instant>,
    pub git_branch: Option<String>,
    pub git_dirty: Option<String>,
}

impl Session {
    pub fn new(config: SessionConfig) -> Self {
        Self {
            id: Uuid::new_v4(),
            config,
            status: SessionStatus::Pending,
            start_time: None,
            pending_permission: None,
            tmux_window_name: None,
            captured_content: String::new(),
            docked: false,
            content_hash: None,
            content_hash_since: None,
            git_branch: None,
            git_dirty: None,
        }
    }

    pub fn update_captured_content(&mut self, content: String) {
        let new_hash = hash_string(&content);

        if self.content_hash == Some(new_hash) {
            // Content unchanged — check for idle
            if let Some(since) = self.content_hash_since {
                if since.elapsed().as_secs() >= IDLE_THRESHOLD_SECS
                    && self.status == SessionStatus::Running
                {
                    self.status = SessionStatus::Idle;
                }
            }
        } else {
            // Content changed
            self.content_hash = Some(new_hash);
            self.content_hash_since = Some(Instant::now());
            if self.status == SessionStatus::Idle {
                self.status = SessionStatus::Running;
            }
        }

        self.captured_content = content;
    }

    pub fn elapsed(&self) -> Option<std::time::Duration> {
        self.start_time.map(|t| t.elapsed())
    }

    pub fn elapsed_display(&self) -> String {
        match self.elapsed() {
            Some(d) => {
                let secs = d.as_secs();
                let mins = secs / 60;
                let secs = secs % 60;
                if mins > 0 {
                    format!("{}m {:02}s", mins, secs)
                } else {
                    format!("{}s", secs)
                }
            }
            None => "-".to_string(),
        }
    }
}

fn hash_string(s: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}
