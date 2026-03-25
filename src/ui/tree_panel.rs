use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
    Frame,
};

use crate::colors::CatppuccinFrappe;
use crate::tree::render::RenderedLine;

pub fn render_tree_panel(
    f: &mut Frame,
    area: Rect,
    lines: &[RenderedLine],
    list_state: &mut ListState,
) {
    let items: Vec<ListItem> = lines
        .iter()
        .map(|line| {
            let mut spans = vec![Span::styled(
                &line.prefix,
                Style::default().fg(CatppuccinFrappe::SURFACE2),
            )];

            if line.group_name.is_some() {
                // Group header
                spans.push(Span::styled(
                    &line.label,
                    Style::default()
                        .fg(CatppuccinFrappe::LAVENDER)
                        .add_modifier(Modifier::BOLD),
                ));
                ListItem::new(Line::from(spans))
            } else {
                // Session node
                let name_color = if line.is_permission {
                    CatppuccinFrappe::RED
                } else {
                    CatppuccinFrappe::TEXT
                };
                spans.push(Span::styled(&line.label, Style::default().fg(name_color)));

                if let Some(ref icon) = line.status_icon {
                    let icon_color = status_color(icon);
                    spans.push(Span::raw(" "));
                    spans.push(Span::styled(
                        icon,
                        Style::default().fg(icon_color).add_modifier(Modifier::BOLD),
                    ));
                }
                if let Some(ref label) = line.status_label {
                    spans.push(Span::raw(" "));
                    spans.push(Span::styled(
                        label,
                        Style::default().fg(CatppuccinFrappe::SUBTEXT0),
                    ));
                }

                let line1 = Line::from(spans);

                if let Some(ref subtitle) = line.subtitle {
                    let line2 = Line::from(Span::styled(
                        format!("  {}", subtitle),
                        Style::default().fg(CatppuccinFrappe::SURFACE2),
                    ));
                    ListItem::new(vec![line1, line2])
                } else {
                    ListItem::new(line1)
                }
            }
        })
        .collect();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CatppuccinFrappe::BORDER))
        .title(Span::styled(
            " Sessions ",
            Style::default()
                .fg(CatppuccinFrappe::BLUE)
                .add_modifier(Modifier::BOLD),
        ));

    let list = List::new(items)
        .block(block)
        .highlight_style(
            Style::default()
                .bg(CatppuccinFrappe::SELECTED_BG)
                .fg(CatppuccinFrappe::TEXT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    f.render_stateful_widget(list, area, list_state);
}

fn status_color(icon: &str) -> ratatui::style::Color {
    match icon {
        "*" => CatppuccinFrappe::GREEN,
        ">" => CatppuccinFrappe::SAPPHIRE,
        "o" => CatppuccinFrappe::SUBTEXT0,
        "~" => CatppuccinFrappe::YELLOW,
        "-" => CatppuccinFrappe::PEACH,
        "!" => CatppuccinFrappe::RED,
        "+" => CatppuccinFrappe::MAUVE,
        "v" => CatppuccinFrappe::TEAL,
        "x" => CatppuccinFrappe::RED,
        _ => CatppuccinFrappe::TEXT,
    }
}
