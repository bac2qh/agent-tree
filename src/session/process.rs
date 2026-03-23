use anyhow::Result;
use std::path::Path;
use uuid::Uuid;

use crate::config::SessionConfig;
use crate::tmux::{TmuxOps, TMUX_SERVER, TMUX_SESSION};

/// Generate a unique tmux window name for a session.
pub fn window_name(session_id: Uuid, config_name: &str) -> String {
    let short_id = &session_id.to_string()[..8];
    let sanitized: String = config_name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' { c } else { '-' })
        .take(20)
        .collect();
    format!("{}-{}", sanitized, short_id)
}

/// Resolve project_dir to an absolute path.
fn resolve_project_dir(project_dir: &str) -> Result<String> {
    let path = Path::new(project_dir);
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    // canonicalize fails if path doesn't exist, fall back to the joined path
    let resolved = abs.canonicalize().unwrap_or(abs);
    Ok(resolved.to_string_lossy().to_string())
}

/// Start a claude session in a tmux window.
pub fn start_session_in_tmux(
    session_id: Uuid,
    config: &SessionConfig,
    hook_port: u16,
    tmux: &dyn TmuxOps,
) -> Result<String> {
    let win_name = window_name(session_id, &config.name);
    let working_dir = resolve_project_dir(&config.project_dir)?;

    let shell_cmd = if let Some(ref custom_cmd) = config.command {
        custom_cmd.clone()
    } else {
        // Build the hook env var — use double quotes for the outer export
        // so we can embed single-quoted curl inside
        let hook_url = format!("http://127.0.0.1:{}/hooks/permission", hook_port);
        let hook_script = format!(
            r#"curl -sf -X POST -H "Content-Type: application/json" -d "{{\\"session_id\\":\\"{session_id}\\",\\"tool_name\\":\\"$TOOL_NAME\\",\\"tool_input\\":\\"$TOOL_INPUT\\"}}" "{hook_url}""#,
        );

        let mut claude_args = vec!["claude".to_string()];
        if !config.prompt.is_empty() {
            // Use double quotes for the prompt to avoid single-quote nesting
            let escaped = config.prompt.replace('\\', "\\\\").replace('"', "\\\"");
            claude_args.push("-p".to_string());
            claude_args.push(format!("\"{}\"", escaped));
        }
        if !config.allowed_tools.is_empty() {
            claude_args.push("--allowedTools".to_string());
            claude_args.push(config.allowed_tools.join(","));
        }

        format!(
            "export CLAUDE_CODE_HOOK_PRE_TOOL_USE=\"{}\" && {}",
            hook_script.replace('"', "\\\""),
            claude_args.join(" "),
        )
    };

    tmux.create_window(
        TMUX_SERVER,
        TMUX_SESSION,
        &win_name,
        &working_dir,
        Some(&shell_cmd),
    )?;

    Ok(win_name)
}
