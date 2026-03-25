use crate::tmux::{self, TMUX_SERVER};

use super::App;

impl App {
    pub fn setup_tab_binding(&self) -> anyhow::Result<()> {
        let tui = tmux::tui_pane(0);
        self.tmux.bind_key_root(
            TMUX_SERVER,
            "Tab",
            &[
                "if-shell",
                "-F",
                "#{==:#{pane_index},1}",
                &format!("select-pane -t {}", tui),
                "send-keys Tab",
            ],
        )?;
        Ok(())
    }

    pub fn sync_docked_session(&mut self) -> anyhow::Result<()> {
        let new_id = self.selected_session_id;
        if new_id == self.docked_id {
            return Ok(());
        }

        let old_docked = self.docked_id;
        let new_win = new_id.and_then(|id| {
            self.session_manager
                .get(id)
                .and_then(|s| s.tmux_window_name.clone())
        });

        match (old_docked, new_win.as_deref()) {
            // Swap: already docked, navigating to a different session
            (Some(old_id), Some(new_win_name)) => {
                let docked_pane = tmux::tui_pane(1);
                let new_pane = format!("{}.0", tmux::session_target(new_win_name));
                if self
                    .tmux
                    .swap_pane(TMUX_SERVER, &new_pane, &docked_pane)
                    .is_ok()
                {
                    // After swap-pane, old session's pane now lives in new session's
                    // former window. Swap tmux_window_name so future swaps target the
                    // correct window.
                    let old_win = self
                        .session_manager
                        .get(old_id)
                        .and_then(|s| s.tmux_window_name.clone());
                    if let Some(s) = self.session_manager.get_mut(old_id) {
                        s.tmux_window_name = Some(new_win_name.to_string());
                        s.docked = false;
                    }
                    self.docked_id = new_id;
                    if let Some(id) = new_id {
                        if let Some(s) = self.session_manager.get_mut(id) {
                            s.tmux_window_name = old_win;
                            s.docked = true;
                        }
                    }
                    // Keep focus on TUI pane after swap
                    let _ = self.tmux.select_pane(TMUX_SERVER, &tmux::tui_pane(0));
                }
            }
            // Undock: was docked, navigated to group header (no session)
            (Some(old_id), None) => {
                if let Some(session) = self.session_manager.get_mut(old_id) {
                    if let Some(ref win_name) = session.tmux_window_name {
                        let _ = self.tmux.break_pane(TMUX_SERVER, &tmux::tui_pane(1), win_name);
                    }
                    session.docked = false;
                }
                self.docked_id = None;
            }
            // Initial dock: nothing docked yet
            (None, Some(new_win_name)) => {
                let src = tmux::session_target(new_win_name);
                let dst = tmux::session_target(tmux::TUI_WINDOW);
                if self.tmux.join_pane(TMUX_SERVER, &src, &dst, 65).is_ok() {
                    let _ = self.tmux.select_pane(TMUX_SERVER, &tmux::tui_pane(0));
                    self.docked_id = new_id;
                    if let Some(id) = new_id {
                        if let Some(s) = self.session_manager.get_mut(id) {
                            s.docked = true;
                        }
                    }
                }
            }
            // Nothing docked, nothing to dock
            (None, None) => {}
        }
        Ok(())
    }
}
