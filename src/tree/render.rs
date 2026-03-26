use ratatui::style::Color;
use uuid::Uuid;

use crate::session::manager::SessionManager;
use crate::session::types::SessionStatus;

#[derive(Debug, Clone)]
pub struct RenderedLine {
    pub prefix: String,
    pub label: String,
    pub status_icon: Option<String>,
    pub status_color: Option<Color>,
    pub status_label: Option<String>,
    pub session_id: Option<Uuid>,
    pub group_name: Option<String>,
    pub is_permission: bool,
    pub subtitle: Option<String>,
}

pub fn build_flat_lines(manager: &SessionManager) -> Vec<RenderedLine> {
    manager
        .sessions
        .iter()
        .map(|session| {
            let is_perm = session.status == SessionStatus::PermissionNeeded;

            let subtitle = session.display_subtitle();

            RenderedLine {
                prefix: String::new(),
                label: session.display_name(),
                status_icon: Some(session.status.icon().to_string()),
                status_color: Some(session.status.color()),
                status_label: Some(session.status.label().to_string()),
                session_id: Some(session.id),
                group_name: None,
                is_permission: is_perm,
                subtitle,
            }
        })
        .collect()
}
