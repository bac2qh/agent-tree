use anyhow::Result;

use super::TmuxOps;

pub struct MockTmuxOps {
    pub windows: std::sync::Mutex<Vec<String>>,
    pub captured: std::sync::Mutex<std::collections::HashMap<String, String>>,
}

impl Default for MockTmuxOps {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)] // used by integration tests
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

    fn bind_key_root(&self, _server: &str, _key: &str, _args: &[&str]) -> Result<()> {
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
