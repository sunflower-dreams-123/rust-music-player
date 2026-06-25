use crate::model::song::{DbSongId, Song};
use crate::storage::database::Database;
use slotmap::{new_key_type, SlotMap};
use std::collections::HashMap;
use std::path::PathBuf;

new_key_type! { pub struct SongId;}

pub struct Library {
    songs: SlotMap<SongId, Song>,
    db_index: HashMap<DbSongId, SongId>,
    db: Database,
}

impl Library {
    pub fn testnew() -> Library {
        let songs = SlotMap::with_key();
        let db_index = HashMap::new();
        let db = Database::new(PathBuf::from(".")).unwrap();
        Library {
            songs,
            db_index,
            db,
        }
    }
    pub fn load_from_db(db: Database) -> rusqlite::Result<Self> {
        let mut songs = SlotMap::with_key();
        let mut db_index = HashMap::new();
        let rows = db.load_all()?;

        for row in rows {
            let db_id = DbSongId(row.id);

            let song = Song {
                db_id,
                path: PathBuf::from(row.path),
                title: row.title,
                artist: row.artist,
                duration: row.duration,
            };

            let runtime_id = songs.insert(song);
            db_index.insert(db_id, runtime_id);
        }

        Ok(Self {
            songs,
            db_index,
            db,
        })
    }
    fn song_count(&self) -> usize {
        self.songs.len()
    }
    fn find_song_query(&self, query: &str) -> Vec<&Song> {
        let query = query.to_lowercase();
        todo!("returning structs not names/ids of songs depends on use");
        self.songs
            .iter()
            .map(|(_, song)| song)
            .filter(|&song| song.path.to_str().unwrap().to_lowercase().contains(&query))
            .collect()
    }
    pub fn all_songs(&self) -> impl Iterator<Item = &Song> {
        todo!("returning song structs not names/ids of songs depends on use");
        self.songs.iter().map(|(_, song)| song)
    }
    pub fn find_by_title<'a>(&'a self, search: &'a str) -> impl Iterator<Item = &Song> + 'a {
        todo!("returning song structs not names/ids of songs depends on use");
        self.songs
            .iter()
            .map(|(_, song)| song)
            .filter(move |s| s.title.contains(search))
    }
    pub fn get_song(&self, id: SongId) -> Option<&Song> {
        self.songs.get(id)
    }
    pub fn get_by_db_id(&self, id: DbSongId) -> Option<&Song> {
        self.db_index
            .get(&id)
            .and_then(|runtime_id| self.songs.get(*runtime_id))
    }
    pub fn scan_directory(&mut self, dirpath: &PathBuf) -> Result<(), LibraryError> {
        for file in std::fs::read_dir(dirpath)? {
            let path = file?.path();
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "opus" | "flac" | "mp3" | "m4a") {
                    self.add_song(Song::from_path(path))?;
                }
            }
        }
        Ok(())
    }

    pub fn add_song(&mut self, song: Song) -> rusqlite::Result<SongId> {
        let db_id = self.db.insert_song(
            song.path.to_string_lossy().to_string().as_ref(),
            &song.title,
            &song.artist,
            song.duration,
        )?;
        let runtime_id = self.songs.insert(song);
        self.db_index.insert(db_id, runtime_id);
        todo!("get rid of unwrap");
        Ok(runtime_id)
    }
}

#[derive(Debug)]
pub enum LibraryError {
    Io(std::io::Error),
    Db(rusqlite::Error),
}

impl From<std::io::Error> for LibraryError {
    fn from(e: std::io::Error) -> Self {
        LibraryError::Io(e)
    }
}

impl From<rusqlite::Error> for LibraryError {
    fn from(e: rusqlite::Error) -> Self {
        LibraryError::Db(e)
    }
}

//#[cfg(test)]
//mod tests {
//    use super::*;
//    use std::fs;
//    //Helper functions
//    fn songhelp(path: &str) -> Song {
//        Song::from_path(PathBuf::from(path))
//    }
//
//    fn make_test_library() -> Library {
//        let mut library = Library::testnew();
//
//        library.add_song(songhelp("song1.opus"));
//        library.add_song(songhelp("song2.opus"));
//        library.add_song(songhelp("song3.opus"));
//
//        library
//    }
//
//    // testing library/songs structures
//    #[test]
//    fn new_library_empty() {
//        let library = Library::testnew();
//        assert_eq!(library.song_count(), 0)
//    }
//    #[test]
//    fn adding_song_increases_count() {
//        let mut library = Library::testnew();
//        let song = library.add_song(songhelp("'Hold Me - XD Project.opus'"));
//        assert_eq!(library.song_count(), 1)
//    }
//    #[test]
//    fn find_by_title() {
//        let library = make_test_library();
//        let results = library.find_song_query("song1.opus");
//        assert_eq!(results[0].path.to_str().unwrap(), "song1.opus");
//    }
//    #[test]
//    fn find_multiple_songs() {
//        let mut library = Library::testnew();
//
//        library.add_song(songhelp("song1"));
//        library.add_song(songhelp("song2"));
//        library.add_song(songhelp("song1 - remix"));
//
//        let results = library.find_song_query("song1");
//
//        assert_eq!(results.len(), 2);
//
//        let paths: Vec<&str> = results.iter().map(|s| s.path.to_str().unwrap()).collect();
//
//        assert!(paths.contains(&"song1"));
//        assert!(paths.contains(&"song1 - remix"));
//
//        let empty = library.find_song_query("missing");
//        assert!(empty.is_empty());
//    }
//    #[test]
//    fn loading_files_from_directory() {
//        let dir = std::env::temp_dir().join("music_player_test");
//
//        let _ = fs::remove_dir_all(&dir);
//        fs::create_dir(&dir).unwrap();
//
//        fs::write(dir.join("song1.mp3"), "").unwrap();
//        fs::write(dir.join("song2.opus"), "").unwrap();
//        fs::write(dir.join("notes.txt"), "").unwrap();
//
//        let mut library = Library::testnew();
//        let _ = library.scan_directory(&dir);
//
//        assert_eq!(library.song_count(), 2);
//
//        let _ = library.scan_directory(&dir);
//        assert_eq!(library.song_count(), 2);
//
//        let _ = fs::remove_dir_all(&dir);
//    }
//    #[test]
//    fn library_return_all_songs_reference() {
//        let mut library = Library::testnew();
//        library.add_song(Song::from_path(PathBuf::from("song1")));
//        library.add_song(Song::from_path(PathBuf::from("song2")));
//        library.add_song(Song::from_path(PathBuf::from("song1 - remix")));
//        let songs: Vec<&Song> = library.all_songs().collect();
//        assert_eq!(songs.len(), 3);
//
//        //panic!()
//    }
//}
