use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState},
    Frame,
};

use crate::colors::CatppuccinFrappe;
use crate::tree::render::RenderedLine;

pub fn render_tree_panel(
    f: &mut Frame,
    area: Rect,
    lines: &[RenderedLine],
    list_state: &mut ListState,
    focused: bool,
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
                    let color = line.status_color.unwrap_or(CatppuccinFrappe::TEXT);
                    spans.push(Span::raw(" "));
                    spans.push(Span::styled(
                        icon,
                        Style::default().fg(color).add_modifier(Modifier::BOLD),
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
                    let subtitle_color = if line.is_permission {
                        CatppuccinFrappe::RED
                    } else {
                        CatppuccinFrappe::SURFACE2
                    };
                    let line2 = Line::from(Span::styled(
                        format!("  {}", subtitle),
                        Style::default().fg(subtitle_color),
                    ));
                    ListItem::new(vec![line1, line2])
                } else {
                    ListItem::new(line1)
                }
            }
        })
        .collect();

    let (border_color, border_type, title_style) = if focused {
        (
            CatppuccinFrappe::BLUE,
            BorderType::Thick,
            Style::default()
                .fg(CatppuccinFrappe::BLUE)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        (
            CatppuccinFrappe::SURFACE0,
            BorderType::Plain,
            Style::default().fg(CatppuccinFrappe::SURFACE0),
        )
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(border_type)
        .border_style(Style::default().fg(border_color))
        .title(Span::styled(if focused { " ● Sessions " } else { " Sessions " }, title_style));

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

