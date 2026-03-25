use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, ListState, Paragraph},
    Frame,
};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::colors::CatppuccinFrappe;
use crate::config::{Config, SessionConfig};
use crate::events::{AppEvent, PermissionResponse};
use crate::session::manager::SessionManager;
use crate::session::types::{PendingPermission, SessionStatus};
use crate::tmux::{TmuxOps, TMUX_SERVER, TMUX_SESSION};
use crate::tree::render;
use crate::ui::{detail_panel, status_bar, tree_panel};

#[derive(Debug, Clone, PartialEq)]
pub enum AppMode {
    Normal,
    NewSession,
    ConfirmQuit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NewSessionField {
    Name,
    ProjectDir,
    Group,
}

pub struct App {
    pub session_manager: SessionManager,
    pub rendered_lines: Vec<render::RenderedLine>,
    pub list_state: ListState,
    pub should_quit: bool,
    pub selected_session_id: Option<Uuid>,
    pub pending_permissions: Vec<PendingPermissionEntry>,
    pub mode: AppMode,
    pub docked_id: Option<Uuid>,
    pub new_session_field: NewSessionField,
    pub input_name: String,
    pub input_project_dir: String,
    pub input_group: String,
    pub fzf_open: bool,
    tmux: Arc<dyn TmuxOps>,
    event_tx: mpsc::UnboundedSender<AppEvent>,
}

#[allow(dead_code)]
pub struct PendingPermissionEntry {
    pub session_id: Uuid,
    pub tool_name: String,
    pub tool_input: String,
    pub response_tx: tokio::sync::oneshot::Sender<PermissionResponse>,
}

impl App {
    pub fn new(config: &Config, tx: mpsc::UnboundedSender<AppEvent>, tmux: Arc<dyn TmuxOps>) -> Self {
        let session_manager = SessionManager::new(config, tx.clone(), tmux.clone());
        let rendered_lines = render::build_flat_lines(&session_manager);
        let mut list_state = ListState::default();
        if !rendered_lines.is_empty() {
            list_state.select(Some(0));
        }
        Self {
            session_manager,
            rendered_lines,
            list_state,
            should_quit: false,
            selected_session_id: None,
            pending_permissions: Vec::new(),
            mode: AppMode::Normal,
            docked_id: None,
            new_session_field: NewSessionField::ProjectDir,
            input_name: String::new(),
            input_project_dir: String::new(),
            input_group: String::new(),
            fzf_open: false,
            tmux,
            event_tx: tx,
        }
    }

    pub fn rebuild_tree(&mut self) {
        self.rendered_lines = render::build_flat_lines(&self.session_manager);
        if let Some(sel) = self.list_state.selected() {
            if sel >= self.rendered_lines.len() && !self.rendered_lines.is_empty() {
                self.list_state.select(Some(self.rendered_lines.len() - 1));
            }
        }
        self.update_selected_session();
    }

    fn update_selected_session(&mut self) {
        if let Some(sel) = self.list_state.selected() {
            if let Some(line) = self.rendered_lines.get(sel) {
                self.selected_session_id = line.session_id;
            }
        }
    }

    pub fn draw(&mut self, f: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(3), Constraint::Length(1)])
            .split(f.area());

        if self.docked_id.is_some() {
            // Session is docked as tmux pane 1 — tree only
            tree_panel::render_tree_panel(
                f,
                chunks[0],
                &self.rendered_lines,
                &mut self.list_state,
            );
        } else {
            let main_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
                .split(chunks[0]);

            tree_panel::render_tree_panel(
                f,
                main_chunks[0],
                &self.rendered_lines,
                &mut self.list_state,
            );

            let selected_session = self
                .selected_session_id
                .and_then(|id| self.session_manager.get(id));
            detail_panel::render_detail_panel(f, main_chunks[1], selected_session);
        }

        let has_permission = !self.pending_permissions.is_empty();
        status_bar::render_status_bar(f, chunks[1], has_permission, &self.mode);

        if self.mode == AppMode::NewSession {
            self.draw_new_session_dialog(f, f.area());
        }

        if self.mode == AppMode::ConfirmQuit {
            self.draw_confirm_quit_dialog(f, f.area());
        }
    }

    fn draw_new_session_dialog(&self, f: &mut Frame, area: Rect) {
        let dialog_width = 70u16.min(area.width.saturating_sub(4));
        let dialog_height = 11u16;
        let x = (area.width.saturating_sub(dialog_width)) / 2;
        let y = (area.height.saturating_sub(dialog_height)) / 2;
        let dialog_area = Rect::new(x, y, dialog_width, dialog_height);

        f.render_widget(Clear, dialog_area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(CatppuccinFrappe::BLUE))
            .title(Span::styled(
                " New Session ",
                Style::default()
                    .fg(CatppuccinFrappe::BLUE)
                    .add_modifier(Modifier::BOLD),
            ));

        let inner = block.inner(dialog_area);
        f.render_widget(block, dialog_area);

        let field_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(1),
            ])
            .split(inner);

        // Field 1: Project Dir (with fzf indicator)
        let dir_style = if self.new_session_field == NewSessionField::ProjectDir {
            Style::default().fg(CatppuccinFrappe::YELLOW)
        } else {
            Style::default().fg(CatppuccinFrappe::SUBTEXT0)
        };
        let dir_label = if self.fzf_open {
            "Project Dir: [fzf picking...]"
        } else {
            "Project Dir:"
        };
        let dir_lines = vec![
            Line::from(Span::styled(dir_label, dir_style)),
            Line::from(Span::styled(
                format!("{}_", &self.input_project_dir),
                Style::default().fg(CatppuccinFrappe::TEXT),
            )),
        ];
        f.render_widget(Paragraph::new(dir_lines), field_chunks[0]);

        // Field 2: Name (optional, auto-derived)
        let name_style = if self.new_session_field == NewSessionField::Name {
            Style::default().fg(CatppuccinFrappe::YELLOW)
        } else {
            Style::default().fg(CatppuccinFrappe::SUBTEXT0)
        };
        let name_lines = vec![
            Line::from(Span::styled("Name (auto):", name_style)),
            Line::from(Span::styled(
                format!("{}_", &self.input_name),
                Style::default().fg(CatppuccinFrappe::TEXT),
            )),
        ];
        f.render_widget(Paragraph::new(name_lines), field_chunks[1]);

        // Field 3: Group (optional)
        let group_style = if self.new_session_field == NewSessionField::Group {
            Style::default().fg(CatppuccinFrappe::YELLOW)
        } else {
            Style::default().fg(CatppuccinFrappe::SUBTEXT0)
        };
        let group_lines = vec![
            Line::from(Span::styled("Group (optional):", group_style)),
            Line::from(Span::styled(
                format!("{}_", &self.input_group),
                Style::default().fg(CatppuccinFrappe::TEXT),
            )),
        ];
        f.render_widget(Paragraph::new(group_lines), field_chunks[2]);

        let help = Line::from(vec![
            Span::styled("Tab", Style::default().fg(CatppuccinFrappe::YELLOW)),
            Span::styled(" next  ", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
            Span::styled("Enter", Style::default().fg(CatppuccinFrappe::GREEN)),
            Span::styled(" create  ", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
            Span::styled("Esc", Style::default().fg(CatppuccinFrappe::RED)),
            Span::styled(" cancel", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
        ]);
        f.render_widget(Paragraph::new(help), field_chunks[3]);
    }

    fn draw_confirm_quit_dialog(&self, f: &mut Frame, area: Rect) {
        let dialog_width = 34u16.min(area.width.saturating_sub(4));
        let dialog_height = 5u16;
        let x = (area.width.saturating_sub(dialog_width)) / 2;
        let y = (area.height.saturating_sub(dialog_height)) / 2;
        let dialog_area = Rect::new(x, y, dialog_width, dialog_height);

        f.render_widget(Clear, dialog_area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(CatppuccinFrappe::RED))
            .title(Span::styled(
                " Quit ",
                Style::default()
                    .fg(CatppuccinFrappe::RED)
                    .add_modifier(Modifier::BOLD),
            ));

        let inner = block.inner(dialog_area);
        f.render_widget(block, dialog_area);

        let lines = vec![
            Line::from(Span::styled(
                "Kill tmux server & quit?",
                Style::default().fg(CatppuccinFrappe::TEXT),
            )),
            Line::from(vec![
                Span::styled("[y]", Style::default().fg(CatppuccinFrappe::GREEN)),
                Span::styled("es  ", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
                Span::styled("[n]", Style::default().fg(CatppuccinFrappe::RED)),
                Span::styled("o", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
            ]),
        ];

        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Length(1)])
            .split(inner);

        f.render_widget(Paragraph::new(vec![lines[0].clone()]), layout[0]);
        f.render_widget(Paragraph::new(vec![lines[1].clone()]), layout[1]);
    }

    pub fn handle_key(&mut self, key: KeyCode) -> anyhow::Result<()> {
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
                // Focus session pane (Tab passed through by tmux when TUI is focused)
                if self.docked_id.is_some() {
                    let pane = format!("{}:{}.1", TMUX_SESSION, crate::tmux::TUI_WINDOW);
                    let _ = self.tmux.select_pane(TMUX_SERVER, &pane);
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

        let name = if name.is_empty() {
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

    pub fn setup_tab_binding(&self) -> anyhow::Result<()> {
        let tui_pane = format!("{}:{}.0", TMUX_SESSION, crate::tmux::TUI_WINDOW);
        self.tmux.bind_key_root(
            TMUX_SERVER,
            "Tab",
            &[
                "if-shell",
                "-F",
                "#{==:#{pane_index},1}",
                &format!("select-pane -t {}", tui_pane),
                "send-keys Tab",
            ],
        )?;
        Ok(())
    }

    pub fn sync_docked_session(&mut self) -> anyhow::Result<()> {
        let new_id = self.selected_session_id;
        if new_id == self.docked_id {
            return Ok(());
        }

        let old_docked = self.docked_id;
        let new_win = new_id.and_then(|id| {
            self.session_manager
                .get(id)
                .and_then(|s| s.tmux_window_name.clone())
        });

        match (old_docked, new_win.as_deref()) {
            // Swap: already docked, navigating to a different session
            (Some(old_id), Some(new_win_name)) => {
                let docked_pane = format!("{}:{}.1", TMUX_SESSION, crate::tmux::TUI_WINDOW);
                let new_pane = format!("{}:{}.0", TMUX_SESSION, new_win_name);
                if self
                    .tmux
                    .swap_pane(TMUX_SERVER, &new_pane, &docked_pane)
                    .is_ok()
                {
                    // After swap-pane, old session's pane now lives in new session's
                    // former window. Swap tmux_window_name so future swaps target the
                    // correct window.
                    let old_win = self
                        .session_manager
                        .get(old_id)
                        .and_then(|s| s.tmux_window_name.clone());
                    if let Some(s) = self.session_manager.get_mut(old_id) {
                        s.tmux_window_name = Some(new_win_name.to_string());
                        s.docked = false;
                    }
                    self.docked_id = new_id;
                    if let Some(id) = new_id {
                        if let Some(s) = self.session_manager.get_mut(id) {
                            s.tmux_window_name = old_win;
                            s.docked = true;
                        }
                    }
                    // Keep focus on TUI pane after swap
                    let tui_pane = format!("{}:{}.0", TMUX_SESSION, crate::tmux::TUI_WINDOW);
                    let _ = self.tmux.select_pane(TMUX_SERVER, &tui_pane);
                }
            }
            // Undock: was docked, navigated to group header (no session)
            (Some(old_id), None) => {
                if let Some(session) = self.session_manager.get_mut(old_id) {
                    if let Some(ref win_name) = session.tmux_window_name {
                        let src = format!("{}:{}.1", TMUX_SESSION, crate::tmux::TUI_WINDOW);
                        let _ = self.tmux.break_pane(TMUX_SERVER, &src, win_name);
                    }
                    session.docked = false;
                }
                self.docked_id = None;
            }
            // Initial dock: nothing docked yet
            (None, Some(new_win_name)) => {
                let src = format!("{}:{}", TMUX_SESSION, new_win_name);
                let dst = format!("{}:{}", TMUX_SESSION, crate::tmux::TUI_WINDOW);
                if self.tmux.join_pane(TMUX_SERVER, &src, &dst, 65).is_ok() {
                    let tui_pane = format!("{}:{}.0", TMUX_SESSION, crate::tmux::TUI_WINDOW);
                    let _ = self.tmux.select_pane(TMUX_SERVER, &tui_pane);
                    self.docked_id = new_id;
                    if let Some(id) = new_id {
                        if let Some(s) = self.session_manager.get_mut(id) {
                            s.docked = true;
                        }
                    }
                }
            }
            // Nothing docked, nothing to dock
            (None, None) => {}
        }
        Ok(())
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
            // Break docked pane if deleting the docked session
            if self.docked_id == Some(id) {
                if let Some(session) = self.session_manager.get(id) {
                    if let Some(ref win_name) = session.tmux_window_name {
                        let src = format!("{}:{}.1", TMUX_SESSION, crate::tmux::TUI_WINDOW);
                        let _ = self.tmux.break_pane(TMUX_SERVER, &src, win_name);
                    }
                }
                self.docked_id = None;
            }

            // Remove any pending permissions for this session
            self.pending_permissions.retain(|p| p.session_id != id);

            self.session_manager.remove_session(id)?;
            self.selected_session_id = None;
            self.rebuild_tree();
        }
        Ok(())
    }

    fn respond_permission(&mut self, response: PermissionResponse) {
        let idx = if let Some(sid) = self.selected_session_id {
            self.pending_permissions
                .iter()
                .position(|p| p.session_id == sid)
        } else {
            if self.pending_permissions.is_empty() {
                None
            } else {
                Some(0)
            }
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

    pub fn handle_app_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::PollTick => {
                self.session_manager.poll_sessions();
                self.rebuild_tree();
                // Check if docked session's window disappeared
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
                tool_input,
                response_tx,
            } => {
                if let Some(session) = self.session_manager.get_mut(session_id) {
                    session.status = SessionStatus::PermissionNeeded;
                    session.pending_permission = Some(PendingPermission {
                        tool_name: tool_name.clone(),
                        tool_input: tool_input.clone(),
                    });
                }
                self.pending_permissions.push(PendingPermissionEntry {
                    session_id,
                    tool_name,
                    tool_input,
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
            AppEvent::Key(_) | AppEvent::Tick => {}
        }
    }

    fn launch_fzf_popup(&mut self) {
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

        // Build the popup command: fd or find piped to fzf, result written to tmp file
        let popup_cmd = format!(
            "find $HOME -maxdepth 5 -type d 2>/dev/null | fzf --prompt='Project Dir> ' > {} ; tmux -L {} wait-for -S {}",
            tmp_file, TMUX_SERVER, channel
        );

        // display_popup returns immediately (popup runs inside tmux)
        let _ = tmux.display_popup(TMUX_SERVER, "80%", "60%", &popup_cmd);

        // Spawn a task that waits for fzf to finish
        tokio::spawn(async move {
            // Block until the tmux wait-for signal fires
            let _ = tokio::task::spawn_blocking(move || {
                let _ = std::process::Command::new("tmux")
                    .args(["-L", TMUX_SERVER, "wait-for", &channel_clone])
                    .output();
            })
            .await;

            // Read the selected directory
            let selected = std::fs::read_to_string(&tmp_file_clone)
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

            // Clean up
            let _ = std::fs::remove_file(&tmp_file_clone);

            let _ = event_tx.send(AppEvent::FzfResult {
                selected_dir: selected,
            });
        });
    }
}

fn derive_session_name(project_dir: &str) -> String {
    let folder = Path::new(project_dir)
        .file_name()
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_else(|| "unnamed".to_string());

    let branch = std::process::Command::new("git")
        .args(["-C", project_dir, "rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());

    match branch {
        Some(b) if !b.is_empty() => format!("{}/{}", folder, b),
        _ => folder,
    }
}
