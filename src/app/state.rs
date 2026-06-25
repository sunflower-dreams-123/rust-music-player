use crate::model::library::SongId;
use crate::model::queue::Queue;

enum PlaybackMode {
    Looping,
    LoopingOne,
    Default,
}

impl Default for PlaybackMode {
    fn default() -> Self {
        PlaybackMode::Default
    }
}

#[derive(Default)]
pub struct AppState {
    pub queue: Queue,
    pub current: Option<SongId>,
    pub mode: PlaybackMode,
    pub speed: f32,
    pub volume: u8,
    pub paused: bool,
}
