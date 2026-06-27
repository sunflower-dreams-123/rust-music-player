use crate::app::state::AppState;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};
pub fn drawdebug(frame: &mut Frame, state: &AppState, area: Rect) {
    let current = state.queue.current();
    let song = current.and_then(|id| state.library.get_song(id));

    let debug_text = format!(
        "current: {:?} | song: {} | vol: {} | pos: {:.2} | paused: {}",
        current,
        song.map(|s| s.title.as_str()).unwrap_or("none"),
        state.volume,
        state.playback_position,
        state.paused,
    );

    frame.render_widget(Paragraph::new(debug_text), area);
}

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let current = state.queue.current();
    let song = current.and_then(|id| state.library.get_song(id));

    let song_text = format!(
        "current: {:?} | song: {} | paused: {}",
        current,
        song.map(|s| s.title.as_str()).unwrap_or("none"),
        state.paused,
    );
    //let current = state.library.get_song(state.queue.current()).unwrap();
    //    let song_text = match current {
    //        Some(s) => format!(
    //            "{}  {} — {}",
    //            if state.paused { "||" } else { ">" },
    //            s.title,
    //            s.artist,
    //        ),
    //        None => "Stopped".to_string(),
    //    };
    let vol_text = format!("Vol: {}%", state.volume);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(40), // song info
            Constraint::Percentage(45), // progress gauge
            Constraint::Percentage(15), // volume text
        ])
        .split(area);

    frame.render_widget(Paragraph::new(song_text), chunks[0]);

    frame.render_widget(
        Gauge::default()
            .gauge_style(Style::default().fg(Color::Green))
            .ratio(state.playback_position),
        chunks[1],
    );

    frame.render_widget(
        Paragraph::new(vol_text).alignment(ratatui::layout::Alignment::Right),
        chunks[2],
    );
}
