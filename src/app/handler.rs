use crate::app::state::AppState;
use crate::command::Command;
use crate::events::Event;
use crate::model::library::Library;

pub fn transition(state: &mut AppState,library., event: Event) -> Vec<Command> {
    match event {
        Event::Play => {
            state.queue.start();
            if let Some(id) = state.queue.current() {
                state.current = Some(*id);
                return vec![Command::PlaySong(*id)];
            }
            vec![]
        }
        Event::Next => {
            state.queue.next();
            if let Some(id) = state.queue.current() {
                state.current = Some(*id);
                return vec![Command::PlaySong(*id)];
            }
            vec![]
        }
        Event::Prev => {
            state.queue.prev();
            if let Some(id) = state.queue.current() {
                state.current = Some(*id);
                return vec![Command::PlaySong(*id)];
            }
            vec![]
        }
        Event::Stop => {
            state.current = None;
            vec![Command::Stop]
        }
        Event::Add(dir) => {
            state.library.scan_directory(dir);
            vec![]
        }
    }
}
