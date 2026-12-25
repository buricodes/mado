//! Draws wallpapers behind the desktop icons. Each system has its own small player with the same functions.

use crate::{library::Movement, rest::Rect};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Display {
    /// Stays the same after restarting or plugging the display in again.
    pub id: String,
    pub name: String,
    pub w: f64,
    pub h: f64,
    #[serde(skip)]
    pub at: Rect,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Clip {
    pub wallpaper: String,
    pub file: PathBuf,
    pub still: PathBuf,
    pub is_video: bool,
    pub start: f64,
    pub end: f64,
    pub movement: Movement,
    pub speed: f32,
}

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(not(target_os = "macos"))]
mod none;
#[cfg(not(target_os = "macos"))]
pub use none::*;
