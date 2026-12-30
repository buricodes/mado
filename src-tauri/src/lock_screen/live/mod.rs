mod choices;
mod extension;
mod maker;
mod queue;
mod system;

pub use system::{lock_now, open_wallpaper_settings, screens_left, status};

use super::{Live, Lock};
use crate::{library::Place, log::report};
use maker::{Ending, make};
use queue::{Stopped, is_newest, work};
use std::path::{Path, PathBuf};

const EXTENSION: &str = "app.mado.live.wallpaper";

pub fn fill(
    folder: PathBuf,
    locks: Vec<Lock>,
    desktops: Vec<Lock>,
    done: impl FnOnce(Result<(), Stopped>) + Send + 'static,
) {
    work(move |ticket| {
        let filled = locks
            .iter()
            .map(|lock| Ok((lock.display.id.clone(), make(&folder, lock, Ending::Video, ticket)?)))
            .collect::<Result<Vec<_>, Stopped>>()
            .and_then(|made| {
                extension::hand_over(&folder, &made, &stills_of(&folder, &desktops, ticket))?;
                Ok(maker::tidy(&folder, Ending::Video, &made)?)
            });
        if !matches!(filled, Err(Stopped::Replaced)) {
            done(filled)
        }
    });
}

fn stills_of(folder: &Path, shown: &[Lock], ticket: u64) -> Vec<(String, PathBuf)> {
    let still_for = |lock: &Lock| {
        if lock.clip.place == Place::default() {
            return Some(lock.clip.still.clone());
        }
        report("make a still", make(folder, lock, Ending::Still, ticket))
    };
    shown.iter().filter_map(|lock| Some((lock.display.id.clone(), still_for(lock)?))).collect()
}

pub fn make_stills(folder: PathBuf, locks: Vec<Lock>, done: impl FnOnce(Vec<(String, PathBuf)>) + Send + 'static) {
    work(move |ticket| {
        let stills = stills_of(&folder, &locks, ticket);
        if is_newest(ticket) {
            report("tidy old stills", maker::tidy(&folder, Ending::Still, &stills));
            done(stills)
        }
    });
}
