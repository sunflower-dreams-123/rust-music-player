pub mod handler;
pub mod state;

use crate::app::handler::transition;

use crate::app::state::AppState;
use crate::command::Command;
use crate::events::Event;
use crate::model::library::Library;
use crate::player::Player;

pub struct App {
    state: AppState,
    player: Player,
    library: Library,
}

impl App {
    pub fn new(library: Library) -> Self {
        Self {
            state: AppState::default(),
            library,
            player: Player::default(),
        }
    }
    pub fn handle(&mut self, event: Event) {
        let commands = transition(&mut self.state, event);
        for cmd in commands {
            self.execute(cmd);
        }
    }
    fn execute(&mut self, cmd: Command) {
        match cmd {
            Command::PlaySong(id) => {
                if let Some(song) = self.library.get_song(id) {
                    let _ = self.player.play(song);
                }
            }

            Command::Stop => {
                self.player.stop();
            }
            Command::Seek(id, timestamp) => {
                if let Some(song) = self.library.get_song(id) {
                    let _ = self.player.seek(song, &timestamp);
                }
            }
        }
    }
}
