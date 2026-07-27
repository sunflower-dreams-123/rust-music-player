use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum Event {
    PlayPause,
    Next,
    Prev,
    Stop,
    SongEnded,
    SeekForward,
    SeekBackward,
    ChangeVolume(f64),
    ChangeSpeed(f64),
    ChangeMode,
    ChangeRating(Option<u8>),
    Shuffle,
    LibraryUp,
    LibraryDown,
    SearchUpdate,
    PlaySelected,
    Add(PathBuf),
    QueueLibrary,
    ClearQueue,
    AddToPlaylist(String),
    RemoveFromPlaylist(String),
    NewPlaylist(String),
    DeletePlaylist(String),
    QueuePlaylist(String),
    Quit,
    Confirm(Box<Event>),
}
impl Event {
    pub fn confirm_message(&self) -> String {
        match self {
            Event::Quit => "Quit? (y/n)".to_string(),
            Event::Add(dir) => format!("Add entire directory {:?}? (y/n)", dir),
            _ => "confirm? (y/n)".to_string(),
        }
    }
}

pub fn parse_command(input: &str) -> Option<Event> {
    let mut parts = input.split_whitespace();
    match parts.next()? {
        "play" | "p" => Some(Event::PlayPause),
        "stop" | "s" => Some(Event::Stop),
        "next" | "n" => Some(Event::Next),
        "prev" => Some(Event::Prev),
        "volume" => {
            let volume: f64 = parts.next()?.parse().ok()?;
            let volume = volume.clamp(0.0, 100.0);
            Some(Event::ChangeVolume(volume))
        }
        "speed" => {
            let speed: f64 = parts.next()?.parse().ok()?;
            let speed = speed.clamp(0.1, 4.0);
            Some(Event::ChangeSpeed(speed))
        }
        "rate" => match parts.next() {
            None => Some(Event::Confirm(Box::new(Event::ChangeRating(None)))),
            Some(s) => {
                let rating: u8 = s.parse().ok()?;
                let rating = rating.clamp(0, 5);
                Some(Event::Confirm(Box::new(Event::ChangeRating(Some(rating)))))
            }
        },
        "shuffle" => Some(Event::Shuffle),
        "add" => {
            let dir = parts.next()?;
            Some(Event::Confirm(Box::new(Event::Add(PathBuf::from(dir)))))
        }
        "queue" => match parts.next() {
            Some(name) => Some(Event::QueuePlaylist(name.to_string())),
            None => Some(Event::QueueLibrary),
        },
        "clear" => Some(Event::ClearQueue),
        "pl" => match parts.next()? {
            "new" => {
                let name = parts.next()?.to_string();
                Some(Event::NewPlaylist(name))
            }

            "delete" => {
                let name = parts.next()?.to_string();
                Some(Event::DeletePlaylist(name))
            }

            "add" => {
                let name = parts.next()?.to_string();
                Some(Event::AddToPlaylist(name))
            }
            "remove" => {
                let name = parts.next()?.to_string();
                Some(Event::RemoveFromPlaylist(name))
            }
            _ => None,
        },
        "quit" | "q" => Some(Event::Confirm(Box::new(Event::Quit))),
        _ => None,
    }
}
