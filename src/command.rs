use crate::model::library::SongId;
use std::path::PathBuf;

#[derive(Debug)]
pub enum Command {
    PlaySong(SongId),
    Pause,
    Resume,
    Stop,
    Seek(SongId, u32),
    ScanDirectory(PathBuf),
    QueueLibrary,
}
