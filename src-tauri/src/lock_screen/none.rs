use super::{Live, Lock};
use std::path::PathBuf;

pub fn status() -> Live {
    Live::Unsupported
}
pub fn screens_left() -> Vec<String> {
    vec![]
}
pub fn fill(_: PathBuf, _: Vec<Lock>, _: Vec<Lock>, _: impl FnOnce(Result<(), String>) + Send + 'static) {}
pub fn make_stills(_: PathBuf, _: Vec<Lock>, _: impl FnOnce(Vec<(String, PathBuf)>) + Send + 'static) {}
pub fn open_wallpaper_settings() {}
pub fn lock_now() {}
