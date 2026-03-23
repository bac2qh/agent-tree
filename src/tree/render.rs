use uuid::Uuid;

use crate::session::manager::SessionManager;
use crate::session::types::SessionStatus;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct RenderedLine {
    pub prefix: String,
    pub label: String,
    pub status_icon: Option<String>,
    pub status_label: Option<String>,
    pub session_id: Option<Uuid>,
    pub group_name: Option<String>,
    pub has_children: bool,
    pub is_expanded: bool,
    pub is_permission: bool,
    pub subtitle: Option<String>,
}

pub fn build_flat_lines(manager: &SessionManager) -> Vec<RenderedLine> {
    let home = std::env::var("HOME").unwrap_or_default();

    manager
        .sessions
        .iter()
        .map(|session| {
            let is_perm = session.status == SessionStatus::PermissionNeeded;

            // Build subtitle: tilde-collapsed path + git branch + dirty
            let mut subtitle_parts = Vec::new();
            let path = if !home.is_empty() && session.config.project_dir.starts_with(&home) {
                format!("~{}", &session.config.project_dir[home.len()..])
            } else {
                session.config.project_dir.clone()
            };
            subtitle_parts.push(path);

            if let Some(ref branch) = session.git_branch {
                subtitle_parts.push(format!(" {}", branch));
            }
            if let Some(ref dirty) = session.git_dirty {
                subtitle_parts.push(format!(" {}", dirty));
            }

            let subtitle = Some(subtitle_parts.concat());

            RenderedLine {
                prefix: String::new(),
                label: session.config.name.clone(),
                status_icon: Some(session.status.icon().to_string()),
                status_label: Some(session.status.label().to_string()),
                session_id: Some(session.id),
                group_name: None,
                has_children: false,
                is_expanded: false,
                is_permission: is_perm,
                subtitle,
            }
        })
        .collect()
}
