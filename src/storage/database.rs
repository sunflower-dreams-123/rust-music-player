use crate::model::song::DbSongId;
use rusqlite::{params, Connection};
use std::path::PathBuf;

pub struct Database {
    conn: Connection,
}
impl Database {
    pub fn new(path: PathBuf) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;

        conn.execute_batch(
            r#"
						CREATE TABLE IF NOT EXISTS songs (
						    id INTEGER PRIMARY KEY AUTOINCREMENT,
						    path TEXT NOT NULL UNIQUE,
						    title TEXT,
						    artist TEXT,
						    duration INTEGER
						);
            "#,
        )?;
        Ok(Self { conn })
    }
    pub fn insert_song(
        &mut self,
        path: &str,
        title: &str,
        artist: &str,
        duration: u32,
    ) -> rusqlite::Result<DbSongId> {
        self.conn.execute(
            "INSERT OR IGNORE INTO songs (path,title,artist,duration) VALUES (?1, ?2, ?3, ?4)",
            (&path, &title, &artist, &(duration as i64)),
        )?;
        let id: i64 =
            self.conn
                .query_row("SELECT id FROM songs WHERE path = ?1", [path], |row| {
                    row.get::<_, i64>(0)
                })?;
        Ok(DbSongId(id))
    }
    pub fn load_all(&self) -> rusqlite::Result<Vec<DbSongRow>> {
        let mut statement = self
            .conn
            .prepare("SELECT id, path, title, artist, duration FROM songs")?;
        let rows = statement.query_map([], |row| {
            Ok(DbSongRow {
                id: row.get(0)?,
                path: row.get(1)?,
                title: row.get(2)?,
                artist: row.get(3)?,
                duration: row.get(4)?,
            })
        })?;
        let mut result = Vec::new();
        for r in rows {
            result.push(r?);
        }
        Ok(result)
    }
    pub fn find_by_path(&self, path: &str) -> rusqlite::Result<Option<DbSongRow>> {
        let mut statement = self
            .conn
            .prepare("SELECT id, path, title, artist, duration FROM songs WHERE path = ?1")?;

        let result = statement.query_row([path], |row| {
            Ok(DbSongRow {
                id: row.get(0)?,
                path: row.get(1)?,
                title: row.get(2)?,
                artist: row.get(3)?,
                duration: row.get(4)?,
            })
        });

        match result {
            Ok(row) => Ok(Some(row)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

#[derive(Debug)]
pub struct DbSongRow {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub duration: u32,
}
