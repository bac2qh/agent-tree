mod dialogs;
mod docking;
mod events;
mod keys;
mod mouse;

use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::ListState,
    Frame,
};
use std::sync::Arc;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::config::Config;
use crate::events::{AppEvent, PermissionResponse};
use crate::session::manager::SessionManager;
use crate::tmux::TmuxOps;
use crate::tree::render;
use crate::ui::{detail_panel, status_bar, tree_panel};

#[derive(Debug, Clone, PartialEq)]
pub enum AppMode {
    Normal,
    NewSession,
    ConfirmQuit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Panel {
    Tree,
    Detail,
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
    pub split_percent: u16,
    pub dragging_split: bool,
    pub focused_panel: Panel,
    pub tui_active: bool,
    pub main_area_width: u16,
    pub(crate) tmux: Arc<dyn TmuxOps>,
    pub(crate) event_tx: mpsc::UnboundedSender<AppEvent>,
}

pub struct PendingPermissionEntry {
    pub session_id: Uuid,
    pub tool_name: String,
    pub response_tx: tokio::sync::oneshot::Sender<PermissionResponse>,
}

impl App {
    pub fn new(config: &Config, tx: mpsc::UnboundedSender<AppEvent>, tmux: Arc<dyn TmuxOps>) -> Self {
        let session_manager = SessionManager::new(config, tmux.clone());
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
            split_percent: 35,
            dragging_split: false,
            focused_panel: Panel::Tree,
            tui_active: true,
            main_area_width: 0,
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

        self.main_area_width = chunks[0].width;

        if self.docked_id.is_some() {
            tree_panel::render_tree_panel(
                f,
                chunks[0],
                &self.rendered_lines,
                &mut self.list_state,
                self.tui_active,
            );
        } else {
            let main_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(self.split_percent),
                    Constraint::Percentage(100 - self.split_percent),
                ])
                .split(chunks[0]);

            tree_panel::render_tree_panel(
                f,
                main_chunks[0],
                &self.rendered_lines,
                &mut self.list_state,
                self.focused_panel == Panel::Tree,
            );

            let selected_session = self
                .selected_session_id
                .and_then(|id| self.session_manager.get(id));
            detail_panel::render_detail_panel(
                f,
                main_chunks[1],
                selected_session,
                self.focused_panel == Panel::Detail,
            );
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
}
