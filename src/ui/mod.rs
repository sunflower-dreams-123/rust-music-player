use crate::app::state::{ActiveTab, AppState};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};

mod commandline;
mod library;
mod queue;
mod statusbar;

pub fn draw(frame: &mut Frame, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // tab bar
            Constraint::Min(0),    // main content
            Constraint::Length(1), // statusbar
            Constraint::Length(1), // command line
        ])
        .split(frame.area());

    draw_tabs(frame, state, chunks[0]);

    match state.active_tab {
        ActiveTab::Queue => queue::draw(frame, state, chunks[1]),
        ActiveTab::Library => library::draw(frame, state, chunks[1]),
    }

    statusbar::draw(frame, state, chunks[2]);
    commandline::draw(frame, state, chunks[3]);
}

fn draw_tabs(frame: &mut Frame, state: &AppState, area: ratatui::layout::Rect) {
    use ratatui::style::{Modifier, Style};
    use ratatui::widgets::{Block, Tabs};

    let titles = vec!["Queue", "Library"];
    let selected = match state.active_tab {
        ActiveTab::Queue => 0,
        ActiveTab::Library => 1,
    };

    let tabs = Tabs::new(titles)
        .select(selected)
        .highlight_style(Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED));

    frame.render_widget(tabs, area);
}
