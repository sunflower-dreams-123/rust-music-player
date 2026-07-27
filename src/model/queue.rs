use crate::model::library::{Library, SongId};
use rand::{rngs::SmallRng, seq::SliceRandom, SeedableRng};
use std::collections::VecDeque;

#[derive(Default)]
pub struct Queue {
    played: Vec<SongId>,
    pub now_playing: Option<SongId>,
    unplayed: VecDeque<SongId>,
    pub shuffle: bool,
}

impl Queue {
    pub fn add_to_queue(&mut self, song: SongId) {
        self.unplayed.push_back(song);
    }
    pub fn next(&mut self) {
        if let Some(now_playingsong) = self.now_playing.take() {
            self.played.push(now_playingsong);
        }
        self.now_playing = self.unplayed.pop_front();
    }
    pub fn prev(&mut self) {
        if self.played.is_empty() {
            return;
        }
        if let Some(now_playingsong) = self.now_playing.take() {
            self.unplayed.push_front(now_playingsong);
        }
        self.now_playing = self.played.pop();
    }
    pub fn add_lib_to_queue(&mut self, library: &Library) {
        for id in library.song_ids() {
            self.add_to_queue(id);
        }
    }
    pub fn play_next(&mut self, id: SongId) {
        self.unplayed.push_front(id);
    }
    pub fn current(&self) -> Option<SongId> {
        self.now_playing
    }
    pub fn upcoming_songs(&self) -> impl Iterator<Item = &SongId> {
        self.unplayed.iter()
    }
    pub fn played_songs(&self) -> impl Iterator<Item = &SongId> {
        self.played.iter()
    }
    pub fn played_songs_rev(&self) -> impl Iterator<Item = &SongId> {
        self.played.iter().rev()
    }
    pub fn peek_prev_song(&self) -> Option<&SongId> {
        self.played.last()
    }
    pub fn peek_next_song(&self) -> Option<&SongId> {
        self.unplayed.front()
    }
    pub fn reset(&mut self) {
        let all = self.played.drain(..).collect::<VecDeque<_>>();
        self.unplayed = all;
        self.next();
    }
    pub fn shuffle(&mut self) {
        let mut all: Vec<SongId> = self
            .played
            .drain(..)
            .chain(self.unplayed.drain(..))
            .collect();
        let mut rng = SmallRng::seed_from_u64(38);
        all.shuffle(&mut rng);
        self.unplayed = all.into();
        self.shuffle = true;
    }
    pub fn clear(&mut self) {
        self.unplayed.clear();
        self.played.clear();
        self.now_playing = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::library::SongId;
    use slotmap::SlotMap;

    fn make_ids(n: usize) -> Vec<SongId> {
        let mut sm: SlotMap<SongId, ()> = SlotMap::with_key();
        (0..n).map(|_| sm.insert(())).collect()
    }

    fn queue_with(ids: &[SongId]) -> Queue {
        let mut q = Queue::default();
        for &id in ids {
            q.add_to_queue(id);
        }
        q
    }

    #[test]
    fn empty_queue_has_no_current() {
        let q = Queue::default();
        assert!(q.current().is_none());
    }

    #[test]
    fn next_advances_to_first_song() {
        let ids = make_ids(3);
        let mut q = queue_with(&ids);
        q.next();
        assert_eq!(q.current(), Some(ids[0]));
    }

    #[test]
    fn next_moves_through_queue_in_order() {
        let ids = make_ids(3);
        let mut q = queue_with(&ids);
        q.next();
        q.next();
        assert_eq!(q.current(), Some(ids[1]));
        q.next();
        assert_eq!(q.current(), Some(ids[2]));
    }

    #[test]
    fn next_at_end_clears_current() {
        let ids = make_ids(2);
        let mut q = queue_with(&ids);
        q.next();
        q.next();
        q.next(); // past end
        assert!(q.current().is_none());
    }

    #[test]
    fn prev_does_nothing_on_empty_played() {
        let ids = make_ids(2);
        let mut q = queue_with(&ids);
        q.next(); // now on ids[0], nothing in played
        q.prev(); // should stay on ids[0]
        assert_eq!(q.current(), Some(ids[0]));
    }

    #[test]
    fn prev_goes_back_to_previous_song() {
        let ids = make_ids(3);
        let mut q = queue_with(&ids);
        q.next(); // ids[0]
        q.next(); // ids[1]
        q.prev(); // back to ids[0]
        assert_eq!(q.current(), Some(ids[0]));
    }

    #[test]
    fn prev_puts_current_back_in_unplayed() {
        let ids = make_ids(3);
        let mut q = queue_with(&ids);
        q.next(); // ids[0]
        q.next(); // ids[1]
        q.prev(); // back to ids[0], ids[1] should be front of unplayed
        assert_eq!(q.peek_next_song(), Some(&ids[1]));
    }

    #[test]
    fn next_then_prev_then_next_is_consistent() {
        let ids = make_ids(3);
        let mut q = queue_with(&ids);
        q.next(); // ids[0]
        q.next(); // ids[1]
        q.prev(); // ids[0]
        q.next(); // ids[1] again
        assert_eq!(q.current(), Some(ids[1]));
    }

    #[test]
    fn played_songs_tracks_history() {
        let ids = make_ids(3);
        let mut q = queue_with(&ids);
        q.next(); // ids[0]
        q.next(); // ids[1], played = [ids[0]]
        let played: Vec<_> = q.played_songs().copied().collect();
        assert_eq!(played, vec![ids[0]]);
    }

    #[test]
    fn upcoming_songs_reflects_remaining() {
        let ids = make_ids(3);
        let mut q = queue_with(&ids);
        q.next(); // ids[0] current, [ids[1], ids[2]] upcoming
        let upcoming: Vec<_> = q.upcoming_songs().copied().collect();
        assert_eq!(upcoming, vec![ids[1], ids[2]]);
    }

    #[test]
    fn add_to_queue_appends_to_end() {
        let ids = make_ids(3);
        let mut q = Queue::default();
        q.add_to_queue(ids[0]);
        q.add_to_queue(ids[1]);
        q.next(); // ids[0]
        assert_eq!(q.peek_next_song(), Some(&ids[1]));
    }
}
