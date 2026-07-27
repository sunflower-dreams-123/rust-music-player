use crate::model::library::SongId;
use std::path::PathBuf;

#[derive(Debug)]
pub enum Command {
    PlaySong(SongId),
    Pause,
    Resume,
    Stop,
    Seek(f64),
    ChangeVolume(f64),
    ChangeSpeed(f64),
    ScanDirectory(PathBuf),
    QueueLibrary,
    IncrementPlayed(SongId),
    ChangeRating(SongId, Option<u8>),
}
