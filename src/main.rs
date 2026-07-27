use crossterm::event::{self, Event as CrossetermEvent, KeyEventKind};
use directories::ProjectDirs;
use friendly_music_player::app::handler::handle_key;
use friendly_music_player::app::App;
use friendly_music_player::events::Event;
use friendly_music_player::player::PlayerEvent;
use friendly_music_player::ui;
use log::LevelFilter;
use simplelog::Config;
use std::path::PathBuf;

fn db_path() -> PathBuf {
    let proj =
        ProjectDirs::from("com", "yourname", "music_app").expect("cannot find config directory");

    proj.data_dir().join("library.db")
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = std::fs::File::create("music_player.log")?;
    simplelog::WriteLogger::init(LevelFilter::Error, Config::default(), file)?;
    let mut app = App::new(&db_path())?;
    let mut terminal = ratatui::init();

    loop {
        // check player for events like ending
        for player_event in app.player.poll_events() {
            match player_event {
                PlayerEvent::SongEnded => app.handle(Event::SongEnded),
                PlayerEvent::Error => log::error!("playback error"),
            }
        }

        //update timers
        let pos = app.playback_position();
        let duration = app
            .state
            .queue
            .current()
            .and_then(|id| app.state.library.get_song(id))
            .map(|s| s.duration as f64)
            .filter(|&d| d > 0.0)
            .unwrap_or(1.0);
        let ratio = (pos / duration).clamp(0.0, 1.0);
        app.state.playback_position = if ratio.is_finite() { ratio } else { 0.0 };

        // draw frame
        terminal.draw(|frame| ui::draw(frame, &app.state))?;

        // scrolling text
        app.state.scrolling_text = app.state.scrolling_text.wrapping_add(1);

        // process events
        if event::poll(std::time::Duration::from_millis(500))? {
            if let CrossetermEvent::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    if let Some(event) = handle_key(&mut app.state, key) {
                        app.handle(event);
                    }
                    if app.state.should_quit {
                        break;
                    }
                }
            }
        }
    }
    ratatui::restore();
    Ok(())
}
