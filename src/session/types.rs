use ratatui::style::Color;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Instant;
use uuid::Uuid;

use crate::colors::CatppuccinFrappe;
use crate::config::SessionConfig;

#[derive(Debug, Clone, PartialEq)]
pub enum SessionStatus {
    Pending,
    Starting,
    Running,
    ToolUse(String),
    Idle,
    PermissionNeeded,
    SubagentRunning(String),
    Completed,
    Error(String),
}

impl SessionStatus {
    pub fn icon(&self) -> &str {
        match self {
            SessionStatus::Pending => "o",
            SessionStatus::Starting => "~",
            SessionStatus::Running => "*",
            SessionStatus::ToolUse(_) => ">",
            SessionStatus::Idle => "-",
            SessionStatus::PermissionNeeded => "!",
            SessionStatus::SubagentRunning(_) => "+",
            SessionStatus::Completed => "v",
            SessionStatus::Error(_) => "x",
        }
    }

    pub fn color(&self) -> Color {
        match self {
            SessionStatus::Running => CatppuccinFrappe::GREEN,
            SessionStatus::ToolUse(_) => CatppuccinFrappe::SAPPHIRE,
            SessionStatus::Idle => CatppuccinFrappe::YELLOW,
            SessionStatus::PermissionNeeded => CatppuccinFrappe::RED,
            SessionStatus::SubagentRunning(_) => CatppuccinFrappe::MAUVE,
            SessionStatus::Completed => CatppuccinFrappe::TEAL,
            SessionStatus::Error(_) => CatppuccinFrappe::RED,
            SessionStatus::Pending => CatppuccinFrappe::SUBTEXT0,
            SessionStatus::Starting => CatppuccinFrappe::YELLOW,
        }
    }

    pub fn label(&self) -> String {
        match self {
            SessionStatus::Pending => "PEND".to_string(),
            SessionStatus::Starting => "START".to_string(),
            SessionStatus::Running => "RUN".to_string(),
            SessionStatus::ToolUse(name) => {
                let truncated: String = name.chars().take(12).collect();
                format!("RUN:{}", truncated)
            }
            SessionStatus::Idle => "IDLE".to_string(),
            SessionStatus::PermissionNeeded => "PERM".to_string(),
            SessionStatus::SubagentRunning(name) => {
                let truncated: String = name.chars().take(12).collect();
                format!("SUB:{}", truncated)
            }
            SessionStatus::Completed => "DONE".to_string(),
            SessionStatus::Error(_) => "ERR".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PendingPermission {
    pub tool_name: String,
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
    pub git_repo_name: Option<String>,
    pub git_worktree: Option<String>,
    pub auto_name: bool,
    pub current_tool: Option<String>,
    pub hook_driven: bool,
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
            git_repo_name: None,
            git_worktree: None,
            auto_name: false,
            current_tool: None,
            hook_driven: false,
        }
    }

    pub fn display_name(&self) -> String {
        if !self.auto_name {
            return self.config.name.clone();
        }
        let base = self.git_repo_name.as_deref().unwrap_or(&self.config.name);
        match &self.git_worktree {
            Some(wt) => format!("{} [wt:{}]", base, wt),
            None => base.to_string(),
        }
    }

    pub fn display_subtitle(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(ref b) = self.git_branch {
            parts.push(b.clone());
        }
        if let Some(ref d) = self.git_dirty {
            parts.push(d.clone());
        }
        if let Some(ref perm) = self.pending_permission {
            parts.push(format!("PERM:{}", perm.tool_name));
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" "))
        }
    }

    pub fn update_captured_content(&mut self, content: String) {
        let new_hash = hash_string(&content);
        let content_changed = self.content_hash != Some(new_hash);

        if content_changed {
            self.content_hash = Some(new_hash);
            self.content_hash_since = Some(Instant::now());
        }

        self.captured_content = content;

        // Hook-driven sessions get status from hooks, not content parsing
        if self.hook_driven {
            return;
        }

        // Detect activity from pane content
        if let Some(detected) = detect_activity_from_content(&self.captured_content) {
            self.status = detected;
        } else if content_changed {
            // Content changed but no recognizable pattern — assume running
            if matches!(self.status, SessionStatus::Idle) {
                self.status = SessionStatus::Running;
            }
        } else {
            // Content unchanged — check for idle timeout
            if let Some(since) = self.content_hash_since {
                if since.elapsed().as_secs() >= IDLE_THRESHOLD_SECS
                    && matches!(self.status, SessionStatus::Running | SessionStatus::ToolUse(_))
                {
                    self.status = SessionStatus::Idle;
                }
            }
        }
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

/// Strip ANSI escape sequences from a string.
fn strip_ansi(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Skip ESC [ ... <letter> sequences
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(&next) = chars.peek() {
                    chars.next();
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            result.push(c);
        }
    }
    result
}

/// Detect session activity from captured pane content.
fn detect_activity_from_content(content: &str) -> Option<SessionStatus> {
    let clean = strip_ansi(content);

    // Collect last non-empty lines (bottom of terminal = most recent)
    let lines: Vec<&str> = clean
        .lines()
        .rev()
        .filter(|l| !l.trim().is_empty())
        .take(20)
        .collect();

    if lines.is_empty() {
        return None;
    }

    // Scan from bottom (most recent) to top
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        // Claude Code shows "❯" prompt when waiting for user input
        if i < 3 && (trimmed.starts_with('❯') || trimmed == ">") {
            return Some(SessionStatus::Idle);
        }

        // "Do you want to proceed?" = permission needed
        if trimmed.contains("Do you want to proceed?") {
            return Some(SessionStatus::PermissionNeeded);
        }

        // "Running" indicator near a tool name = active tool execution
        if trimmed.contains("Running") {
            for prev in lines.iter().skip(i) {
                if let Some(tool) = extract_tool_name(prev) {
                    return Some(SessionStatus::ToolUse(tool));
                }
            }
        }

        // Tool name at the very bottom = just started a tool
        if i < 5 {
            if let Some(tool) = extract_tool_name(trimmed) {
                return Some(SessionStatus::ToolUse(tool));
            }
        }
    }

    None
}

/// Extract a tool name from a line like "● Bash(command)" or "● Read(file)".
fn extract_tool_name(line: &str) -> Option<String> {
    let trimmed = line.trim();
    // Claude Code uses ● (U+25CF) before tool names
    let rest = trimmed
        .strip_prefix('●')
        .or_else(|| trimmed.strip_prefix('◉'))
        .or_else(|| trimmed.strip_prefix('○'))?;
    let rest = rest.trim_start();
    let paren_idx = rest.find('(')?;
    let name = rest[..paren_idx].trim();
    if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
        Some(name.to_string())
    } else {
        None
    }
}
