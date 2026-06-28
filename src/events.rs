use std::path::PathBuf;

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
        "add" => {
            let dir = parts.next()?;
            Some(Event::Add(PathBuf::from(dir)))
        }
        "queue" => Some(Event::QueueLibrary),
        "quit" | "q" => Some(Event::Quit),
        _ => None,
    }
}
