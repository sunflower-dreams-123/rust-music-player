use std::path::PathBuf;

use symphonia::core::{
    formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint,
};
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub db_id: i64,
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub duration: f64,
    pub plays: u32,
    pub rating: Option<u8>, // 0-5
}

impl Song {
    pub fn from_path(path: PathBuf) -> Self {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        let (title, artist) = match stem.rsplit_once(" - ") {
            Some((t, a)) => (t.to_string(), a.to_string()),
            None => (stem.to_string(), "unknown".to_string()),
        };

        let duration = get_duration(&path);

        Self {
            db_id: 0,
            path,
            title,
            artist,
            duration,
            plays: 0,
            rating: None,
        }
    }

    //fn display_title(&self) -> String {
    //    format! {"{} - {} [{}s]",self.artist,self.title,self.duration}
    //}
    pub fn format_duration(&self) -> String {
        let s = self.duration as u32;
        format!("{}:{:02}", s / 60, s % 60)
    }

    pub fn format_rating(&self) -> String {
        match self.rating {
            None => "-----".to_string(),
            Some(r) => {
                let filled = r as usize;
                let empty = 5 - filled;
                format!("{}{}", "★".repeat(filled), "☆".repeat(empty))
            }
        }
    }
}
fn get_duration(path: &PathBuf) -> f64 {
    let Ok(file) = std::fs::File::open(path) else {
        return 0.0;
    };
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let Ok(probed) = symphonia::default::get_probe().format(
        &hint,
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    ) else {
        return 0.0;
    };
    let Some(track) = probed.format.default_track() else {
        return 0.0;
    };

    let params = &track.codec_params;
    match (params.n_frames, params.sample_rate) {
        (Some(frames), Some(rate)) => frames as f64 / rate as f64,
        _ => 0.0,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    //helper functions
    fn songhelp(path: &str) -> Song {
        Song::from_path(PathBuf::from(path))
    }

    #[test]
    fn single_song() {
        let song = songhelp("'Hold Me - XD Project.opus'");
        assert_eq!(song.path.to_str().unwrap(), "'Hold Me - XD Project.opus'");
    }
    #[test]
    fn parses_artist_and_title_from_filename() {
        let song = songhelp("Title - Artist.opus");
        assert_eq!(song.artist, "Artist");
        assert_eq!(song.title, "Title");
    }

    #[test]
    fn no_separator_defaults_artist_to_unknown() {
        let song = songhelp("Just A Title.mp3");
        assert_eq!(song.artist, "unknown");
        assert_eq!(song.title, "Just A Title");
    }

    #[test]
    fn multiple_separators_splits_on_first() {
        let song = songhelp("Title - Remix - Artist.mp3");
        assert_eq!(song.artist, "Artist");
        assert_eq!(song.title, "Title - Remix");
    }

    #[test]
    fn path_is_preserved() {
        let song = songhelp("some/path/Title - Artist.opus");
        assert_eq!(song.path, PathBuf::from("some/path/Title - Artist.opus"));
    }

    #[test]
    fn empty_path_defaults_gracefully() {
        let song = songhelp("");
        assert_eq!(song.artist, "unknown");
        assert_eq!(song.title, "unknown");
    }
}
