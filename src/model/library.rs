use crate::model::song::Song;
use std::fs;
use std::path::PathBuf;

#[derive(Default)]
pub struct Library {
    songs: Vec<Song>,
}

impl Library {
    fn add_song(&mut self, song: Song) {
        self.songs.push(song)
    }
    fn song_count(&self) -> usize {
        self.songs.len()
    }
    fn find_song_path(&self, query: &str) -> Vec<&Song> {
        let query = query.to_lowercase();
        self.songs
            .iter()
            .filter(|&song| song.path.to_str().unwrap().to_lowercase().contains(&query))
            .collect()
    }
    fn scan_directory(&mut self, dirpath: &PathBuf) -> Result<(), std::io::Error> {
        for file in std::fs::read_dir(dirpath)? {
            let path = file?.path();
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "opus" | "flac" | "mp3" | "m4a") {
                    self.add_song(Song::from_path(path));
                }
            }
        }
        Ok(())
    }
    pub fn all_songs(&self) -> impl Iterator<Item = &Song> {
        self.songs.iter()
    }
    pub fn find_by_title<'a>(&'a self, search: &'a str) -> impl Iterator<Item = &Song> + 'a {
        self.songs.iter().filter(move |s| s.title.contains(search))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //Helper functions
    fn songhelp(path: &str) -> Song {
        Song::from_path(PathBuf::from(path))
    }
    fn song_args(path: &str, title: &str, artist: &str, duration: &str) -> Vec<String> {
        vec![
            path.to_string(),
            title.to_string(),
            artist.to_string(),
            duration.to_string(),
        ]
    }
    fn make_test_library() -> Library {
        let song1 = songhelp("song1.opus");
        let song2 = songhelp("song2.opus");
        let song3 = songhelp("song3.opus");
        let mut library = Library::default();
        library.add_song(song1);
        library.add_song(song2);
        library.add_song(song3);
        library
    }

    // testing library/songs structures
    #[test]
    fn new_library_empty() {
        let library = Library::default();
        assert_eq!(library.songs.len(), 0)
    }
    #[test]
    fn adding_song_increases_count() {
        let mut library = Library::default();
        let song = songhelp("'Hold Me - XD Project.opus'");
        library.add_song(song);
        assert_eq!(library.song_count(), 1)
    }
    #[test]
    fn find_by_title() {
        let library = make_test_library();
        let results = library.find_song_path("song1.opus");
        assert_eq!(results[0].path.to_str().unwrap(), "song1.opus");
    }
    #[test]
    fn find_multiple_songs() {
        let mut library = Library::default();
        library.add_song(Song::from_path(PathBuf::from("song1")));
        library.add_song(Song::from_path(PathBuf::from("song2")));
        library.add_song(Song::from_path(PathBuf::from("song1 - remix")));

        let results = library.find_song_path("song1");
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].path.to_str().unwrap(), "song1");
        assert_eq!(results[1].path.to_str().unwrap(), "song1 - remix");

        let empty = library.find_song_path("missing");
        assert!(empty.is_empty());
    }
    #[test]
    fn loading_files_from_directory() {
        let dir = std::env::temp_dir().join("music_player_test");

        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();

        fs::write(dir.join("song1.mp3"), "").unwrap();
        fs::write(dir.join("song2.opus"), "").unwrap();
        fs::write(dir.join("notes.txt"), "").unwrap();

        let mut library = Library::default();
        let _ = library.scan_directory(&dir);

        assert_eq!(library.song_count(), 2);

        let _ = library.scan_directory(&dir);
        assert_eq!(library.song_count(), 4);

        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn library_return_all_songs_reference() {
        let mut library = Library::default();
        library.add_song(Song::from_path(PathBuf::from("song1")));
        library.add_song(Song::from_path(PathBuf::from("song2")));
        library.add_song(Song::from_path(PathBuf::from("song1 - remix")));
        let songs = library.all_songs();
        assert_eq!(songs.collect::<Vec<&Song>>().len(), 3);

        //panic!()
    }
}
