use std::collections::VecDeque;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command};

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Song {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub duration: i32,
}

impl Song {
    pub fn from_path(path: PathBuf) -> Self {
        Self {
            path,
            title: String::new(),
            artist: String::new(),
            duration: 0,
        }
    }
    fn display_title(&self) -> String {
        format! {"{} - {} [{}s]",self.artist,self.title,self.duration}
    }
}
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

#[derive(Default)]
pub struct Queue {
    played: Vec<Song>,
    current: Option<Song>,
    unplayed: VecDeque<Song>,
}

impl Queue {
    pub fn add_to_queue(&mut self, song: Song) {
        self.unplayed.push_back(song);
    }
    fn start(&mut self) {
        if self.current.is_none() && !self.unplayed.is_empty() {
            self.current = self.unplayed.pop_front();
        }
    }
    fn next(&mut self) {
        if let Some(currentsong) = self.current.take() {
            self.played.push(currentsong);
        }
        self.current = self.unplayed.pop_front();
    }
    fn prev(&mut self) {
        if self.played.is_empty() {
            return;
        }
        if let Some(currentsong) = self.current.take() {
            self.unplayed.push_front(currentsong);
        }
        if !self.played.is_empty() {
            self.current = self.played.pop();
        }
    }
    pub fn current(&self) -> Option<&Song> {
        self.current.as_ref()
    }
    pub fn upcoming_songs(&self) -> impl Iterator<Item = &Song> {
        self.unplayed.iter()
    }
    pub fn played_songs(&self) -> impl Iterator<Item = &Song> {
        self.played.iter()
    }
    pub fn peek_prev_song(&self) -> Option<&Song> {
        self.played.last()
    }
    fn peek_next_song(&self) -> Option<&Song> {
        self.unplayed.front()
    }
}
#[derive(Default)]
pub struct Player {
    current_process: Option<Child>,
}
impl Player {
    fn play(&mut self, song: &Song) -> std::io::Result<()> {
        self.stop();
        let child = Command::new("ffplay")
            .args([
                "-nodisp",
                "-autoexit",
                "-loglevel",
                "warning",
                song.path.to_str().unwrap(),
            ])
            .spawn()?;
        self.current_process = Some(child);
        Ok(())
    }
    fn stop(&mut self) {
        if let Some(child) = self.current_process.as_mut() {
            let _ = child.kill();
        }
        self.current_process = None
    }
    fn currently_playing(&self) -> bool {
        self.current_process.is_some()
    }
}

pub enum Event {
    Play,
    Next,
    Prev,
    Stop,
    Add(Song),
}

pub fn parse_command(input: &str) -> Option<Event> {
    let mut parts = input.split_whitespace();
    match parts.next()? {
        "play" => Some(Event::Play),
        "next" => Some(Event::Next),
        "prev" => Some(Event::Prev),
        "stop" => Some(Event::Stop),
        "add" => {
            let path = parts.next()?;
            Some(Event::Add(Song::from_path(PathBuf::from(path))))
        }
        _ => None,
    }
}

enum PlaybackMode {
    Looping,
    LoopingOne,
    Default,
}

struct AppState {
    queue: Queue,
    current: Option<Song>,
    mode: PlaybackMode,
}

#[derive(Default)]
pub struct App {
    state: AppState,
    player: Player,

    // playback states
    speed: f32,
    volume: u8,
    paused: bool,
}

impl App {
    pub fn new(library: Library, queue: Queue) -> Self {
        Self {
            library,
            queue,
            player: Player::default(),
            looping: false,
            loop_one: false,
            speed: 1.0,
            volume: 100,
            paused: false,
        }
    }

    pub fn handle(&mut self, clic: Event) {
        match clic {
            Event::Play => self.play_current(),
            Event::Next => {
                self.queue.next();
                self.play_current();
            }
            Event::Prev => {
                self.queue.prev();
                self.play_current();
            }
            Event::Stop => self.player.stop(),
            Event::Add(song) => self.queue.add_to_queue(song),
        }
    }
    fn play_current(&mut self) {
        self.queue.start();

        if let Some(song) = self.queue.current() {
            let _ = self.player.play(song);
            println!("playing {}", song.path.to_str().unwrap());
        }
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
    fn single_song() {
        let song = songhelp("'Hold Me - XD Project.opus'");
        assert_eq!(song.path.to_str().unwrap(), "'Hold Me - XD Project.opus'");
    }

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

    //testing queue structure
    #[test]
    fn new_queue_empty() {
        let queue = Queue::default();
        assert!(queue.unplayed.is_empty());
        assert_eq!(queue.current, None);
        assert!(queue.played.is_empty());
    }
    #[test]
    fn queue_single_song() {
        let mut queue = Queue::default();
        let song = songhelp("song1");
        queue.add_to_queue(song.clone());
        assert_eq!(queue.unplayed[0], song);
        assert_eq!(queue.current, None);
        assert!(queue.played.is_empty());
    }
    #[test]
    fn play_set_first_current() {
        let mut queue = Queue::default();
        let song = songhelp("song1");
        queue.add_to_queue(song.clone());
        queue.start();
        assert!(queue.unplayed.is_empty());
        assert_eq!(queue.current.unwrap(), song);
        assert!(queue.played.is_empty());
    }
    #[test]
    fn play_empty_queue_does_nothing() {
        let mut queue = Queue::default();

        queue.start();

        assert!(queue.current().is_none());
    }
    #[test]
    fn next_until_end() {
        let mut queue = Queue::default();
        let song1 = songhelp("song1");
        let song2 = songhelp("song2");
        let song3 = songhelp("song3");
        queue.add_to_queue(song1);
        queue.add_to_queue(song2);
        queue.add_to_queue(song3);
        queue.start();
        queue.next();
        queue.next();
        queue.next();
        assert!(queue.unplayed.is_empty());
        assert!(queue.current.is_none());
        assert_eq!(queue.played.len(), 3);
    }
    #[test]
    fn prev_moves_songs_back() {
        let mut queue = Queue::default();
        let song1 = songhelp("song1");
        let song2 = songhelp("song2");
        let song3 = songhelp("song3");
        queue.add_to_queue(song1);
        queue.add_to_queue(song2);
        queue.add_to_queue(song3);
        queue.start();
        queue.next();
        queue.prev();
        assert_eq!(queue.unplayed.len(), 2);
        assert!(queue.current.is_some());
        assert_eq!(queue.played.len(), 0);
    }
    #[test]
    fn prev_on_first_song() {
        let mut queue = Queue::default();
        let song = songhelp("song");
        queue.add_to_queue(song);
        queue.prev();
        queue.start();
        queue.prev();
    }
    #[test]
    fn queue_peek_methods() {
        let mut queue = Queue::default();
        let song1 = songhelp("song1.mp3");
        let song2 = songhelp("song2.mp3");
        queue.add_to_queue(song1.clone());
        queue.add_to_queue(song2.clone());

        queue.start();

        assert_eq!(queue.current().unwrap().path, PathBuf::from("song1.mp3"));
        assert_eq!(
            queue.peek_next_song().unwrap().path,
            PathBuf::from("song2.mp3")
        );
        assert!(queue.peek_prev_song().is_none());

        queue.next();

        assert_eq!(
            queue.peek_prev_song().unwrap().path,
            PathBuf::from("song1.mp3")
        );
    }

    // testing player
    #[test]
    fn play_starts_process() {
        let mut player = Player {
            current_process: None,
        };
        let song = songhelp("song");

        let result = player.play(&song);

        assert!(result.is_ok());
        assert!(player.current_process.is_some());
    }
    #[test]
    fn stop_kills_process() {
        let mut player = Player {
            current_process: None,
        };
        let song = songhelp("song");

        let _ = player.play(&song);
        player.stop();

        assert!(player.current_process.is_none());
    }
}
