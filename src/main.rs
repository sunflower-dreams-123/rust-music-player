use directories::ProjectDirs;
use friendly_music_player::app::App;
use friendly_music_player::events::parse_command;
use friendly_music_player::model::library::Library;
use friendly_music_player::storage::database::Database;
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process;

fn db_path() -> PathBuf {
    let proj =
        ProjectDirs::from("com", "yourname", "music_app").expect("cannot find config directory");

    proj.data_dir().join("library.db")
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new(Library::load_from_db(Database::new(db_path())?)?);

    loop {
        println!("music player");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let cmd = parse_command(input.trim());

        match cmd {
            Some(command) => app.handle(command),
            None => println!("Unknown command"),
        }
    }
}
