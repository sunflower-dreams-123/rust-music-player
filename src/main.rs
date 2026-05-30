use std::env;
use std::process;

use friendly_music_player::Song;

fn main() {
    let args: Vec<String> = env::args().collect();

    let song = Song::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = friendly_music_player::run(song) {
        println!("Application error: {e}");
        process::exit(1);
    }
}
