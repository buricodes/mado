//! Stands in until this system has its own player.

use super::{Clip, Display};
use crate::rest::Rect;
use std::path::{Path, PathBuf};

pub fn displays() -> Vec<Display> { vec![] }
pub fn windows() -> Vec<Rect> { vec![] }
pub fn show(_: &Display, _: &Clip, _: f64) {}
pub fn rest(_: &str, _: bool) {}
pub fn hear(_: &[&str], _: f32) {}
pub fn stay_in_place() {}
#[cfg(debug_assertions)]
pub fn knock_out_of_place() {}
pub fn keep_only(_: &[Display]) {}
pub fn can_play(_: &Path) -> bool { false }
pub fn system_picture(_: &str) -> Option<PathBuf> { None }
pub fn set_system_picture(_: &str, _: &Path) {}
