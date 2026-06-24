use std::path::PathBuf;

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

#[cfg(test)]
mod tests {
    use super::*;
    //helper functions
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
    #[test]
    fn single_song() {
        let song = songhelp("'Hold Me - XD Project.opus'");
        assert_eq!(song.path.to_str().unwrap(), "'Hold Me - XD Project.opus'");
    }
}
