use crossterm::event::{self, Event as CrossetermEvent, KeyCode, KeyEventKind};
use directories::ProjectDirs;
use friendly_music_player::app::handler::handle_key;
use friendly_music_player::app::state::InputMode;
use friendly_music_player::app::App;
use friendly_music_player::events::Event;
use friendly_music_player::storage::database::Database;
use friendly_music_player::ui;
use std::path::PathBuf;

fn db_path() -> PathBuf {
    let proj =
        ProjectDirs::from("com", "yourname", "music_app").expect("cannot find config directory");

    proj.data_dir().join("library.db")
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    let mut app = App::new(&db_path())?;
    let mut terminal = ratatui::init();

    loop {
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

        terminal.draw(|frame| ui::draw(frame, &app.state))?;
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
