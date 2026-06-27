use ratatui::{layout::Rect, widgets::Paragraph, Frame};

use crate::app::state::{AppState, InputMode};

pub fn draw(frame: &mut Frame, state: &AppState, area: Rect) {
    let text = match state.input_mode {
        InputMode::Command => format!(":{}", state.command_input),
        InputMode::Normal => String::new(),
    };

    frame.render_widget(Paragraph::new(text), area);
}
