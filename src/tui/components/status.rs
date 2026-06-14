use ratatui::style::{Color, Style};

use crate::models::app::AppState;

pub fn status_style(state: &AppState) -> Style {
    match state {
        AppState::STARTED => Style::default().fg(Color::Green),
        AppState::STOPPED => Style::default().fg(Color::Red),
        AppState::CRASHED => Style::default().fg(Color::Magenta),
        AppState::Unknown(_) => Style::default().fg(Color::Yellow),
    }
}
