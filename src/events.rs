use crate::model::library::SongId;
use std::path::PathBuf;
pub enum Event {
    Play,
    Next,
    Prev,
    Stop,
    Add(PathBuf),
}

pub fn parse_command(input: &str) -> Option<Event> {
    let mut parts = input.split_whitespace();
    match parts.next()? {
        "play" => Some(Event::Play),
        "next" => Some(Event::Next),
        "prev" => Some(Event::Prev),
        "stop" => Some(Event::Stop),
        "add" => {
            let dir: &str = parts.next()?.parse();
            Some(Event::Add(PathBuf::from(dir)))
        }
        _ => None,
    }
}
