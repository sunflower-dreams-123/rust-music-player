use ratatui::{layout::Rect, widgets::Paragraph, Frame};

use crate::{
    app::state::{AppState, InputMode},
    events::Event,
};

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let text = match &state.input_mode {
        InputMode::Command => format!(":{}", state.command_input),
        InputMode::Confirm(event) => match event.as_ref() {
            Event::ChangeRating(r) => {
                let title = state
                    .queue
                    .current()
                    .and_then(|id| state.library.get_song(id))
                    .map(|s| s.title.as_str())
                    .unwrap_or("unknown");
                match r {
                    Some(r) => format!("Rate '{}' {}/5? (y/n)", title, r),
                    None => format!("Clear rating for '{}'? (y/n)", title),
                }
            }
            _ => event.confirm_message(),
        },
        InputMode::Normal => {
            if let Some((msg, time)) = &state.feedback {
                if time.elapsed().as_secs() < 3 {
                    msg.clone()
                } else {
                    String::new()
                }
            } else {
                String::new()
            }
        }
        InputMode::Search => format!("/{}", state.search_input),
    };

    frame.render_widget(Paragraph::new(text), area);
}
