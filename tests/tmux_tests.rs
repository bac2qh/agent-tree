use std::sync::Arc;
use agent_tree::config::{Config, SessionConfig};
use agent_tree::events::AppEvent;
use agent_tree::session::manager::SessionManager;
use agent_tree::session::types::SessionStatus;
use agent_tree::tmux::{MockTmuxOps, TmuxOps};

fn make_manager_with_mock(sessions: Vec<SessionConfig>) -> (SessionManager, Arc<MockTmuxOps>) {
    let config = Config {
        hook_port: 19280,
        sessions,
    };
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<AppEvent>();
    let mock = Arc::new(MockTmuxOps::new());
    let tmux: Arc<dyn TmuxOps> = mock.clone();
    let manager = SessionManager::new(&config, tx, tmux);
    (manager, mock)
}

fn test_session_config(name: &str) -> SessionConfig {
    SessionConfig {
        name: name.into(),
        project_dir: ".".into(),
        prompt: "test prompt".into(),
        allowed_tools: vec![],
        group: "test".into(),
        auto_start: false,
        command: Some("echo hello".into()),
    }
}

#[test]
fn start_session_creates_tmux_window() {
    let (mut manager, mock) = make_manager_with_mock(vec![test_session_config("task-1")]);
    let id = manager.sessions[0].id;

    manager.start_session(id).unwrap();

    let windows = mock.windows.lock().unwrap();
    assert_eq!(windows.len(), 1);
    assert!(windows[0].starts_with("task-1-"));

    let session = manager.get(id).unwrap();
    assert_eq!(session.status, SessionStatus::Running);
    assert!(session.tmux_window_name.is_some());
}

#[test]
fn start_session_only_works_on_pending() {
    let (mut manager, mock) = make_manager_with_mock(vec![test_session_config("task-1")]);
    let id = manager.sessions[0].id;

    manager.start_session(id).unwrap();
    // Starting again should be a no-op
    manager.start_session(id).unwrap();

    let windows = mock.windows.lock().unwrap();
    assert_eq!(windows.len(), 1);
}

#[test]
fn poll_sessions_updates_captured_content() {
    let (mut manager, mock) = make_manager_with_mock(vec![test_session_config("task-1")]);
    let id = manager.sessions[0].id;

    manager.start_session(id).unwrap();

    let win_name = manager.get(id).unwrap().tmux_window_name.clone().unwrap();
    let target = format!("main:{}", win_name);
    mock.set_capture(&target, "Hello from the agent!\nLine 2\n");

    manager.poll_sessions();

    let session = manager.get(id).unwrap();
    assert!(session.captured_content.contains("Hello from the agent!"));
}

#[test]
fn poll_sessions_marks_completed_when_window_gone() {
    let (mut manager, mock) = make_manager_with_mock(vec![test_session_config("task-1")]);
    let id = manager.sessions[0].id;

    manager.start_session(id).unwrap();

    // Remove the window to simulate exit
    let win_name = manager.get(id).unwrap().tmux_window_name.clone().unwrap();
    mock.windows.lock().unwrap().retain(|w| w != &win_name);

    manager.poll_sessions();

    let session = manager.get(id).unwrap();
    assert_eq!(session.status, SessionStatus::Completed);
}

#[test]
fn session_status_labels_and_icons() {
    assert_eq!(SessionStatus::Pending.icon(), "o");
    assert_eq!(SessionStatus::Running.icon(), "*");
    assert_eq!(SessionStatus::Idle.icon(), "-");
    assert_eq!(SessionStatus::Completed.icon(), "v");
    assert_eq!(SessionStatus::Idle.label(), "IDLE");
}

#[test]
fn idle_detection_after_unchanged_content() {
    use agent_tree::session::types::Session;

    let config = test_session_config("idle-test");
    let mut session = Session::new(config);
    session.status = SessionStatus::Running;

    // First update sets the hash
    session.update_captured_content("some content".into());
    assert_eq!(session.status, SessionStatus::Running);

    // Same content again — but not enough time elapsed
    session.update_captured_content("some content".into());
    // Still running because 15s haven't passed (instant in tests)
    // We can't easily test the time-based idle without sleeping,
    // but we can test that different content resets
    session.update_captured_content("different content".into());
    assert_eq!(session.status, SessionStatus::Running);
}

#[test]
fn window_name_generation() {
    use agent_tree::session::process::window_name;
    let id = uuid::Uuid::new_v4();
    let name = window_name(id, "my cool task");
    assert!(name.starts_with("my-cool-task-"));
    assert!(name.len() <= 33); // 20 chars + dash + 8 uuid chars
}
