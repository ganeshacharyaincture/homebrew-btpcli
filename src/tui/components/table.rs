use ratatui::{
    layout::Rect,
    style::Style,
    widgets::{Row, Table, TableState},
    Frame,
};

pub struct TableWidget<'a> {
    pub header: Vec<&'a str>,
    pub rows: Vec<Row<'a>>,
    pub state: TableState,
    pub selected_style: Style,
    pub header_style: Style,
}

impl<'a> TableWidget<'a> {
    pub fn render(mut self, f: &mut Frame, area: Rect) {
        self.state.select(Some(self.selected_index()));
        let widths = self.column_widths(area.width);
        let table = Table::new(self.rows, &widths)
            .header(
                Row::new(self.header)
                    .style(self.header_style)
                    .height(1),
            )
            .row_highlight_style(self.selected_style)
            .highlight_symbol(">> ");
        f.render_stateful_widget(table, area, &mut self.state);
    }

    fn selected_index(&self) -> usize {
        self.state.selected().unwrap_or(0)
    }

    fn column_widths(&self, total_width: u16) -> Vec<ratatui::layout::Constraint> {
        let count = self.header.len() as u16;
        let equal = total_width / count;
        (0..count)
            .map(|_| ratatui::layout::Constraint::Length(equal))
            .collect()
    }
}
