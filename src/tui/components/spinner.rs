use ratatui::{
    style::{Color, Style},
    text::Span,
};

pub fn spinner_frame(idx: usize) -> Span<'static> {
    let frames = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    Span::styled(
        frames[idx % frames.len()],
        Style::default().fg(Color::Yellow),
    )
}
