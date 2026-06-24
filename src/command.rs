use crate::model::song::Song;
use std::path::PathBuf;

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
