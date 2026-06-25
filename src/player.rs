use crate::model::song::Song;
use std::process::{Child, Command};

#[derive(Default)]
pub struct Player {
    current_process: Option<Child>,
}
impl Player {
    pub fn play(&mut self, song: &Song) -> std::io::Result<()> {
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
    pub fn stop(&mut self) {
        if let Some(child) = self.current_process.as_mut() {
            let _ = child.kill();
        }
        self.current_process = None
    }
    pub fn currently_playing(&self) -> bool {
        self.current_process.is_some()
    }
    pub fn seek(&mut self, song: &Song, timestamp: &u32) -> std::io::Result<()> {
        self.stop();
        let child = Command::new("ffplay")
            .args([
                "-nodisp",
                "-autoexit",
                "-loglevel",
                "warning",
                "-ss",
                &timestamp.to_string(),
                song.path.to_str().unwrap(),
            ])
            .spawn()?;
        self.current_process = Some(child);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    fn songhelp(path: &str) -> Song {
        Song::from_path(PathBuf::from(path))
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
