use crate::model::song::Song;
use rusqlite::Connection;
use std::path::PathBuf;

pub struct Database {
    conn: Connection,
}
impl Database {
    pub fn new(path: &PathBuf) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;

        conn.execute_batch(
            r#"
						CREATE TABLE IF NOT EXISTS songs (
						    id INTEGER PRIMARY KEY AUTOINCREMENT,
						    path TEXT NOT NULL UNIQUE,
						    title TEXT,
						    artist TEXT,
						    duration REAL,
                plays INTEGER,
                rating INTEGER -- NULL means unrated
						);
            
            CREATE TABLE IF NOT EXISTS playlists (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE
            );

            CREATE TABLE IF NOT EXISTS playlist_songs (
            playlist_id INTEGER,
            song_id INTEGER,
            position INTEGER,
            FOREIGN KEY (playlist_id) REFERENCES playlists(id)
            FOREIGN KEY (song_id) REFERENCES songs(id)
            );
            "#,
        )?;
        Ok(Self { conn })
    }
    pub fn insert_song(&self, song: &Song) -> rusqlite::Result<Option<i64>> {
        let path = song.path.to_string_lossy().to_string();
        self.conn.execute(
            "INSERT OR IGNORE INTO songs (path,title,artist,duration,plays,rating) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (&path, &song.title, &song.artist, song.duration, &song.plays, &song.rating,)
        )?;

        if self.conn.changes() == 0 {
            return Ok(None);
        }
        let id: i64 =
            self.conn
                .query_row("SELECT id FROM songs WHERE path = ?1", [path], |row| {
                    row.get::<_, i64>(0)
                })?;
        Ok(Some(id))
    }
    pub fn load_all(&self) -> rusqlite::Result<Vec<Song>> {
        let mut statement = self
            .conn
            .prepare("SELECT id, path, title, artist, duration, plays, rating FROM songs")?;
        let rows = statement.query_map([], |row| {
            Ok(Song {
                db_id: row.get(0)?,
                path: PathBuf::from(row.get::<_, String>(1)?),
                title: row.get(2)?,
                artist: row.get(3)?,
                duration: row.get(4)?,
                plays: row.get(5)?,
                rating: row
                    .get::<_, Option<u8>>(6)
                    .ok()
                    .flatten()
                    .filter(|r| *r <= 5),
                //rating: row.get(6)?,
            })
        })?;
        let mut result = Vec::new();
        for r in rows {
            result.push(r?);
        }
        Ok(result)
    }
    pub fn find_by_path(&self, path: &str) -> rusqlite::Result<Option<Song>> {
        let mut statement = self.conn.prepare(
            "SELECT id, path, title, artist, duration, plays, rating FROM songs WHERE path = ?1",
        )?;

        let result = statement.query_row([path], |row| {
            Ok(Song {
                db_id: row.get(0)?,
                path: PathBuf::from(row.get::<_, String>(1)?),
                title: row.get(2)?,
                artist: row.get(3)?,
                duration: row.get(4)?,
                plays: row.get(5)?,
                rating: row.get(6)?,
            })
        });

        match result {
            Ok(row) => Ok(Some(row)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }
    pub fn increment_played(&self, id: i64) -> rusqlite::Result<()> {
        self.conn
            .execute("UPDATE songs SET plays = plays + 1 WHERE id = ?1", [id])?;
        Ok(())
    }
    pub fn change_rating(&self, id: i64, rating: Option<u8>) -> rusqlite::Result<()> {
        self.conn
            .execute("UPDATE songs SET rating = ?1 WHERE id = ?2", (rating, id))?;
        Ok(())
    }
}
