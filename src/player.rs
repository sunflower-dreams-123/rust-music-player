use crate::app::AppError;
use libmpv2::mpv_end_file_reason;
use libmpv2::{events::Event as LibmpvEvent, Mpv};
use std::path::Path;
//
//
pub struct Player {
    mpv: Mpv,
}
pub enum PlayerEvent {
    SongEnded,
    Error,
}

impl Player {
    pub fn new() -> Result<Self, AppError> {
        let mpv = Mpv::new()?;
        mpv.set_property("vo", "null")?;
        mpv.set_property("volume", "50.0")?;
        mpv.enable_event(libmpv2::events::mpv_event_id::EndFile)?;
        Ok(Self { mpv })
    }
    pub fn play(&self, path: &Path) -> Result<(), AppError> {
        self.mpv
            .command("loadfile", &[path.to_str().unwrap_or(""), "replace"])?;
        Ok(())
    }
    pub fn pause(&self, paused: bool) -> Result<(), AppError> {
        self.mpv.set_property("pause", paused)?;
        Ok(())
    }
    pub fn stop(&self) -> Result<(), AppError> {
        self.mpv.command("stop", &[])?;
        Ok(())
    }
    pub fn set_volume(&self, volume: f64) -> Result<(), AppError> {
        // 0 - 100
        self.mpv.set_property("volume", volume)?;
        Ok(())
    }
    pub fn set_speed(&self, speed: f64) -> Result<(), AppError> {
        // clamped 0.1 - 4
        self.mpv.set_property("speed", speed)?;
        Ok(())
    }
    pub fn seek(&self, seconds: f64) -> Result<(), AppError> {
        let seconds_str = seconds.to_string();
        self.mpv.command("seek", &[seconds_str.as_str()])?;
        Ok(())
    }
    pub fn get_position(&self) -> Result<f64, AppError> {
        Ok(self.mpv.get_property("time-pos")?)
    }
    pub fn poll_events(&self) -> Vec<PlayerEvent> {
        let mut events = Vec::new();
        while let Some(event) = self.mpv.wait_event(0.0) {
            match event {
                Ok(LibmpvEvent::EndFile(reason)) => {
                    if reason == mpv_end_file_reason::Eof {
                        events.push(PlayerEvent::SongEnded);
                    } else if reason == mpv_end_file_reason::Error {
                        events.push(PlayerEvent::Error);
                    }
                }
                Err(e) => log::error!("mpv event error: {e}"),
                _ => {}
            }
        }
        events
    }
}
