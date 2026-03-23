use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::colors::CatppuccinFrappe;
use crate::session::types::{Session, SessionStatus};

/// Get cleaned (ANSI-stripped, trailing-blanks-trimmed) content for a session.
pub fn cleaned_content(session: &Session) -> String {
    let cleaned = strip_ansi(&session.captured_content);
    trim_trailing_blanks(&cleaned)
}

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
        SessionStatus::Idle => CatppuccinFrappe::YELLOW,
        SessionStatus::PermissionNeeded => CatppuccinFrappe::RED,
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

    // Strip ANSI escape codes and trailing blank lines
    let cleaned = strip_ansi(&session.captured_content);
    let trimmed = trim_trailing_blanks(&cleaned);

    let lines: Vec<Line> = trimmed
        .lines()
        .map(|line| {
            Line::from(Span::styled(
                line.to_string(),
                Style::default().fg(CatppuccinFrappe::TEXT),
            ))
        })
        .collect();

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

/// Strip ANSI escape codes (CSI, OSC, and other common sequences).
fn strip_ansi(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek() {
                Some(&'[') => {
                    // CSI sequence: ESC [ ... (letter)
                    chars.next();
                    while let Some(&next) = chars.peek() {
                        chars.next();
                        if next.is_ascii_alphabetic() {
                            break;
                        }
                    }
                }
                Some(&']') => {
                    // OSC sequence: ESC ] ... (ST or BEL)
                    chars.next();
                    while let Some(next) = chars.next() {
                        if next == '\x07' {
                            break;
                        }
                        if next == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(&'(' | &')') => {
                    // Character set designation: ESC ( X or ESC ) X
                    chars.next();
                    chars.next();
                }
                _ => {
                    // Unknown ESC sequence, skip one char
                    chars.next();
                }
            }
        } else {
            result.push(c);
        }
    }
    result
}
