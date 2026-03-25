use std::path::Path;

use crate::events::AppEvent;
use crate::session::types::{PendingPermission, SessionStatus};
use crate::tmux::TMUX_SERVER;

use super::{App, AppMode, NewSessionField, PendingPermissionEntry};
use super::keys::derive_session_name;

impl App {
    pub fn handle_app_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::PollTick => {
                self.session_manager.poll_sessions();
                self.rebuild_tree();
                if let Some(did) = self.docked_id {
                    let has_window = self
                        .session_manager
                        .get(did)
                        .and_then(|s| s.tmux_window_name.as_ref())
                        .is_some();
                    if !has_window {
                        self.docked_id = None;
                    }
                }
            }
            AppEvent::SessionStatusChanged { session_id, status } => {
                self.session_manager.set_status(session_id, status);
                self.rebuild_tree();
            }
            AppEvent::SessionExited {
                session_id,
                exit_code,
            } => {
                self.session_manager.handle_exit(session_id, exit_code);
                self.rebuild_tree();
            }
            AppEvent::PermissionRequest {
                session_id,
                tool_name,
                tool_input: _,
                response_tx,
            } => {
                if let Some(session) = self.session_manager.get_mut(session_id) {
                    session.status = SessionStatus::PermissionNeeded;
                    session.pending_permission = Some(PendingPermission {
                        tool_name: tool_name.clone(),
                    });
                }
                self.pending_permissions.push(PendingPermissionEntry {
                    session_id,
                    tool_name,
                    response_tx,
                });
                self.rebuild_tree();
            }
            AppEvent::HookEvent {
                session_id,
                hook_event,
                tool_name,
            } => {
                if let Some(session) = self.session_manager.get_mut(session_id) {
                    session.hook_driven = true;
                    match hook_event.as_str() {
                        "PreToolUse" => {
                            session.current_tool = Some(tool_name.clone());
                            session.status = SessionStatus::ToolUse(tool_name);
                        }
                        "PostToolUse" => {
                            session.current_tool = None;
                            session.status = SessionStatus::Running;
                        }
                        "Stop" => {
                            session.current_tool = None;
                            session.status = SessionStatus::Idle;
                        }
                        "SubagentStart" => {
                            session.status = SessionStatus::SubagentRunning(tool_name);
                        }
                        "SubagentStop" => {
                            session.status = SessionStatus::Running;
                        }
                        _ => {}
                    }
                }
                self.rebuild_tree();
            }
            AppEvent::FzfResult { selected_dir } => {
                self.fzf_open = false;
                if self.mode == AppMode::NewSession {
                    if let Some(dir) = selected_dir {
                        self.input_project_dir = dir.clone();
                        self.input_name = derive_session_name(&dir);
                        if self.input_group.is_empty() {
                            self.input_group = Path::new(&dir)
                                .file_name()
                                .map(|f| f.to_string_lossy().to_string())
                                .unwrap_or_default();
                        }
                        self.new_session_field = NewSessionField::Name;
                    }
                }
            }
        }
    }

    pub(super) fn launch_fzf_popup(&mut self) {
        if self.fzf_open {
            return;
        }
        self.fzf_open = true;

        let tmp_file = format!("/tmp/agent-tree-fzf-{}", std::process::id());
        let channel = format!("fzf-done-{}", std::process::id());
        let tmux = self.tmux.clone();
        let event_tx = self.event_tx.clone();
        let tmp_file_clone = tmp_file.clone();
        let channel_clone = channel.clone();

        let popup_cmd = format!(
            "find $HOME -maxdepth 5 -type d 2>/dev/null | fzf --prompt='Project Dir> ' > {} ; tmux -L {} wait-for -S {}",
            tmp_file, TMUX_SERVER, channel
        );

        let _ = tmux.display_popup(TMUX_SERVER, "80%", "60%", &popup_cmd);

        tokio::spawn(async move {
            let _ = tokio::task::spawn_blocking(move || {
                let _ = std::process::Command::new("tmux")
                    .args(["-L", TMUX_SERVER, "wait-for", &channel_clone])
                    .output();
            })
            .await;

            let selected = std::fs::read_to_string(&tmp_file_clone)
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

            let _ = std::fs::remove_file(&tmp_file_clone);

            let _ = event_tx.send(AppEvent::FzfResult {
                selected_dir: selected,
            });
        });
    }
}
