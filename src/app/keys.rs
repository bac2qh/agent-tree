use crossterm::event::KeyCode;
use std::path::Path;

use crate::config::SessionConfig;
use crate::events::PermissionResponse;
use crate::session::types::SessionStatus;
use crate::tmux::{self, TMUX_SERVER};

use super::{App, AppMode, NewSessionField, Panel};

impl App {
    pub fn handle_key(&mut self, key: KeyCode) -> anyhow::Result<()> {
        self.tui_active = true;
        match self.mode {
            AppMode::Normal => self.handle_normal_key(key),
            AppMode::NewSession => self.handle_new_session_key(key),
            AppMode::ConfirmQuit => self.handle_confirm_quit_key(key),
        }
    }

    fn handle_normal_key(&mut self, key: KeyCode) -> anyhow::Result<()> {
        match key {
            KeyCode::Up => {
                self.move_selection(-1);
                self.sync_docked_session()?;
            }
            KeyCode::Down => {
                self.move_selection(1);
                self.sync_docked_session()?;
            }
            KeyCode::Tab => {
                if self.docked_id.is_some() {
                    self.tui_active = false;
                    let _ = self.tmux.select_pane(TMUX_SERVER, &tmux::tui_pane(1));
                } else {
                    self.focused_panel = match self.focused_panel {
                        Panel::Tree => Panel::Detail,
                        Panel::Detail => Panel::Tree,
                    };
                }
            }
            KeyCode::Char('a') => {
                self.respond_permission(PermissionResponse::Allow);
            }
            KeyCode::Char('d') => {
                self.respond_permission(PermissionResponse::Deny);
            }
            KeyCode::Char('D') => {
                self.delete_selected()?;
            }
            KeyCode::Char('n') => {
                self.mode = AppMode::NewSession;
                self.new_session_field = NewSessionField::ProjectDir;
                self.input_name.clear();
                self.input_project_dir.clear();
                self.input_group.clear();
                self.launch_fzf_popup();
            }
            KeyCode::Char('q') => {
                self.mode = AppMode::ConfirmQuit;
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_new_session_key(&mut self, key: KeyCode) -> anyhow::Result<()> {
        match key {
            KeyCode::Esc => {
                self.fzf_open = false;
                self.mode = AppMode::Normal;
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.new_session_field = match (&self.new_session_field, key) {
                    (NewSessionField::ProjectDir, KeyCode::Tab) => NewSessionField::Name,
                    (NewSessionField::Name, KeyCode::Tab) => NewSessionField::Group,
                    (NewSessionField::Group, KeyCode::Tab) => NewSessionField::ProjectDir,
                    (NewSessionField::ProjectDir, KeyCode::BackTab) => NewSessionField::Group,
                    (NewSessionField::Name, KeyCode::BackTab) => NewSessionField::ProjectDir,
                    (NewSessionField::Group, KeyCode::BackTab) => NewSessionField::Name,
                    _ => self.new_session_field.clone(),
                };
            }
            KeyCode::Enter => {
                self.submit_new_session()?;
            }
            KeyCode::Backspace => {
                let field = self.active_input_mut();
                field.pop();
            }
            KeyCode::Char(c) => {
                let field = self.active_input_mut();
                field.push(c);
            }
            _ => {}
        }
        Ok(())
    }

    fn active_input_mut(&mut self) -> &mut String {
        match self.new_session_field {
            NewSessionField::Name => &mut self.input_name,
            NewSessionField::ProjectDir => &mut self.input_project_dir,
            NewSessionField::Group => &mut self.input_group,
        }
    }

    fn submit_new_session(&mut self) -> anyhow::Result<()> {
        let project_dir = self.input_project_dir.trim().to_string();
        if project_dir.is_empty() {
            return Ok(());
        }
        let name = self.input_name.trim().to_string();
        let group = self.input_group.trim().to_string();

        let project_dir = if project_dir.starts_with('~') {
            if let Ok(home) = std::env::var("HOME") {
                project_dir.replacen('~', &home, 1)
            } else {
                project_dir
            }
        } else {
            project_dir
        };

        let user_left_name_empty = name.is_empty();
        let name = if user_left_name_empty {
            derive_session_name(&project_dir)
        } else {
            name
        };

        let group = if group.is_empty() {
            Path::new(&project_dir)
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_else(|| "default".to_string())
        } else {
            group
        };

        let config = SessionConfig {
            name,
            project_dir,
            prompt: String::new(),
            allowed_tools: vec![],
            group,
            command: None,
        };

        let id = self.session_manager.add_session(config);
        if user_left_name_empty {
            if let Some(session) = self.session_manager.get_mut(id) {
                session.auto_name = true;
            }
        }
        self.rebuild_tree();
        self.session_manager.start_session(id)?;
        self.rebuild_tree();

        if let Some(line_idx) = self
            .rendered_lines
            .iter()
            .position(|l| l.session_id == Some(id))
        {
            self.list_state.select(Some(line_idx));
            self.selected_session_id = Some(id);
        }

        self.mode = AppMode::Normal;
        self.sync_docked_session()?;
        Ok(())
    }

    fn move_selection(&mut self, delta: i32) {
        let len = self.rendered_lines.len();
        if len == 0 {
            return;
        }
        let current = self.list_state.selected().unwrap_or(0) as i32;
        let next = (current + delta).clamp(0, len as i32 - 1) as usize;
        self.list_state.select(Some(next));
        self.update_selected_session();
    }

    fn handle_confirm_quit_key(&mut self, key: KeyCode) -> anyhow::Result<()> {
        match key {
            KeyCode::Char('y') | KeyCode::Enter => {
                let _ = self.tmux.kill_server(TMUX_SERVER);
                self.should_quit = true;
            }
            KeyCode::Char('n') | KeyCode::Esc => {
                self.mode = AppMode::Normal;
            }
            _ => {}
        }
        Ok(())
    }

    fn delete_selected(&mut self) -> anyhow::Result<()> {
        if let Some(id) = self.selected_session_id {
            if self.docked_id == Some(id) {
                if let Some(session) = self.session_manager.get(id) {
                    if let Some(ref win_name) = session.tmux_window_name {
                        let _ = self.tmux.break_pane(TMUX_SERVER, &tmux::tui_pane(1), win_name);
                    }
                }
                self.docked_id = None;
            }

            self.pending_permissions.retain(|p| p.session_id != id);

            self.session_manager.remove_session(id)?;
            self.selected_session_id = None;
            self.rebuild_tree();
        }
        Ok(())
    }

    pub(super) fn respond_permission(&mut self, response: PermissionResponse) {
        let idx = if let Some(sid) = self.selected_session_id {
            self.pending_permissions
                .iter()
                .position(|p| p.session_id == sid)
        } else if self.pending_permissions.is_empty() {
            None
        } else {
            Some(0)
        };

        if let Some(idx) = idx {
            let entry = self.pending_permissions.remove(idx);
            let _ = entry.response_tx.send(response);

            if let Some(session) = self.session_manager.get_mut(entry.session_id) {
                session.pending_permission = None;
                session.status = SessionStatus::Running;
            }
            self.rebuild_tree();
        }
    }
}

pub(super) fn derive_session_name(project_dir: &str) -> String {
    Path::new(project_dir)
        .file_name()
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_else(|| "unnamed".to_string())
}
