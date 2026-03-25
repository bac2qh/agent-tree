use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::colors::CatppuccinFrappe;

use super::{App, NewSessionField};

impl App {
    pub(super) fn draw_new_session_dialog(&self, f: &mut Frame, area: Rect) {
        let dialog_area = centered_rect(70, 11, area);

        f.render_widget(Clear, dialog_area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(CatppuccinFrappe::BLUE))
            .title(Span::styled(
                " New Session ",
                Style::default()
                    .fg(CatppuccinFrappe::BLUE)
                    .add_modifier(Modifier::BOLD),
            ));

        let inner = block.inner(dialog_area);
        f.render_widget(block, dialog_area);

        let field_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(1),
            ])
            .split(inner);

        // Field 1: Project Dir (with fzf indicator)
        let dir_style = if self.new_session_field == NewSessionField::ProjectDir {
            Style::default().fg(CatppuccinFrappe::YELLOW)
        } else {
            Style::default().fg(CatppuccinFrappe::SUBTEXT0)
        };
        let dir_label = if self.fzf_open {
            "Project Dir: [fzf picking...]"
        } else {
            "Project Dir:"
        };
        let dir_lines = vec![
            Line::from(Span::styled(dir_label, dir_style)),
            Line::from(Span::styled(
                format!("{}_", &self.input_project_dir),
                Style::default().fg(CatppuccinFrappe::TEXT),
            )),
        ];
        f.render_widget(Paragraph::new(dir_lines), field_chunks[0]);

        // Field 2: Name (optional, auto-derived)
        let name_style = if self.new_session_field == NewSessionField::Name {
            Style::default().fg(CatppuccinFrappe::YELLOW)
        } else {
            Style::default().fg(CatppuccinFrappe::SUBTEXT0)
        };
        let name_lines = vec![
            Line::from(Span::styled("Name (auto):", name_style)),
            Line::from(Span::styled(
                format!("{}_", &self.input_name),
                Style::default().fg(CatppuccinFrappe::TEXT),
            )),
        ];
        f.render_widget(Paragraph::new(name_lines), field_chunks[1]);

        // Field 3: Group (optional)
        let group_style = if self.new_session_field == NewSessionField::Group {
            Style::default().fg(CatppuccinFrappe::YELLOW)
        } else {
            Style::default().fg(CatppuccinFrappe::SUBTEXT0)
        };
        let group_lines = vec![
            Line::from(Span::styled("Group (optional):", group_style)),
            Line::from(Span::styled(
                format!("{}_", &self.input_group),
                Style::default().fg(CatppuccinFrappe::TEXT),
            )),
        ];
        f.render_widget(Paragraph::new(group_lines), field_chunks[2]);

        let help = Line::from(vec![
            Span::styled("Tab", Style::default().fg(CatppuccinFrappe::YELLOW)),
            Span::styled(" next  ", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
            Span::styled("Enter", Style::default().fg(CatppuccinFrappe::GREEN)),
            Span::styled(" create  ", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
            Span::styled("Esc", Style::default().fg(CatppuccinFrappe::RED)),
            Span::styled(" cancel", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
        ]);
        f.render_widget(Paragraph::new(help), field_chunks[3]);
    }

    pub(super) fn draw_confirm_quit_dialog(&self, f: &mut Frame, area: Rect) {
        let dialog_area = centered_rect(34, 5, area);

        f.render_widget(Clear, dialog_area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(CatppuccinFrappe::RED))
            .title(Span::styled(
                " Quit ",
                Style::default()
                    .fg(CatppuccinFrappe::RED)
                    .add_modifier(Modifier::BOLD),
            ));

        let inner = block.inner(dialog_area);
        f.render_widget(block, dialog_area);

        let lines = [
            Line::from(Span::styled(
                "Kill tmux server & quit?",
                Style::default().fg(CatppuccinFrappe::TEXT),
            )),
            Line::from(vec![
                Span::styled("[y]", Style::default().fg(CatppuccinFrappe::GREEN)),
                Span::styled("es  ", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
                Span::styled("[n]", Style::default().fg(CatppuccinFrappe::RED)),
                Span::styled("o", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
            ]),
        ];

        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Length(1)])
            .split(inner);

        f.render_widget(Paragraph::new(vec![lines[0].clone()]), layout[0]);
        f.render_widget(Paragraph::new(vec![lines[1].clone()]), layout[1]);
    }
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let w = width.min(area.width.saturating_sub(4));
    let x = (area.width.saturating_sub(w)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;
    Rect::new(x, y, w, height)
}
