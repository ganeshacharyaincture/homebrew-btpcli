use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Style},
    text::Span,
    widgets::{Cell, Row, Table, TableState},
    Frame,
};

use crate::tui::AppState;

pub fn render(f: &mut Frame, area: Rect, state: &AppState) {
    let header_cells = ["Name", "Service", "Plan", "State"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::White)));
    let header = Row::new(header_cells).height(1);

    let rows: Vec<Row> = state
        .services
        .iter()
        .map(|svc| {
            let op_state = svc
                .last_operation
                .as_ref()
                .map(|op| op.state.as_str())
                .unwrap_or("unknown");
            let cells = vec![
                Cell::from(svc.name.clone()),
                Cell::from(
                    svc.service_label
                        .clone()
                        .unwrap_or_else(|| String::from("-")),
                ),
                Cell::from(
                    svc.service_plan_name
                        .clone()
                        .unwrap_or_else(|| String::from("-")),
                ),
                Cell::from(Span::styled(op_state, operation_style(op_state))),
            ];
            Row::new(cells).height(1)
        })
        .collect();

    let widths = [
        Constraint::Percentage(30),
        Constraint::Percentage(25),
        Constraint::Percentage(25),
        Constraint::Percentage(20),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .row_highlight_style(Style::default().bg(Color::DarkGray))
        .highlight_symbol(">> ");

    let mut table_state = TableState::default();
    table_state.select(Some(state.selected_index));

    f.render_stateful_widget(table, area, &mut table_state);
}

fn operation_style(state: &str) -> Style {
    match state {
        "succeeded" | "create succeeded" => Style::default().fg(Color::Green),
        "failed" | "create failed" => Style::default().fg(Color::Red),
        "in progress" | "update in progress" => Style::default().fg(Color::Yellow),
        _ => Style::default().fg(Color::Gray),
    }
}
