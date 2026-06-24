use crate::app::state::AppState;
use crate::command::Event;
use crate::player::Player;

pub struct App {
    state: AppState,
    player: Player,
}
impl Default for App {
    fn default() -> Self {
        Self {
            state: AppState::default(),
            player: Player::default(),
        }
    }
}
impl App {
    pub fn handle(&mut self, clic: Event) {
        match clic {
            Event::Play => self.play_current(),
            Event::Next => {
                self.state.queue.next();
                self.play_current();
            }
            Event::Prev => {
                self.queue.prev();
                self.play_current();
            }
            Event::Stop => self.player.stop(),
            Event::Add(song) => self.queue.add_to_queue(song),
        }
    }
    fn play_current(&mut self) {
        self.queue.start();

        if let Some(song) = self.queue.current() {
            let _ = self.player.play(song);
            println!("playing {}", song.path.to_str().unwrap());
        }
    }
}
