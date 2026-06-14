use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Style},
    text::Span,
    widgets::{Cell, Row, Table, TableState},
    Frame,
};

use crate::tui::components::status;
use crate::tui::AppState;
use crate::utils::format;

pub fn render(f: &mut Frame, area: Rect, state: &AppState) {
    let header_cells = ["Name", "Instances", "Memory", "Disk", "State"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::White)));
    let header = Row::new(header_cells).height(1);

    let rows: Vec<Row> = state
        .apps
        .iter()
        .map(|app| {
            let (instances, memory, disk) = (0, 0, 0);
            let cells = vec![
                Cell::from(app.name.clone()),
                Cell::from(format!("{}/{}", instances, instances)),
                Cell::from(format::format_bytes(memory)),
                Cell::from(format::format_bytes(disk)),
                Cell::from(Span::styled(
                    app.state.as_str(),
                    status::status_style(&app.state),
                )),
            ];
            Row::new(cells).height(1)
        })
        .collect();

    let widths = [
        Constraint::Percentage(30),
        Constraint::Percentage(15),
        Constraint::Percentage(15),
        Constraint::Percentage(15),
        Constraint::Percentage(25),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .row_highlight_style(Style::default().bg(Color::DarkGray))
        .highlight_symbol(">> ");

    let mut table_state = TableState::default();
    table_state.select(Some(state.selected_index));

    f.render_stateful_widget(table, area, &mut table_state);
}
