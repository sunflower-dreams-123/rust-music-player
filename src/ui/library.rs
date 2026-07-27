use super::queue::format_duration;
use crate::{app::state::AppState, model::song::Song};
use ratatui::{
    layout::{Alignment, Constraint, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Row, Table},
    Frame,
};

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let selected = state.library_selected;
    let songs: Vec<&Song> = state
        .library_visible
        .iter()
        .filter_map(|id| state.library.get_song(*id))
        .collect();
    let total = songs.len();

    //
    let visible = area.height.saturating_sub(1) as usize; // header
    let half = visible / 2;
    let offset = selected.saturating_sub(half);

    let rows: Vec<Row> = songs
        .iter()
        .enumerate()
        .skip(offset)
        .take(visible)
        .map(|(i, song)| {
            let is_selected = i == selected;
            let style = if is_selected {
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            let prefix = if is_selected { "▶ " } else { "  " };
            Row::new(vec![
                format!("{}{}", prefix, song.title),
                song.artist.clone(),
                song.plays.to_string(),
                song.format_rating(),
                format_duration(song.duration),
            ])
            .style(style)
        })
        .collect();

    let title = format!("Library - {} songs", total);

    let table = Table::new(
        rows,
        [
            Constraint::Min(20),   //title
            Constraint::Min(10),   //artist
            Constraint::Length(6), //plays
            Constraint::Length(7), //rating
            Constraint::Length(5), //duartion
        ],
    )
    .block(
        Block::default()
            .title(title)
            .title_alignment(Alignment::Right),
    );

    frame.render_widget(table, area);
}
