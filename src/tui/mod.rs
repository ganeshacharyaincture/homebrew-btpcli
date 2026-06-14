pub mod app_detail;
pub mod app_list;
pub mod components;
pub mod service_list;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::Span,
    widgets::{Block, Borders, Paragraph, Tabs},
    Frame, Terminal,
};
use std::io;

use crate::api::client::ApiClient;
use crate::models::app::{App, AppDetail, Process, Route};
use crate::models::service::{ServiceBinding, ServiceInstance};

pub enum ActiveView {
    Apps,
    Services,
}

pub struct AppState {
    pub apps: Vec<App>,
    pub services: Vec<ServiceInstance>,
    pub selected_index: usize,
    pub active_view: ActiveView,
    pub show_detail: Option<AppDetailData>,
    pub loading: bool,
    pub error: Option<String>,
}

pub struct AppDetailData {
    pub detail: AppDetail,
    pub processes: Vec<Process>,
    pub routes: Vec<Route>,
    pub services: Vec<ServiceBinding>,
}

pub async fn run_tui(client: &mut ApiClient) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let apps: Vec<App> = client.list_apps().await?;
    let services: Vec<ServiceInstance> = client.list_service_instances().await?;

    let mut state = AppState {
        apps,
        services,
        selected_index: 0,
        active_view: ActiveView::Apps,
        show_detail: None,
        loading: false,
        error: None,
    };

    let res = run_loop(&mut terminal, &mut state, client).await;

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    res
}

async fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    state: &mut AppState,
    client: &mut ApiClient,
) -> Result<()> {
    loop {
        terminal.draw(|f| ui(f, state))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            state.error = None;

            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => {
                    if state.show_detail.is_some() {
                        state.show_detail = None;
                    } else {
                        return Ok(());
                    }
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if state.show_detail.is_none() {
                        let len = match state.active_view {
                            ActiveView::Apps => state.apps.len(),
                            ActiveView::Services => state.services.len(),
                        };
                        if state.selected_index > 0 {
                            state.selected_index -= 1;
                        } else if len > 0 {
                            state.selected_index = len - 1;
                        }
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if state.show_detail.is_none() {
                        let len = match state.active_view {
                            ActiveView::Apps => state.apps.len(),
                            ActiveView::Services => state.services.len(),
                        };
                        if len > 0 && state.selected_index < len - 1 {
                            state.selected_index += 1;
                        } else {
                            state.selected_index = 0;
                        }
                    }
                }
                KeyCode::Enter => {
                    if let ActiveView::Apps = state.active_view {
                        if let Some(app) = state.apps.get(state.selected_index) {
                            state.loading = true;
                            match load_app_detail(client, &app.guid).await {
                                Ok(detail) => {
                                    state.show_detail = Some(detail);
                                }
                                Err(e) => {
                                    state.error = Some(format!("{}", e));
                                }
                            }
                            state.loading = false;
                        }
                    }
                }
                KeyCode::Char('a') => {
                    state.active_view = ActiveView::Apps;
                    state.selected_index = 0;
                }
                KeyCode::Char('s') => {
                    state.active_view = ActiveView::Services;
                    state.selected_index = 0;
                }
                KeyCode::Tab => {
                    state.active_view = match state.active_view {
                        ActiveView::Apps => ActiveView::Services,
                        ActiveView::Services => ActiveView::Apps,
                    };
                    state.selected_index = 0;
                }
                _ => {}
            }
        }
    }
}

fn ui(f: &mut Frame, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(f.area());

    let titles = vec!["Apps (a)", "Services (s)"];
    let selected_tab = match state.active_view {
        ActiveView::Apps => 0,
        ActiveView::Services => 1,
    };
    let tabs = Tabs::new(titles)
        .select(selected_tab)
        .block(Block::default().borders(Borders::ALL).title("BTP CLI"))
        .highlight_style(Style::default().fg(Color::Yellow))
        .divider(" ");
    f.render_widget(tabs, chunks[0]);

    let help_text = Span::styled(
        "↑↓: Navigate  Enter: Details  Tab: Switch  Esc: Back  q: Quit",
        Style::default().fg(Color::DarkGray),
    );
    let help = Paragraph::new(help_text);
    f.render_widget(help, chunks[0]);

    if let Some(error) = &state.error {
        let error_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(2), Constraint::Min(0)])
            .split(chunks[1]);
        let error_p = Paragraph::new(error.as_str())
            .style(Style::default().fg(Color::Red));
        f.render_widget(error_p, error_chunks[0]);
        match state.active_view {
            ActiveView::Apps => app_list::render(f, error_chunks[1], state),
            ActiveView::Services => service_list::render(f, error_chunks[1], state),
        }
    } else if state.loading {
        let loading_p = Paragraph::new("Loading...")
            .style(Style::default().fg(Color::Yellow));
        f.render_widget(loading_p, chunks[1]);
    } else if let Some(detail) = &state.show_detail {
        app_detail::render(f, chunks[1], detail);
    } else {
        match state.active_view {
            ActiveView::Apps => app_list::render(f, chunks[1], state),
            ActiveView::Services => service_list::render(f, chunks[1], state),
        }
    }
}

async fn load_app_detail(
    client: &mut ApiClient,
    guid: &str,
) -> Result<AppDetailData> {
    let detail = client.get_app(guid).await?;
    let processes = client.get_app_processes(guid).await?;
    let routes = client.list_app_routes(guid).await?;
    let services = client.list_service_bindings(guid).await?;

    Ok(AppDetailData {
        detail,
        processes,
        routes,
        services,
    })
}
