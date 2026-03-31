use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

use super::{App, Panel};

impl App {
    pub fn handle_mouse(&mut self, mouse: MouseEvent) -> anyhow::Result<()> {
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let split_col = self.split_column();
                let col = mouse.column;

                if self.docked_id.is_none() && col.abs_diff(split_col) <= 1 {
                    self.dragging_split = true;
                } else if self.docked_id.is_none() {
                    self.focused_panel = if col < split_col {
                        Panel::Tree
                    } else {
                        Panel::Detail
                    };
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                if self.dragging_split && self.main_area_width > 0 {
                    let percent =
                        (mouse.column as u32 * 100 / self.main_area_width as u32) as u16;
                    self.split_percent = percent.clamp(15, 85);
                }
            }
            MouseEventKind::Up(MouseButton::Left) => {
                self.dragging_split = false;
            }
            _ => {}
        }
        Ok(())
    }

    fn split_column(&self) -> u16 {
        if self.main_area_width == 0 {
            return 0;
        }
        self.main_area_width * self.split_percent / 100
    }
}
