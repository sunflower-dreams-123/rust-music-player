pub mod handler;
pub mod state;
use thiserror::Error;

use rusqlite::Result;

use crate::app::handler::{transition, update_library_visible};

use crate::app::state::AppState;
use crate::command::Command;
use crate::events::Event;
use crate::player::Player;
use crate::storage::database::Database;
use std::path::PathBuf;

pub struct App {
    pub state: AppState,
    pub player: Player,
    db: Database,
}

impl App {
    pub fn new(db_path: &PathBuf) -> Result<Self, AppError> {
        let db = Database::new(db_path)?;
        let mut app = Self {
            state: AppState::default(),
            player: Player::new()?,
            db,
        };
        app.load_lib()?;
        app.player.set_volume(app.state.volume as f64)?;
        Ok(app)
    }
    pub fn handle(&mut self, event: Event) {
        let commands = transition(&mut self.state, event);
        for cmd in commands {
            if let Err(e) = self.execute(cmd) {
                log::error!("command failed: {e}");
            }
        }
    }
    pub fn load_lib(&mut self) -> rusqlite::Result<()> {
        let songs = self.db.load_all()?;
        for song in songs {
            self.state.library.songs.insert(song);
        }
        update_library_visible(&mut self.state);

        Ok(())
    }
    fn execute(&mut self, cmd: Command) -> Result<(), AppError> {
        match cmd {
            Command::PlaySong(id) => {
                if let Some(song) = self.state.library.get_song(id) {
                    self.player.play(&song.path)?;
                }
            }
            Command::Pause => self.player.pause(true)?,
            Command::Resume => self.player.pause(false)?,
            Command::Stop => self.player.stop()?,
            Command::Seek(delta) => {
                self.player.seek(delta)?;
            }
            Command::ChangeVolume(volume) => self.player.set_volume(volume)?,
            Command::ChangeSpeed(speed) => self.player.set_speed(speed)?,
            Command::ScanDirectory(path) => {
                self.db.scan_directory(&path, &mut self.state.library)?;
            }
            Command::QueueLibrary => {
                self.state.queue.add_lib_to_queue(&self.state.library);
            }
            Command::IncrementPlayed(songid) => {
                if let Some(song) = self.state.library.get_song(songid) {
                    self.db.increment_played(song.db_id)?;
                }
            }
            Command::ChangeRating(songid, rating) => {
                if let Some(song) = self.state.library.get_song(songid) {
                    self.db.change_rating(song.db_id, rating)?;
                }
            }
        }
        Ok(())
    }
    pub fn playback_position(&self) -> f64 {
        let pos = self.player.get_position().unwrap_or(0.0);
        if pos.is_finite() {
            pos
        } else {
            0.0
        }
    }
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("player error: {0}")]
    Player(#[from] libmpv2::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
