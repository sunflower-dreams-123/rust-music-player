use crossterm::event::{KeyCode, KeyEvent};

use crate::app::state::{ActiveTab, AppState, InputMode};
use crate::command::Command;
use crate::events::{parse_command, Event};

pub fn transition(state: &mut AppState, event: Event) -> Vec<Command> {
    match event {
        Event::PlayPause => {
            if state.paused {
                state.paused = false;
                vec![Command::Resume]
            } else if state.queue.current().is_some() {
                state.paused = true;
                vec![Command::Pause]
            } else {
                state.queue.next();
                play_current_song(state)
            }
        }
        Event::Next => {
            state.queue.next();
            play_current_song(state)
        }
        Event::Prev => {
            state.queue.prev();
            play_current_song(state)
        }
        Event::Stop => {
            state.paused = false;
            vec![Command::Stop]
        }
        Event::Add(dir) => {
            vec![Command::ScanDirectory(dir)]
        }
        Event::QueueLibrary => {
            vec![Command::QueueLibrary]
        }
        Event::Quit => {
            state.should_quit = true;
            vec![Command::Stop]
        }
    }
}
fn play_current_song(state: &mut AppState) -> Vec<Command> {
    if let Some(id) = state.queue.current() {
        return vec![Command::PlaySong(id)];
    }
    vec![]
}

pub fn handle_key(state: &mut AppState, key: KeyEvent) -> Option<Event> {
    match state.input_mode {
        InputMode::Normal => match key.code {
            KeyCode::Char(' ') => Some(Event::PlayPause),
            KeyCode::Char('s') => Some(Event::Stop),
            KeyCode::Char('n') | KeyCode::Right => Some(Event::Next),
            KeyCode::Char('p') | KeyCode::Left => Some(Event::Prev),
            KeyCode::Char(':') => {
                state.input_mode = InputMode::Command;
                state.command_input.clear();
                None
            }
            KeyCode::Tab => {
                state.active_tab = match state.active_tab {
                    ActiveTab::Queue => ActiveTab::Library,
                    ActiveTab::Library => ActiveTab::Queue,
                };
                None
            }
            KeyCode::Char('q') => Some(Event::Quit),
            _ => None,
        },
        InputMode::Command => match key.code {
            KeyCode::Esc => {
                state.input_mode = InputMode::Normal;
                state.command_input.clear();
                None
            }
            KeyCode::Enter => {
                let cmd = state.command_input.drain(..).collect::<String>();
                state.input_mode = InputMode::Normal;
                parse_command(&cmd)
            }
            KeyCode::Backspace => {
                state.command_input.pop();
                None
            }
            KeyCode::Char(c) => {
                state.command_input.push(c);
                None
            }
            _ => None,
        },
    }
}
