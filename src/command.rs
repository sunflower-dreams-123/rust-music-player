use crate::model::library::SongId;

#[derive(Debug)]
pub enum Command {
    PlaySong(SongId),
    Stop,
    Seek(SongId, u32),
}
