use crate::app::state::AppState;
use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let mut items: Vec<ListItem> = Vec::new();

    // upcoming songs — current first, then rest below
    if let Some(id) = state.queue.current() {
        if let Some(song) = state.library.get_song(id) {
            items.push(
                ListItem::new(format!("▶  {}", song.title))
                    .style(Style::default().add_modifier(Modifier::BOLD)),
            );
        }
    }

    for id in state.queue.upcoming_songs() {
        if let Some(song) = state.library.get_song(*id) {
            items.push(ListItem::new(format!("   {}", song.title)));
        }
    }

    frame.render_widget(
        List::new(items).block(Block::default().borders(Borders::ALL).title("Queue")),
        area,
    );
}
