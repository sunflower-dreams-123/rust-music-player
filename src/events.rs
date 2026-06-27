use crate::model::library::SongId;
use std::path::PathBuf;
pub enum Event {
    PlayPause,
    Next,
    Prev,
    Stop,
    Add(PathBuf),
    QueueLibrary,
    Quit,
}
pub fn parse_command(input: &str) -> Option<Event> {
    let mut parts = input.split_whitespace();
    match parts.next()? {
        "play" | "p" => Some(Event::PlayPause),
        "stop" | "s" => Some(Event::Stop),
        "next" | "n" => Some(Event::Next),
        "prev" => Some(Event::Prev),
        "add" => {
            let dir = parts.next()?;
            Some(Event::Add(PathBuf::from(dir)))
        }
        "queue" => Some(Event::QueueLibrary),
        "quit" | "q" => Some(Event::Quit),
        _ => None,
    }
}
