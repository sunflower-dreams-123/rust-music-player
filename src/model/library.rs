use crate::model::song::Song;
use slotmap::{new_key_type, SlotMap};
use std::collections::HashMap;
use std::path::PathBuf;

new_key_type! { pub struct SongId;}

#[derive(Default)]
pub struct Library {
    pub songs: SlotMap<SongId, Song>,
}
impl Library {
    fn song_count(&self) -> usize {
        self.songs.len()
    }
    pub fn song_ids(&self) -> impl Iterator<Item = SongId> {
        self.songs.keys()
    }
    pub fn find_by_title(&self, search: &str) -> Vec<SongId> {
        let query = search.to_lowercase();
        self.songs
            .iter()
            .filter(|(_, song)| song.title.to_lowercase().contains(&query))
            .map(|(id, _)| id)
            .collect()
    }
    pub fn get_song(&self, id: SongId) -> Option<&Song> {
        self.songs.get(id)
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
