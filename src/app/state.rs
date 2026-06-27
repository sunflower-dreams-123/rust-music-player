use crate::model::library::{Library, SongId};
use crate::model::queue::Queue;

#[derive(Default, PartialEq)]
pub enum InputMode {
    #[default]
    Normal,
    Command,
}
#[derive(Default)]
pub enum PlaybackMode {
    Looping,
    LoopingOne,
    #[default]
    Default,
}
#[derive(Default, PartialEq)]
pub enum ActiveTab {
    #[default]
    Queue,
    Library,
    //Playlists,
    //Playlist(&str),
}

pub struct AppState {
    pub library: Library,
    pub queue: Queue,
    // pub current: Option<SongId>,
    pub mode: PlaybackMode,
    pub speed: f32,
    pub volume: f32,
    pub paused: bool,
    pub input_mode: InputMode,
    pub command_input: String,
    pub should_quit: bool,
    pub active_tab: ActiveTab,
    pub playback_position: f64, // 0-1
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            volume: 80.0,
            playback_position: 0.0,
            paused: false,
            should_quit: false,
            input_mode: InputMode::default(),
            command_input: String::new(),
            active_tab: ActiveTab::default(),
            library: Library::default(),
            queue: Queue::default(),
            mode: PlaybackMode::default(),
            speed: 1.0,
        }
    }
}
