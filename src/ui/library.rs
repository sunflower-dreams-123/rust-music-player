use crate::app::state::AppState;
use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let items: Vec<ListItem> = state
        .library
        .song_ids()
        .filter_map(|id| state.library.get_song(id))
        .map(|song| ListItem::new(format!("{} — {}", song.title, song.artist)))
        .collect();

    frame.render_widget(
        List::new(items).block(Block::default().borders(Borders::ALL).title("Library")),
        area,
    );
}
