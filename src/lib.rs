use std::collections::VecDeque;
use std::error::Error;
use std::process::{Child, Command};

use rodio::queue;
use rodio::source::noise::white;

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Song {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub duration: i32,
}

impl Song {
    pub fn from_path(path: String) -> Self {
        Song {
            path,
            title: String::new(),
            artist: String::new(),
            duration: 0,
        }
    }
    pub fn build(args: &[String]) -> Result<Song, &'static str> {
        if args.len() < 4 {
            return Err("not enough argument");
        }
        let path = args[0].clone();
        let title = args[1].clone();
        let artist = args[2].clone();
        let duration = args[3].parse::<i32>().map_err(|_| "invalid duration")?;
        Ok(Song {
            path,
            title,
            artist,
            duration,
        })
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
            .filter(|&song| song.path.to_lowercase().contains(&query))
            .collect()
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
    fn peek_current(&self) -> Option<&Song> {
        self.current.as_ref()
    }
}
#[derive(Default)]
pub struct Player {
    current_process: Option<Child>,
}
impl Player {
    fn play(&mut self, path: &str) -> std::io::Result<()> {
        self.stop();
        let child = Command::new("ffplay")
            .arg("-nodisp")
            .arg("-autoexit")
            .arg(path)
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
    pub fn currently_playing(&self) -> bool {
        self.current_process.is_some()
    }
}
pub enum CliCom {
    Play,
    Next,
    Prev,
    Stop,
}
pub fn parse_command(input: &str) -> Option<CliCom> {
    match input {
        "play" => Some(CliCom::Play),
        "next" => Some(CliCom::Next),
        "prev" => Some(CliCom::Prev),
        "stop" => Some(CliCom::Stop),
        _ => None,
    }
}

#[derive(Default)]
pub struct App {
    pub queue: Queue,
    player: Player,
}

impl App {
    pub fn handle(&mut self, clic: CliCom) {
        match clic {
            CliCom::Play => self.play_current(),
            CliCom::Next => {
                self.queue.next();
                self.play_current();
            }
            CliCom::Prev => {
                self.queue.prev();
                self.play_current();
            }
            CliCom::Stop => self.player.stop(),
        }
    }
    fn play_current(&mut self) {
        if let Some(song) = self.queue.peek_current() {
            let _ = self.player.play(&song.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn songhelp(name: &str) -> Song {
        Song::from_path(name.to_string())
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
        let song1 = songhelp("song1");
        let song2 = songhelp("song2");
        let song3 = songhelp("song3");
        let mut library = Library::default();
        library.add_song(song1);
        library.add_song(song2);
        library.add_song(song3);
        library
    }
    #[test]
    fn single_song() {
        let args = song_args(
            "'Hold Me - XD Project.opus'",
            "Hold Me",
            "XD Project",
            "184",
        );
        let result = Song::build(&args);
        let song = result.unwrap();
        assert_eq!(song.path, "'Hold Me - XD Project.opus'");
        assert_eq!(song.duration, 184);
        assert!(song.title.contains("Hold Me"));
        assert!(song.artist.contains("XD Project"))
    }
    #[test]
    fn invalid_duration() {
        let args = song_args(
            "'Hold Me - XD Project.opus'",
            "Hold Me",
            "XD Project",
            "abc",
        );
        let result = Song::build(&args);

        assert!(result.is_err());
    }
    #[test]
    fn new_library_empty() {
        let library = Library::default();
        assert_eq!(library.songs.len(), 0)
    }
    #[test]
    fn adding_song_increases_count() {
        let mut library = Library::default();
        let args = song_args(
            "'Hold Me - XD Project.opus'",
            "Hold Me",
            "XD Project",
            "184",
        );
        let song = Song::build(&args).unwrap();
        library.add_song(song);
        assert_eq!(library.song_count(), 1)
    }
    #[test]
    fn find_by_title() {
        let library = make_test_library();
        let results = library.find_song_path("song1");
        assert_eq!(results[0].path, "song1");
    }
    #[test]
    fn find_multiple_songs() {
        let mut library = Library::default();
        library.add_song(Song::from_path("song1".to_string()));
        library.add_song(Song::from_path("song2".to_string()));
        library.add_song(Song::from_path("song1 - remix".to_string()));

        let results = library.find_song_path("song1");
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].path, "song1");
        assert_eq!(results[1].path, "song1 - remix");

        // test that no matches returns empty vec
        let empty = library.find_song_path("missing");
        assert!(empty.is_empty());
    }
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
        let song = Song::from_path("song1".to_string());
        queue.add_to_queue(song.clone());
        assert_eq!(queue.unplayed[0], song);
        assert_eq!(queue.current, None);
        assert!(queue.played.is_empty());
    }
    #[test]
    fn play_set_first_current() {
        let mut queue = Queue::default();
        let song = Song::from_path("song1".to_string());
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

        assert!(queue.peek_current().is_none());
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
        let song1 = Song::from_path("song1".to_string());
        queue.add_to_queue(song1);
        queue.prev();
        queue.start();
        queue.prev();
    }
    #[test]
    fn play_starts_process() {
        let mut player = Player {
            current_process: None,
        };

        let result = player.play("test.opus");

        assert!(result.is_ok());
        assert!(player.current_process.is_some());
    }
    #[test]
    fn stop_kills_process() {
        let mut player = Player {
            current_process: None,
        };

        let _ = player.play("test.mp3");
        player.stop();

        assert!(player.current_process.is_none());
    }
}
