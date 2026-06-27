use std::path::PathBuf;
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub db_id: i64,
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub duration: f32,
}

impl Song {
    pub fn from_path(path: PathBuf) -> Self {
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let (title, artist) = match stem.split_once(" - ") {
            Some((t, a)) => (t.to_string(), a.to_string()),
            None => (stem.to_string(), String::new()),
        };
        Self {
            db_id: 0,
            path,
            title,
            artist,
            duration: 0.0,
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
