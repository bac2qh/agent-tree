use std::sync::Arc;
use agent_tree::config::{Config, SessionConfig};
use agent_tree::events::AppEvent;
use agent_tree::session::manager::SessionManager;
use agent_tree::tmux::MockTmuxOps;
use agent_tree::tree::render;

fn make_manager(sessions: Vec<SessionConfig>) -> SessionManager {
    let config = Config {
        hook_port: 19280,
        sessions,
    };
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<AppEvent>();
    let tmux: Arc<dyn agent_tree::tmux::TmuxOps> = Arc::new(MockTmuxOps::new());
    SessionManager::new(&config, tx, tmux)
}

fn session(name: &str, group: &str) -> SessionConfig {
    SessionConfig {
        name: name.into(),
        project_dir: "/tmp/test-project".into(),
        prompt: "".into(),
        allowed_tools: vec![],
        group: group.into(),
        auto_start: false,
        command: None,
    }
}

#[test]
fn flat_list_two_sessions() {
    let manager = make_manager(vec![session("task-a", "alpha"), session("task-b", "alpha")]);
    let lines = render::build_flat_lines(&manager);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].label, "task-a");
    assert_eq!(lines[1].label, "task-b");
    assert!(lines[0].session_id.is_some());
    assert!(lines[1].session_id.is_some());
    assert!(lines[0].group_name.is_none());
}

#[test]
fn flat_list_multiple_groups() {
    let manager = make_manager(vec![session("a", "g1"), session("b", "g2")]);
    let lines = render::build_flat_lines(&manager);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].label, "a");
    assert_eq!(lines[1].label, "b");
}

#[test]
fn flat_list_empty() {
    let manager = make_manager(vec![]);
    let lines = render::build_flat_lines(&manager);
    assert!(lines.is_empty());
}

#[test]
fn flat_list_session_status_icons() {
    let manager = make_manager(vec![session("test", "g")]);
    let lines = render::build_flat_lines(&manager);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].status_icon.as_deref(), Some("o"));
    assert_eq!(lines[0].status_label.as_deref(), Some("PEND"));
}

#[test]
fn flat_list_subtitle_has_path() {
    let manager = make_manager(vec![session("task-a", "alpha")]);
    let lines = render::build_flat_lines(&manager);
    assert_eq!(lines.len(), 1);
    let subtitle = lines[0].subtitle.as_deref().unwrap();
    assert!(subtitle.contains("/tmp/test-project"), "subtitle should contain path, got: {}", subtitle);
}

#[test]
fn flat_list_no_prefixes() {
    let manager = make_manager(vec![session("a", "g"), session("b", "g")]);
    let lines = render::build_flat_lines(&manager);
    assert_eq!(lines[0].prefix, "");
    assert_eq!(lines[1].prefix, "");
}
