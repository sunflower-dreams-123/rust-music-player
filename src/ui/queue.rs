use crate::{app::state::AppState, model::song::Song};
use ratatui::{
    layout::{Alignment, Constraint, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Row, Table},
    Frame,
};
fn song_to_row<'a>(song: &'a Song, prefix: &'a str, style: Style) -> Row<'a> {
    Row::new(vec![
        format!("{}{}", prefix, song.title.clone()),
        song.artist.clone(),
        song.plays.to_string(),
        song.format_rating(),
        song.format_duration(),
    ])
    .style(style)
}
pub fn format_duration(duration: f64) -> String {
    let s = duration as u32;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let visible = area.height.saturating_sub(1) as usize; // header
    let window_played = 10; // songs to display
    let window_unplayed = 45; // songs to display

    let total_duration: f64 = state
        .queue
        .upcoming_songs()
        .filter_map(|id| state.library.get_song(*id))
        .map(|s| s.duration)
        .sum::<f64>();
    // TODO get this more efficient?
    let total_str = format!(
        "Queue - {} songs {}",
        state.queue.upcoming_songs().count(),
        format_duration(total_duration),
    );

    let mut rows: Vec<Row> = Vec::new();

    // played songs
    let played_rows: Vec<Row> = state
        .queue
        .played_songs_rev()
        .take(window_played)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .filter_map(|id| state.library.get_song(*id))
        .map(|song| song_to_row(song, "  ", Style::default().fg(Color::DarkGray)))
        .collect();

    rows.extend(played_rows);
    //current song
    if let Some(id) = state.queue.current() {
        if let Some(song) = state.library.get_song(id) {
            rows.push(song_to_row(
                song,
                "▶ ",
                Style::default()
                    .fg(Color::White)
                    //.bg(Color::Rgb(30, 60, 90))
                    .add_modifier(Modifier::BOLD),
            ));
        }
    }

    // unplayed songs
    let unplayed_rows: Vec<Row> = state
        .queue
        .upcoming_songs()
        .take(window_unplayed)
        .filter_map(|id| state.library.get_song(*id))
        .map(|song| song_to_row(song, "  ", Style::default()))
        .collect();
    rows.extend(unplayed_rows);

    // scroll logic
    let played_count = state.queue.played_songs().count();
    let quarter = visible / 4;
    let played_in_window = played_count.min(window_played);
    let offset = played_in_window.saturating_sub(quarter);
    let rows: Vec<Row> = rows.into_iter().skip(offset).collect();

    //let header = Row::new(vec!["Title", "Artist", "Plays", "Rating", "Time"])
    //    .style(Style::default().add_modifier(Modifier::UNDERLINED));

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
    //.header(header)
    .block(
        Block::default()
            .title(total_str)
            .title_alignment(Alignment::Right),
    );
    frame.render_widget(table, area);
}
