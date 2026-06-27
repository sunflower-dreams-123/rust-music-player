use crate::app::AppError;
use crate::model::song::Song;
use libmpv2::Mpv;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
//
// TODO remove unwrap()
//
pub struct Player {
    mpv: Mpv,
}
impl Player {
    pub fn new() -> Result<Self, AppError> {
        let mpv = Mpv::new()?;
        mpv.set_property("vo", "null")?;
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
    pub fn seek(&self, seconds: f64) -> Result<(), AppError> {
        let seconds_str = seconds.to_string();
        self.mpv.command("seek", &[seconds_str.as_str()])?;
        Ok(())
    }
    pub fn get_position(&self) -> Result<f64, AppError> {
        Ok(self.mpv.get_property("time-pos")?)
    }
}
