use ratatui::{
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::app::AppMode;
use crate::colors::CatppuccinFrappe;

pub fn render_status_bar(f: &mut Frame, area: Rect, has_permission: bool, mode: &AppMode) {
    let hints = match mode {
        AppMode::NewSession => vec![
            hint("Tab", "Next field"),
            sep(),
            hint("Enter", "Create"),
            sep(),
            hint("Esc", "Cancel"),
        ],
        AppMode::Docked { .. } => vec![
            hint("prefix+Esc", "Undock"),
            sep(),
            hint("j/k", "Navigate"),
            sep(),
            hint("Enter", "Switch"),
            sep(),
            hint("q", "Quit"),
        ],
        AppMode::Normal => {
            let mut h = vec![
                hint("j/k", "Navigate"),
                sep(),
                hint("s", "Start"),
                sep(),
                hint("S", "Start all"),
                sep(),
                hint("Enter", "Zoom in"),
                sep(),
                hint("y", "Copy output"),
                sep(),
                hint("n", "New"),
                sep(),
                hint("D", "Delete"),
                sep(),
                hint("q", "Quit"),
            ];

            if has_permission {
                h.push(sep());
                h.push(Span::styled(
                    "[a]",
                    Style::default().fg(CatppuccinFrappe::GREEN),
                ));
                h.push(Span::styled(
                    " Approve",
                    Style::default().fg(CatppuccinFrappe::SUBTEXT0),
                ));
                h.push(sep());
                h.push(Span::styled(
                    "[d]",
                    Style::default().fg(CatppuccinFrappe::RED),
                ));
                h.push(Span::styled(
                    " Deny",
                    Style::default().fg(CatppuccinFrappe::SUBTEXT0),
                ));
            }
            h
        }
    };

    let line = Line::from(hints);
    let paragraph = Paragraph::new(line);
    f.render_widget(paragraph, area);
}

fn hint(key: &str, action: &str) -> Span<'static> {
    Span::styled(
        format!("[{}] {}", key, action),
        Style::default().fg(CatppuccinFrappe::SUBTEXT0),
    )
}

fn sep() -> Span<'static> {
    Span::styled("  ", Style::default())
}
