use friendly_music_player::parse_command;
use friendly_music_player::App;
use friendly_music_player::Song;
use std::env;
use std::io::{self, Write};
use std::process;
fn main() {
    let mut app = App::default();

    loop {
        println!("music player");
        let song = Song::from_path("Hold Me - XD Project.opus".to_string());
        app.queue.add_to_queue(song);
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
