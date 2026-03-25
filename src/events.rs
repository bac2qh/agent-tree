use crossterm::event::KeyEvent;
use uuid::Uuid;

use crate::session::types::SessionStatus;

#[allow(dead_code)]
pub enum AppEvent {
    Key(KeyEvent),
    Tick,
    PollTick,
    SessionStatusChanged {
        session_id: Uuid,
        status: SessionStatus,
    },
    SessionExited {
        session_id: Uuid,
        exit_code: Option<i32>,
    },
    PermissionRequest {
        session_id: Uuid,
        tool_name: String,
        tool_input: String,
        response_tx: tokio::sync::oneshot::Sender<PermissionResponse>,
    },
    HookEvent {
        session_id: Uuid,
        hook_event: String,
        tool_name: String,
    },
    FzfResult {
        selected_dir: Option<String>,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum PermissionResponse {
    Allow,
    Deny,
}
