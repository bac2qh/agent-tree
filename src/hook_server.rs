use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::mpsc;

use crate::events::{AppEvent, PermissionResponse};

#[derive(Debug, Deserialize)]
struct HookRequest {
    session_id: String,
    tool_name: String,
    #[serde(default)]
    tool_input: String,
}

#[derive(Debug, Deserialize)]
struct EventRequest {
    session_id: String,
    hook_event: String,
    #[serde(default)]
    tool_name: String,
}

struct HookState {
    tx: mpsc::UnboundedSender<AppEvent>,
}

pub async fn run_hook_server(port: u16, tx: mpsc::UnboundedSender<AppEvent>) -> anyhow::Result<()> {
    let state = Arc::new(HookState { tx });

    let app = Router::new()
        .route("/hooks/permission", post(handle_permission))
        .route("/hooks/event", post(handle_event))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn handle_permission(
    State(state): State<Arc<HookState>>,
    Json(req): Json<HookRequest>,
) -> (StatusCode, String) {
    let (response_tx, response_rx) = tokio::sync::oneshot::channel();

    // Parse the session UUID from the hook request
    let session_id = match uuid::Uuid::parse_str(&req.session_id) {
        Ok(id) => id,
        Err(_) => return (StatusCode::BAD_REQUEST, "Invalid session_id".to_string()),
    };

    // Send a HookEvent first to update status to ToolUse immediately
    let _ = state.tx.send(AppEvent::HookEvent {
        session_id,
        hook_event: "PreToolUse".to_string(),
        tool_name: req.tool_name.clone(),
    });

    // Send permission request to the TUI
    let send_result = state.tx.send(AppEvent::PermissionRequest {
        session_id,
        tool_name: req.tool_name,
        tool_input: req.tool_input,
        response_tx,
    });

    if send_result.is_err() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "TUI channel closed".to_string(),
        );
    }

    // Block until user responds in the TUI
    match response_rx.await {
        Ok(PermissionResponse::Allow) => (StatusCode::OK, "allow".to_string()),
        Ok(PermissionResponse::Deny) => {
            (StatusCode::FORBIDDEN, "deny".to_string())
        }
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Response channel dropped".to_string(),
        ),
    }
}

async fn handle_event(
    State(state): State<Arc<HookState>>,
    Json(req): Json<EventRequest>,
) -> StatusCode {
    let session_id = match uuid::Uuid::parse_str(&req.session_id) {
        Ok(id) => id,
        Err(_) => return StatusCode::BAD_REQUEST,
    };

    let _ = state.tx.send(AppEvent::HookEvent {
        session_id,
        hook_event: req.hook_event,
        tool_name: req.tool_name,
    });

    StatusCode::OK
}
