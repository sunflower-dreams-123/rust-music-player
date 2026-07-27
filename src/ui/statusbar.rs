use crate::app::state::AppState;
use crate::app::state::PlaybackMode;
use crate::ui::scroll_text;
use ratatui::{
    layout::Alignment,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::Paragraph,
    Frame,
};

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(area);

    let current_song = state
        .queue
        .current()
        .and_then(|id| state.library.get_song(id));

    //progress bar
    let elapsed = state.playback_position * current_song.map(|s| s.duration as f64).unwrap_or(0.0);
    let total = current_song.map(|s| s.duration as f64).unwrap_or(0.0);
    let ratio = elapsed / total;
    let width = area.width as f64;
    let filled = (width * ratio) as usize;
    let empty = area.width as usize - filled;

    let bar = format!("{}{}", "▃".repeat(filled), ".".repeat(empty));
    frame.render_widget(
        Paragraph::new(bar).style(Style::default().fg(Color::DarkGray)),
        chunks[0],
    );

    // info bar
    let info_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(20),    // song info
            Constraint::Length(30), // duration/volume text
        ])
        .split(chunks[1]);

    let song_text = match current_song {
        Some(s) => {
            let full = format!(
                "  {} {} — {}",
                if state.paused { "||" } else { "▶ " },
                s.title,
                s.artist,
            );
            let available = info_chunks[0].width as usize;
            if full.len() > available {
                format!(
                    "  {} {}",
                    if state.paused { "||" } else { "▶ " },
                    scroll_text(
                        &format!("{} - {}", s.title, s.artist),
                        available.saturating_sub(6),
                        state.scrolling_text,
                    )
                )
            } else {
                full
            }
        }
        None => "Stopped".to_string(),
    };

    //time/volume
    let vol_text = format!(
        "[{}] x{} {}:{:02}/{}:{:02} [{}%]",
        match state.mode {
            PlaybackMode::Looping => "↻",
            PlaybackMode::LoopingOne => "1",
            PlaybackMode::Default => "-",
        },
        state.speed,
        elapsed as u32 / 60,
        elapsed as u32 % 60,
        total as u32 / 60,
        total as u32 % 60,
        state.volume
    );

    frame.render_widget(Paragraph::new(song_text), info_chunks[0]);

    frame.render_widget(
        Paragraph::new(vol_text).alignment(Alignment::Right),
        info_chunks[1],
    );
}
