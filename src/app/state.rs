use crate::events::Event;
use crate::model::library::{Library, SongId};
use crate::model::queue::Queue;

#[derive(Default)]
pub enum InputMode {
    #[default]
    Normal,
    Command,
    Search,
    Confirm(Box<Event>),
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
    pub library_visible: Vec<SongId>,
    pub queue: Queue,
    pub mode: PlaybackMode,
    pub speed: f32,
    pub volume: f32,
    pub paused: bool,
    pub stopped: bool,
    pub input_mode: InputMode,
    pub command_input: String,
    pub search_input: String,
    pub feedback: Option<(String, std::time::Instant)>,
    pub should_quit: bool,
    pub active_tab: ActiveTab,
    pub library_selected: usize,
    pub playback_position: f64, // 0-1
    pub scrolling_text: usize,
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
            search_input: String::new(),
            library_visible: Vec::default(),
            feedback: None,
            active_tab: ActiveTab::default(),
            library_selected: usize::default(),
            scrolling_text: usize::default(),
            library: Library::default(),
            queue: Queue::default(),
            mode: PlaybackMode::default(),
            speed: 1.0,
        }
    }
}
