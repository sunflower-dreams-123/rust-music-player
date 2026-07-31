use crossterm::event::{KeyCode, KeyEvent};

use crate::app::state::{
    ActiveTab, AppState, InputMode,
    PlaybackMode::{Looping, LoopingOne},
};
use crate::command::Command;
use crate::events::{parse_command, Event};

pub fn transition(state: &mut AppState, event: Event) -> Vec<Command> {
    match event {
        Event::PlayPause => {
            if state.paused {
                state.paused = false;
                vec![Command::Resume]
            } else if state.stopped {
                vec![]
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
            state.stopped = true;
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
        Event::SongEnded => {
            let mut commands = vec![];
            if let Some(id) = state.queue.current() {
                state.library.increment_played(id);
                commands.push(Command::IncrementPlayed(id));
            }

            if state.mode != LoopingOne {
                state.queue.next();
                if state.queue.current().is_none()
                    && state.queue.peek_next_song().is_none()
                    && state.mode == Looping
                {
                    state.queue.reset();
                }
            }
            commands.extend(play_current_song(state));
            commands
        }
        Event::SeekForward => {
            if !state.stopped {
                vec![Command::Seek(10.0)]
            } else {
                vec![]
            }
        }
        Event::SeekBackward => {
            if !state.stopped {
                vec![Command::Seek(-10.0)]
            } else {
                vec![]
            }
        }
        Event::ChangeVolume(volume) => {
            state.volume = volume as f32;
            vec![Command::ChangeVolume(volume)]
        }
        Event::ChangeMode => {
            state.mode.next();
            vec![]
        }
        Event::ChangeSpeed(speed) => {
            state.speed = speed as f32;
            vec![Command::ChangeSpeed(speed)]
        }
        Event::ChangeRating(rating) => {
            if let Some(id) = state.queue.current() {
                state.library.rate_song(id, rating);
                vec![Command::ChangeRating(id, rating)]
            } else {
                vec![]
            }
        }
        Event::Confirm(pending) => {
            state.input_mode = InputMode::Confirm(pending);
            vec![]
        }
        Event::Shuffle => {
            state.queue.shuffle();
            vec![]
        }
        Event::LibraryUp => {
            state.library_selected = state.library_selected.saturating_sub(1);
            vec![]
        }
        Event::LibraryDown => {
            let max = state.library.songs.len().saturating_sub(1);
            state.library_selected = (state.library_selected + 1).min(max);
            vec![]
        }
        Event::SearchUpdate => {
            update_library_visible(state);
            state.library_selected = 0;
            vec![]
        }
        Event::PlaySelected => {
            let mut commands = vec![];
            if let Some(id) = state.library_visible.get(state.library_selected) {
                state.queue.play_next(*id);
                state.queue.next();
                state.search_input.clear();
                if state.paused {
                    state.paused = false;
                    commands.push(Command::Resume);
                }
                commands.extend(play_current_song(state));
            }
            commands
        }
        Event::ClearQueue => {
            state.queue.clear();
            vec![Command::Stop]
        }
        Event::AddToPlaylist(name) => {
            vec![]
        }
        Event::RemoveFromPlaylist(name) => {
            vec![]
        }
        Event::QueuePlaylist(name) => {
            vec![]
        }
        Event::NewPlaylist(_) | Event::DeletePlaylist(_) => todo!(),
    }
}

fn play_current_song(state: &mut AppState) -> Vec<Command> {
    match state.queue.current() {
        Some(id) => {
            state.paused = false;
            state.stopped = false;
            vec![Command::PlaySong(id)]
        }
        None => {
            state.paused = false;
            state.stopped = true;
            vec![Command::Stop]
        }
    }
}

pub fn update_library_visible(state: &mut AppState) {
    state.library_visible = if state.search_input.is_empty() {
        state.library.song_ids().collect()
    } else {
        state.library.find_fuzzy(&state.search_input)
    };
}

pub fn handle_key(state: &mut AppState, key: KeyEvent) -> Option<Event> {
    match &state.input_mode {
        InputMode::Normal => match key.code {
            KeyCode::Char(' ') => Some(Event::PlayPause),
            KeyCode::Char('s') => Some(Event::Stop),
            KeyCode::Char('n') | KeyCode::Right => Some(Event::Next),
            KeyCode::Char('p') | KeyCode::Left => Some(Event::Prev),
            KeyCode::Char('x') => Some(Event::SeekForward),
            KeyCode::Char('z') => Some(Event::SeekBackward),
            KeyCode::Char('l') => Some(Event::ChangeMode),
            KeyCode::Char(':') => {
                state.input_mode = InputMode::Command;
                state.command_input.clear();
                None
            }
            KeyCode::Char('/') => {
                state.active_tab = ActiveTab::Library;
                state.input_mode = InputMode::Search;
                state.search_input.clear();
                None
            }
            KeyCode::Tab => {
                state.active_tab = match state.active_tab {
                    ActiveTab::Queue => ActiveTab::Library,
                    ActiveTab::Library => ActiveTab::Queue,
                };
                None
            }
            KeyCode::Esc => {
                state.search_input.clear();
                Some(Event::SearchUpdate)
            }
            KeyCode::Up => Some(Event::LibraryUp),
            KeyCode::Down => Some(Event::LibraryDown),
            KeyCode::Enter => match state.active_tab {
                ActiveTab::Library => Some(Event::PlaySelected),
                ActiveTab::Queue => None,
            },
            KeyCode::Char('q') => Some(Event::Confirm(Box::new(Event::Quit))),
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
        InputMode::Confirm(pending) => match key.code {
            KeyCode::Char('y') => {
                let event = *pending.clone();
                state.input_mode = InputMode::Normal;
                Some(event)
            }
            KeyCode::Char('n') | KeyCode::Esc => {
                state.input_mode = InputMode::Normal;
                state.feedback = Some(("Cancelled.".into(), std::time::Instant::now()));
                None
            }
            _ => None,
        },
        InputMode::Search => match key.code {
            KeyCode::Esc => {
                state.active_tab = ActiveTab::Queue;
                state.input_mode = InputMode::Normal;
                state.search_input.clear();
                Some(Event::SearchUpdate)
            }
            KeyCode::Enter => {
                state.input_mode = InputMode::Normal;
                None
            }
            KeyCode::Backspace => {
                state.search_input.pop();
                Some(Event::SearchUpdate)
            }
            KeyCode::Char(c) => {
                state.search_input.push(c);
                Some(Event::SearchUpdate)
            }
            KeyCode::Up => Some(Event::LibraryUp),
            KeyCode::Down => Some(Event::LibraryDown),
            _ => None,
        },
    }
}
