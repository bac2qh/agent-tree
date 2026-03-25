use anyhow::Result;

pub const TMUX_SERVER: &str = "agent-tree";
pub const TMUX_SESSION: &str = "main";
pub const TUI_WINDOW: &str = "tree";

pub trait TmuxOps: Send + Sync {
    fn has_session(&self, server: &str, session: &str) -> Result<bool>;
    fn create_session(
        &self,
        server: &str,
        session: &str,
        window_name: &str,
        working_dir: &str,
    ) -> Result<()>;
    fn create_window(
        &self,
        server: &str,
        session: &str,
        window_name: &str,
        working_dir: &str,
        command: Option<&str>,
    ) -> Result<()>;
    #[allow(dead_code)]
    fn kill_window(&self, server: &str, target: &str) -> Result<()>;
    fn window_exists(&self, server: &str, target: &str) -> Result<bool>;
    fn capture_pane(&self, server: &str, target: &str, lines: u16) -> Result<String>;
    fn send_keys(&self, server: &str, target: &str, keys: &str) -> Result<()>;
    fn select_window(&self, server: &str, target: &str) -> Result<()>;
    #[allow(dead_code)]
    fn list_windows(&self, server: &str, session: &str) -> Result<Vec<String>>;
    fn attach(&self, server: &str, session: &str) -> Result<()>;
    fn join_pane(&self, server: &str, src: &str, dst: &str, size_percent: u16) -> Result<()>;
    fn break_pane(&self, server: &str, src: &str, new_window_name: &str) -> Result<()>;
    fn select_pane(&self, server: &str, target: &str) -> Result<()>;
    fn bind_key(&self, server: &str, key: &str, command: &str) -> Result<()>;
    fn unbind_key(&self, server: &str, key: &str) -> Result<()>;
    fn bind_key_root(&self, server: &str, key: &str, args: &[&str]) -> Result<()>;
    fn unbind_key_root(&self, server: &str, key: &str) -> Result<()>;
    fn kill_server(&self, server: &str) -> Result<()>;
    fn swap_pane(&self, server: &str, src: &str, dst: &str) -> Result<()>;
    fn display_popup(&self, server: &str, width: &str, height: &str, command: &str) -> Result<()>;
}

pub struct RealTmuxOps;

impl TmuxOps for RealTmuxOps {
    fn has_session(&self, server: &str, session: &str) -> Result<bool> {
        let output = std::process::Command::new("tmux")
            .args(["-L", server, "has-session", "-t", session])
            .output()?;
        Ok(output.status.success())
    }

    fn create_session(
        &self,
        server: &str,
        session: &str,
        window_name: &str,
        working_dir: &str,
    ) -> Result<()> {
        let output = std::process::Command::new("tmux")
            .args([
                "-L",
                server,
                "new-session",
                "-d",
                "-s",
                session,
                "-n",
                window_name,
                "-c",
                working_dir,
            ])
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to create tmux session: {}", stderr);
        }
        Ok(())
    }

    fn create_window(
        &self,
        server: &str,
        session: &str,
        window_name: &str,
        working_dir: &str,
        command: Option<&str>,
    ) -> Result<()> {
        let target = format!("{}:{}", session, window_name);
        let mut cmd = std::process::Command::new("tmux");
        cmd.args([
            "-L",
            server,
            "new-window",
            "-d",
            "-t",
            session,
            "-n",
            window_name,
            "-c",
            working_dir,
        ]);

        if let Some(shell_cmd) = command {
            // Wrap so window stays open after command exits
            let wrapped = format!("{}; exec $SHELL", shell_cmd);
            cmd.args(["sh", "-c", &wrapped]);
        }

        let output = cmd.output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to create tmux window '{}': {}", target, stderr);
        }
        Ok(())
    }

    fn kill_window(&self, server: &str, target: &str) -> Result<()> {
        std::process::Command::new("tmux")
            .args(["-L", server, "kill-window", "-t", target])
            .output()?;
        Ok(())
    }

    fn window_exists(&self, server: &str, target: &str) -> Result<bool> {
        let output = std::process::Command::new("tmux")
            .args(["-L", server, "display-message", "-t", target, "-p", "#{window_id}"])
            .output()?;
        Ok(output.status.success())
    }

    fn capture_pane(&self, server: &str, target: &str, lines: u16) -> Result<String> {
        let output = std::process::Command::new("tmux")
            .args([
                "-L",
                server,
                "capture-pane",
                "-t",
                target,
                "-p",
                "-e",
                "-S",
                &format!("-{}", lines),
            ])
            .output()?;
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    fn send_keys(&self, server: &str, target: &str, keys: &str) -> Result<()> {
        std::process::Command::new("tmux")
            .args(["-L", server, "send-keys", "-t", target, keys, "Enter"])
            .output()?;
        Ok(())
    }

    fn select_window(&self, server: &str, target: &str) -> Result<()> {
        std::process::Command::new("tmux")
            .args(["-L", server, "select-window", "-t", target])
            .output()?;
        Ok(())
    }

    fn list_windows(&self, server: &str, session: &str) -> Result<Vec<String>> {
        let output = std::process::Command::new("tmux")
            .args([
                "-L",
                server,
                "list-windows",
                "-t",
                session,
                "-F",
                "#{window_name}",
            ])
            .output()?;
        if !output.status.success() {
            return Ok(vec![]);
        }
        let names = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|s| s.to_string())
            .collect();
        Ok(names)
    }

    fn attach(&self, server: &str, session: &str) -> Result<()> {
        let status = std::process::Command::new("tmux")
            .args(["-L", server, "attach", "-t", session])
            .status()?;
        if !status.success() {
            anyhow::bail!("tmux attach failed");
        }
        Ok(())
    }

    fn join_pane(&self, server: &str, src: &str, dst: &str, size_percent: u16) -> Result<()> {
        let output = std::process::Command::new("tmux")
            .args([
                "-L", server, "join-pane", "-h", "-s", src, "-t", dst,
                "-l", &format!("{}%", size_percent),
            ])
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to join pane: {}", stderr);
        }
        Ok(())
    }

    fn break_pane(&self, server: &str, src: &str, new_window_name: &str) -> Result<()> {
        let output = std::process::Command::new("tmux")
            .args(["-L", server, "break-pane", "-d", "-s", src, "-n", new_window_name])
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to break pane: {}", stderr);
        }
        Ok(())
    }

    fn select_pane(&self, server: &str, target: &str) -> Result<()> {
        let output = std::process::Command::new("tmux")
            .args(["-L", server, "select-pane", "-t", target])
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to select pane: {}", stderr);
        }
        Ok(())
    }

    fn bind_key(&self, server: &str, key: &str, command: &str) -> Result<()> {
        let output = std::process::Command::new("tmux")
            .args(["-L", server, "bind-key", key, "run-shell", command])
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to bind key: {}", stderr);
        }
        Ok(())
    }

    fn unbind_key(&self, server: &str, key: &str) -> Result<()> {
        let output = std::process::Command::new("tmux")
            .args(["-L", server, "unbind-key", key])
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to unbind key: {}", stderr);
        }
        Ok(())
    }

    fn bind_key_root(&self, server: &str, key: &str, args: &[&str]) -> Result<()> {
        let mut cmd = std::process::Command::new("tmux");
        cmd.args(["-L", server, "bind-key", "-n", key]);
        cmd.args(args);
        let output = cmd.output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to bind root key: {}", stderr);
        }
        Ok(())
    }

    fn unbind_key_root(&self, server: &str, key: &str) -> Result<()> {
        let output = std::process::Command::new("tmux")
            .args(["-L", server, "unbind-key", "-n", key])
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to unbind root key: {}", stderr);
        }
        Ok(())
    }

    fn kill_server(&self, server: &str) -> Result<()> {
        std::process::Command::new("tmux")
            .args(["-L", server, "kill-server"])
            .output()?;
        Ok(())
    }

    fn swap_pane(&self, server: &str, src: &str, dst: &str) -> Result<()> {
        let output = std::process::Command::new("tmux")
            .args(["-L", server, "swap-pane", "-s", src, "-t", dst])
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Failed to swap pane: {}", stderr);
        }
        Ok(())
    }

    fn display_popup(&self, server: &str, width: &str, height: &str, command: &str) -> Result<()> {
        std::process::Command::new("tmux")
            .args(["-L", server, "display-popup", "-w", width, "-h", height, "-E", command])
            .output()?;
        Ok(())
    }
}

#[allow(dead_code)]
pub struct MockTmuxOps {
    pub windows: std::sync::Mutex<Vec<String>>,
    pub captured: std::sync::Mutex<std::collections::HashMap<String, String>>,
}

#[allow(dead_code)]
impl MockTmuxOps {
    pub fn new() -> Self {
        Self {
            windows: std::sync::Mutex::new(vec![]),
            captured: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    pub fn set_capture(&self, target: &str, content: &str) {
        self.captured
            .lock()
            .unwrap()
            .insert(target.to_string(), content.to_string());
    }
}

impl TmuxOps for MockTmuxOps {
    fn has_session(&self, _server: &str, _session: &str) -> Result<bool> {
        Ok(true)
    }

    fn create_session(
        &self,
        _server: &str,
        _session: &str,
        window_name: &str,
        _working_dir: &str,
    ) -> Result<()> {
        self.windows.lock().unwrap().push(window_name.to_string());
        Ok(())
    }

    fn create_window(
        &self,
        _server: &str,
        _session: &str,
        window_name: &str,
        _working_dir: &str,
        _command: Option<&str>,
    ) -> Result<()> {
        self.windows.lock().unwrap().push(window_name.to_string());
        Ok(())
    }

    fn kill_window(&self, _server: &str, target: &str) -> Result<()> {
        let name = target.split(':').last().unwrap_or(target);
        self.windows.lock().unwrap().retain(|w| w != name);
        Ok(())
    }

    fn window_exists(&self, _server: &str, target: &str) -> Result<bool> {
        let name = target.split(':').last().unwrap_or(target);
        Ok(self.windows.lock().unwrap().contains(&name.to_string()))
    }

    fn capture_pane(&self, _server: &str, target: &str, _lines: u16) -> Result<String> {
        Ok(self
            .captured
            .lock()
            .unwrap()
            .get(target)
            .cloned()
            .unwrap_or_default())
    }

    fn send_keys(&self, _server: &str, _target: &str, _keys: &str) -> Result<()> {
        Ok(())
    }

    fn select_window(&self, _server: &str, _target: &str) -> Result<()> {
        Ok(())
    }

    fn list_windows(&self, _server: &str, _session: &str) -> Result<Vec<String>> {
        Ok(self.windows.lock().unwrap().clone())
    }

    fn attach(&self, _server: &str, _session: &str) -> Result<()> {
        Ok(())
    }

    fn join_pane(&self, _server: &str, _src: &str, _dst: &str, _size_percent: u16) -> Result<()> {
        Ok(())
    }

    fn break_pane(&self, _server: &str, _src: &str, _new_window_name: &str) -> Result<()> {
        Ok(())
    }

    fn select_pane(&self, _server: &str, _target: &str) -> Result<()> {
        Ok(())
    }

    fn bind_key(&self, _server: &str, _key: &str, _command: &str) -> Result<()> {
        Ok(())
    }

    fn unbind_key(&self, _server: &str, _key: &str) -> Result<()> {
        Ok(())
    }

    fn bind_key_root(&self, _server: &str, _key: &str, _args: &[&str]) -> Result<()> {
        Ok(())
    }

    fn unbind_key_root(&self, _server: &str, _key: &str) -> Result<()> {
        Ok(())
    }

    fn kill_server(&self, _server: &str) -> Result<()> {
        Ok(())
    }

    fn swap_pane(&self, _server: &str, _src: &str, _dst: &str) -> Result<()> {
        Ok(())
    }

    fn display_popup(&self, _server: &str, _width: &str, _height: &str, _command: &str) -> Result<()> {
        Ok(())
    }
}
