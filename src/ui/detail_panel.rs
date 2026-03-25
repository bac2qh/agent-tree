use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::colors::CatppuccinFrappe;
use crate::session::types::{Session, SessionStatus};

pub fn render_detail_panel(f: &mut Frame, area: Rect, session: Option<&Session>) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CatppuccinFrappe::BORDER))
        .title(Span::styled(
            " Detail ",
            Style::default()
                .fg(CatppuccinFrappe::BLUE)
                .add_modifier(Modifier::BOLD),
        ));

    let Some(session) = session else {
        let empty = Paragraph::new("No session selected.")
            .style(Style::default().fg(CatppuccinFrappe::SUBTEXT0))
            .block(block);
        f.render_widget(empty, area);
        return;
    };

    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header
            Constraint::Min(5),   // captured content
            Constraint::Length(1), // footer
        ])
        .split(inner);

    render_header(f, chunks[0], session);
    render_captured_content(f, chunks[1], session);
    render_footer(f, chunks[2], session);
}

fn render_header(f: &mut Frame, area: Rect, session: &Session) {
    let status_color = match &session.status {
        SessionStatus::Running => CatppuccinFrappe::GREEN,
        SessionStatus::ToolUse(_) => CatppuccinFrappe::SAPPHIRE,
        SessionStatus::Idle => CatppuccinFrappe::YELLOW,
        SessionStatus::PermissionNeeded => CatppuccinFrappe::RED,
        SessionStatus::SubagentRunning(_) => CatppuccinFrappe::MAUVE,
        SessionStatus::Completed => CatppuccinFrappe::TEAL,
        SessionStatus::Error(_) => CatppuccinFrappe::RED,
        SessionStatus::Pending => CatppuccinFrappe::SUBTEXT0,
        SessionStatus::Starting => CatppuccinFrappe::YELLOW,
    };

    let mut header_lines = vec![Line::from(vec![
        Span::styled(
            format!("Session: \"{}\"", session.config.name),
            Style::default()
                .fg(CatppuccinFrappe::TEXT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(
            format!("({})", session.status.label()),
            Style::default().fg(status_color),
        ),
    ])];

    if let Some(ref win) = session.tmux_window_name {
        header_lines.push(Line::from(vec![
            Span::styled("Window: ", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
            Span::styled(win, Style::default().fg(CatppuccinFrappe::PEACH)),
        ]));
    }

    if let Some(ref perm) = session.pending_permission {
        header_lines.push(Line::from(vec![
            Span::styled(
                format!("PERMISSION: {} — ", perm.tool_name),
                Style::default()
                    .fg(CatppuccinFrappe::RED)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("[a] approve  [d] deny", Style::default().fg(CatppuccinFrappe::YELLOW)),
        ]));
    }

    let header = Paragraph::new(header_lines);
    f.render_widget(header, area);
}

fn render_captured_content(f: &mut Frame, area: Rect, session: &Session) {
    if session.captured_content.is_empty() {
        let empty = Paragraph::new("No output captured yet.")
            .style(Style::default().fg(CatppuccinFrappe::SUBTEXT0));
        f.render_widget(empty, area);
        return;
    }

    let trimmed = trim_trailing_blanks(&session.captured_content);

    // Parse ANSI escape codes into styled ratatui Text, preserving colors
    let text = ansi_to_tui::IntoText::into_text(&trimmed)
        .unwrap_or_else(|_| ratatui::text::Text::raw(&trimmed));

    let lines: Vec<Line> = text.lines;

    // Auto-scroll: show last N lines that fit
    let visible = area.height as usize;
    let start = if lines.len() > visible {
        lines.len() - visible
    } else {
        0
    };

    let paragraph = Paragraph::new(lines[start..].to_vec()).wrap(Wrap { trim: false });
    f.render_widget(paragraph, area);
}

fn render_footer(f: &mut Frame, area: Rect, session: &Session) {
    let duration = session.elapsed_display();

    let footer = Line::from(vec![
        Span::styled("Duration: ", Style::default().fg(CatppuccinFrappe::SUBTEXT0)),
        Span::styled(&duration, Style::default().fg(CatppuccinFrappe::SAPPHIRE)),
    ]);

    let paragraph = Paragraph::new(footer);
    f.render_widget(paragraph, area);
}

/// Strip trailing blank lines from captured pane content.
fn trim_trailing_blanks(s: &str) -> String {
    let lines: Vec<&str> = s.lines().collect();
    let last_non_blank = lines.iter().rposition(|l| !l.trim().is_empty());
    match last_non_blank {
        Some(idx) => lines[..=idx].join("\n"),
        None => String::new(),
    }
}

