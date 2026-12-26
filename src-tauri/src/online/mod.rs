mod commons;
mod nasa;
mod openverse;
pub mod web;
mod words;

use crate::{
    library::{Kind, Movement, Origin, Wallpaper},
    log::report,
    player,
    state::Mado,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};
use web::{ask, download, is_known};
use words::{id, secure, text};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub credit: String,
    pub preview: String,
    pub file: String,
}

#[tauri::command(async)]
pub fn search(words: String, kind: Kind) -> Result<Vec<Found>, String> {
    let words = words.trim();
    if kind == Kind::Video {
        return nasa::search(words);
    }
    commons::search(words).or_else(|busy| {
        eprintln!("Commons did not answer: {busy}");
        openverse::search(words)
    })
}

#[tauri::command(async)]
pub fn video_of(found: Found) -> Result<String, String> {
    if !is_known(&found.file) {
        return Err("Unknown place".into());
    }
    let sizes = ask(&found.file, &[])?;
    let all: Vec<&str> = sizes.as_array().into_iter().flatten().map(text).collect();
    ["~large.mp4", "~medium.mp4", "~orig.mp4", "~small.mp4", "~mobile.mp4"]
        .iter()
        .find_map(|size| all.iter().find(|url| url.ends_with(size)))
        .map(|url| secure(url))
        .ok_or("No video to play".into())
}

#[tauri::command(async)]
pub fn fetch(app: AppHandle, mado: State<Mado>, found: Found) -> Result<Wallpaper, String> {
    if !is_known(&found.file) {
        return Err("Unknown place".into());
    }
    let ending = if found.kind == Kind::Video {
        "mp4"
    } else if found.file.to_lowercase().ends_with(".png") {
        "png"
    } else {
        "jpg"
    };
    let id = id("saved", &found.id);
    let file = format!("{id}.{ending}");
    let path = mado.store.file(&file);
    let saved = download(&found.file, &path, |part| {
        report("show its progress", app.emit("fetching", part));
    });
    if let Err(problem) = saved.and_then(|()| {
        if found.kind == Kind::Video && !player::can_play(&path) {
            Err("This video can't be played here".into())
        } else {
            Ok(())
        }
    }) {
        web::discard(&path);
        return Err(problem);
    }
    let movement = if found.kind == Kind::Video { Movement::Still } else { Movement::Drift };
    Ok(Wallpaper {
        id: found.id,
        name: found.name,
        kind: found.kind,
        origin: Origin::Saved,
        still: file.clone(),
        file,
        thumb: String::new(),
        credit: found.credit,
        movement,
        start: 0.0,
        end: 0.0,
        liked: false,
    })
}
