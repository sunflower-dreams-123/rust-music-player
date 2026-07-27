use crate::model::library::SongId;

pub struct Playlist {
    pub db_id: i64,
    pub name: String,
    pub songs: Vec<SongId>,
}
