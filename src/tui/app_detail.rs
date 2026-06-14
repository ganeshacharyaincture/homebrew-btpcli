use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};

use crate::tui::components::status;
use crate::tui::AppDetailData;
use crate::utils::format;

pub fn render(f: &mut Frame, area: Rect, data: &AppDetailData) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Min(0),
        ])
        .split(area);

    // Name + State
    let name_state = Line::from(vec![
        Span::styled(&data.detail.name, Style::default().fg(Color::Cyan)),
        Span::raw("  "),
        Span::styled(
            format!("[{}]", data.detail.state.as_str()),
            status::status_style(&data.detail.state),
        ),
    ]);
    let info = Paragraph::new(name_state)
        .block(Block::default().borders(Borders::ALL).title("App"));
    f.render_widget(info, chunks[0]);

    // GUID + lifecycle
    let meta = format!(
        "GUID: {}  |  Buildpack: {:?}  |  Stack: {}  |  Created: {}",
        data.detail.guid,
        data.detail
            .lifecycle
            .data
            .buildpacks
            .first()
            .unwrap_or(&String::from("unknown")),
        data.detail.lifecycle.data.stack,
        data.detail.created_at
    );
    let meta_p = Paragraph::new(meta).block(Block::default().borders(Borders::ALL));
    f.render_widget(meta_p, chunks[1]);

    // Routes
    let routes_str: Vec<String> = data
        .routes
        .iter()
        .map(|r| r.url.clone())
        .collect();
    let routes_p = Paragraph::new(routes_str.join(", "))
        .block(Block::default().borders(Borders::ALL).title("Routes"));
    f.render_widget(routes_p, chunks[2]);

    // Processes header
    let proc_header = Paragraph::new("Processes:")
        .style(Style::default().fg(Color::White));
    f.render_widget(proc_header, chunks[3]);

    // Processes table
    if !data.processes.is_empty() {
        let header_cells = ["Type", "Instances", "Memory", "Disk", "Command"]
            .iter()
            .map(|h| Cell::from(*h).style(Style::default().fg(Color::White)));
        let header = Row::new(header_cells).height(1);

        let rows: Vec<Row> = data
            .processes
            .iter()
            .map(|p| {
                let cells = vec![
                    Cell::from(p.process_type.clone()),
                    Cell::from(format!("{}", p.instances)),
                    Cell::from(format::format_bytes(p.memory_in_mb)),
                    Cell::from(format::format_bytes(p.disk_in_mb)),
                    Cell::from(p.command.clone().unwrap_or_default()),
                ];
                Row::new(cells).height(1)
            })
            .collect();

        let widths = [
            Constraint::Percentage(15),
            Constraint::Percentage(15),
            Constraint::Percentage(15),
            Constraint::Percentage(15),
            Constraint::Percentage(40),
        ];

        let table = Table::new(rows, widths).header(header);
        let remaining_height = (area.y + area.height).saturating_sub(chunks[4].y);
        let combined = Rect::new(chunks[4].x, chunks[4].y, chunks[4].width, remaining_height);
        f.render_widget(table, combined);
    } else {
        let empty =
            Paragraph::new("  No processes found").style(Style::default().fg(Color::DarkGray));
        f.render_widget(empty, chunks[5]);
    }
}
