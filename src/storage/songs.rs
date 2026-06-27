use crate::{
    app::AppError,
    model::{library::Library, song::Song},
    storage::database::Database,
};
use std::path::Path;

impl Database {
    pub fn scan_directory(
        &mut self,
        dirpath: &Path,
        library: &mut Library,
    ) -> Result<(), AppError> {
        for file in std::fs::read_dir(dirpath)? {
            let path = file?.path();
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if matches!(ext, "opus" | "flac" | "mp3" | "m4a") {
                    let mut song = Song::from_path(path);
                    if let Some(db_id) = self.insert_song(&song)? {
                        song.db_id = db_id;
                        library.songs.insert(song);
                    }
                }
            }
        }
        Ok(())
    }
    // kinda useless maybe
    //    pub fn add_song(&mut self, song: Song, library: &mut Library) -> rusqlite::Result<SongId> {
    //        let db_id = self.insert_song(&song)?;
    //        let mut song = song;
    //        song.db_id = db_id;
    //        let runtime_id = library.songs.insert(song);
    //        Ok(runtime_id)
    //    }
}
