use crate::model::library::Library;
use crate::model::queue::Queue;

#[derive(Default, PartialEq)]
pub enum InputMode {
    #[default]
    Normal,
    Command,
}
#[derive(Default, PartialEq)]
pub enum PlaybackMode {
    Looping,
    LoopingOne,
    #[default]
    Default,
}
impl PlaybackMode {
    pub fn next(&mut self) {
        *self = match self {
            PlaybackMode::Looping => PlaybackMode::LoopingOne,
            PlaybackMode::LoopingOne => PlaybackMode::Default,
            PlaybackMode::Default => PlaybackMode::Looping,
        }
    }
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
    pub mode: PlaybackMode,
    pub speed: f32,
    pub volume: f32,
    pub paused: bool,
    pub stopped: bool,
    pub input_mode: InputMode,
    pub command_input: String,
    pub should_quit: bool,
    pub active_tab: ActiveTab,
    pub playback_position: f64, // 0-1
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            volume: 50.0,
            playback_position: 0.0,
            paused: false,
            stopped: true,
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
