use super::release::Release;
use std::path::{Path, PathBuf};

pub fn install(_: &Path, _: &Release) -> Result<PathBuf, String> {
    Err("Mado can't update itself on this system yet".into())
}

pub fn open_after_quitting(_: &Path) -> Result<(), String> {
    Ok(())
}
