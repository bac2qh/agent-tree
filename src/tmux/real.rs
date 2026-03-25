use anyhow::Result;

use super::TmuxOps;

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
