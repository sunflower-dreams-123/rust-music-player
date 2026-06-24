use crate::model::queue::Queue;
use crate::model::song::Song;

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
    current: Option<Song>,
    mode: PlaybackMode,
    speed: f32,
    volume: u8,
    paused: bool,
}
