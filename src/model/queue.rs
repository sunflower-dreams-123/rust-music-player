use crate::model::library::SongId;
use crate::model::song::Song;
use std::collections::VecDeque;

#[derive(Default)]
pub struct Queue {
    played: Vec<SongId>,
    current: Option<SongId>,
    unplayed: VecDeque<SongId>,
}

impl Queue {
    pub fn add_to_queue(&mut self, song: SongId) {
        self.unplayed.push_back(song);
    }
    pub fn start(&mut self) {
        if self.current.is_none() && !self.unplayed.is_empty() {
            self.current = self.unplayed.pop_front();
        }
    }
    pub fn next(&mut self) {
        if let Some(currentsong) = self.current.take() {
            self.played.push(currentsong);
        }
        self.current = self.unplayed.pop_front();
    }
    pub fn prev(&mut self) {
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
    pub fn current(&self) -> Option<&SongId> {
        self.current.as_ref()
    }
    pub fn upcoming_songs(&self) -> impl Iterator<Item = &SongId> {
        self.unplayed.iter()
    }
    pub fn played_songs(&self) -> impl Iterator<Item = &SongId> {
        self.played.iter()
    }
    pub fn peek_prev_song(&self) -> Option<&SongId> {
        self.played.last()
    }
    fn peek_next_song(&self) -> Option<&SongId> {
        self.unplayed.front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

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

    //testing queue structure
    #[test]
    fn new_queue_empty() {
        let queue = Queue::default();
        assert!(queue.unplayed.is_empty());
        assert_eq!(queue.current, None);
        assert!(queue.played.is_empty());
    }
}
//    #[test]
//    fn queue_single_song() {
//        let mut queue = Queue::default();
//        let song = songhelp("song1");
//        queue.add_to_queue(song.clone());
//        assert_eq!(queue.unplayed[0], song);
//        assert_eq!(queue.current, None);
//        assert!(queue.played.is_empty());
//    }
//    #[test]
//    fn play_set_first_current() {
//        let mut queue = Queue::default();
//        let song = songhelp("song1");
//        queue.add_to_queue(song.clone());
//        queue.start();
//        assert!(queue.unplayed.is_empty());
//        assert_eq!(queue.current.unwrap(), song);
//        assert!(queue.played.is_empty());
//    }
//    #[test]
//    fn play_empty_queue_does_nothing() {
//        let mut queue = Queue::default();
//
//        queue.start();
//
//        assert!(queue.current().is_none());
//    }
//    #[test]
//    fn next_until_end() {
//        let mut queue = Queue::default();
//        let song1 = songhelp("song1");
//        let song2 = songhelp("song2");
//        let song3 = songhelp("song3");
//        queue.add_to_queue(song1);
//        queue.add_to_queue(song2);
//        queue.add_to_queue(song3);
//        queue.start();
//        queue.next();
//        queue.next();
//        queue.next();
//        assert!(queue.unplayed.is_empty());
//        assert!(queue.current.is_none());
//        assert_eq!(queue.played.len(), 3);
//    }
//    #[test]
//    fn prev_moves_songs_back() {
//        let mut queue = Queue::default();
//        let song1 = songhelp("song1");
//        let song2 = songhelp("song2");
//        let song3 = songhelp("song3");
//        queue.add_to_queue(song1);
//        queue.add_to_queue(song2);
//        queue.add_to_queue(song3);
//        queue.start();
//        queue.next();
//        queue.prev();
//        assert_eq!(queue.unplayed.len(), 2);
//        assert!(queue.current.is_some());
//        assert_eq!(queue.played.len(), 0);
//    }
//    #[test]
//    fn prev_on_first_song() {
//        let mut queue = Queue::default();
//        let song = songhelp("song");
//        queue.add_to_queue(song);
//        queue.prev();
//        queue.start();
//        queue.prev();
//    }
//    #[test]
//    fn queue_peek_methods() {
//        let mut queue = Queue::default();
//        let song1 = songhelp("song1.mp3");
//        let song2 = songhelp("song2.mp3");
//        queue.add_to_queue(song1.clone());
//        queue.add_to_queue(song2.clone());
//
//        queue.start();
//
//        assert_eq!(queue.current().unwrap().path, PathBuf::from("song1.mp3"));
//        assert_eq!(
//            queue.peek_next_song().unwrap().path,
//            PathBuf::from("song2.mp3")
//        );
//        assert!(queue.peek_prev_song().is_none());
//
//        queue.next();
//
//        assert_eq!(
//            queue.peek_prev_song().unwrap().path,
//            PathBuf::from("song1.mp3")
//        );
//    }
//}
