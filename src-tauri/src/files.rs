//! Copying people's files into Mado's own folder. Nothing is ever uploaded.

use crate::{Mado, library::{Kind, Library, Movement, Origin, Store, Wallpaper}, player};
use serde::Serialize;
use std::{collections::HashSet, fs, path::{Path, PathBuf}, sync::atomic::{AtomicU64, Ordering}, time::{SystemTime, UNIX_EPOCH}};
use tauri::{State, ipc::{InvokeBody, Request}};

const VIDEOS: [&str; 3] = ["mp4", "mov", "m4v"];
const PICTURES: [&str; 4] = ["jpg", "jpeg", "png", "webp"];
const MOST_AT_ONCE: usize = 200;

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Arrived { wallpapers: Vec<Wallpaper>, refused: Vec<String> }

fn kind_of(path: &Path) -> Option<Kind> {
    let ending = path.extension()?.to_str()?.to_lowercase();
    if VIDEOS.contains(&ending.as_str()) { return Some(Kind::Video) }
    PICTURES.contains(&ending.as_str()).then_some(Kind::Picture)
}

/// Opens folders one level deep. Files Mado can't use inside a folder are skipped quietly.
fn spread(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths.into_iter().flat_map(|path| {
        if !path.is_dir() { return vec![path] }
        let mut inside: Vec<PathBuf> = fs::read_dir(&path).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| kind_of(p).is_some()).collect();
        inside.sort();
        inside
    }).take(MOST_AT_ONCE).collect()
}

fn new_id() -> String {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_millis());
    format!("own-{now}-{}", COUNT.fetch_add(1, Ordering::Relaxed))
}

/// "my_lake-photo.mp4" becomes "My lake photo".
fn tidy_name(path: &Path) -> String {
    let words = path.file_stem().unwrap_or_default().to_string_lossy().replace(['_', '-'], " ");
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut letters = words.chars();
    letters.next().map_or("My wallpaper".into(), |first| first.to_uppercase().chain(letters).take(40).collect())
}

fn copy_in(path: &Path, store: &Store) -> Option<Wallpaper> {
    let kind = kind_of(path)?;
    if kind == Kind::Video && !player::can_play(path) { return None }
    let id = new_id();
    let file = format!("{id}.{}", path.extension()?.to_str()?.to_lowercase());
    fs::copy(path, store.file(&file)).ok()?;
    let (still, movement) = if kind == Kind::Video { (format!("{id}-still.jpg"), Movement::Still) } else { (file.clone(), Movement::Drift) };
    Some(Wallpaper { id, name: tidy_name(path), kind, origin: Origin::Own, file, still, thumb: String::new(), credit: String::new(), movement, start: 0.0, end: 0.0, liked: false })
}

/// Copies files in and hands them back to be named. They join the library when `keep` is called.
#[tauri::command(async)]
pub fn bring_in(mado: State<Mado>, paths: Vec<PathBuf>) -> Arrived {
    let mut arrived = Arrived::default();
    for path in spread(paths) {
        match copy_in(&path, &mado.store) {
            Some(wallpaper) => arrived.wallpapers.push(wallpaper),
            None => arrived.refused.push(path.file_name().unwrap_or_default().to_string_lossy().into_owned()),
        }
    }
    arrived
}

/// Saves the picture that stands in for a video. The window sends the JPEG itself, with the wallpaper's id beside it.
#[tauri::command]
pub fn save_still(mado: State<Mado>, request: Request) -> Result<String, String> {
    let id = request.headers().get("wallpaper").and_then(|v| v.to_str().ok()).filter(|id| id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).ok_or("Missing wallpaper id")?;
    let InvokeBody::Raw(picture) = request.body() else { return Err("Expected a picture".into()) };
    // A new name each time, so the system notices when the picture changes.
    let name = format!("{id}-still-{}.jpg", new_id());
    fs::write(mado.store.file(&name), picture).map_err(|e| e.to_string())?;
    Ok(name)
}

pub fn starters(folder: &Path, store: &Store) -> Vec<Wallpaper> {
    let list: Vec<Wallpaper> = fs::read(folder.join("starters.json")).ok().and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default();
    list.into_iter().filter(|w| [&w.file, &w.thumb].iter().all(|name| fs::copy(folder.join(name), store.file(name)).is_ok())).collect()
}

/// Deletes files no wallpaper uses any more, such as ones added and then cancelled.
pub fn sweep(store: &Store, library: &Library) {
    let used: HashSet<&str> = library.wallpapers.iter().flat_map(|w| [w.file.as_str(), w.still.as_str(), w.thumb.as_str()]).collect();
    // An empty library may be a damaged one. Better to keep too much than to lose someone's videos.
    if used.is_empty() { return }
    for entry in fs::read_dir(store.home.join("files")).into_iter().flatten().flatten() {
        if !used.contains(entry.file_name().to_string_lossy().as_ref()) { let _ = fs::remove_file(entry.path()); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_tidied() {
        assert_eq!(tidy_name(Path::new("/x/my_lake-photo.mp4")), "My lake photo");
        assert_eq!(tidy_name(Path::new("/x/__.mp4")), "My wallpaper");
    }

    #[test]
    fn folders_are_opened_and_other_files_skipped() {
        let folder = std::env::temp_dir().join(format!("mado-spread-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        for name in ["b.mp4", "a.JPG", "notes.txt"] { fs::write(folder.join(name), "x").unwrap(); }
        assert_eq!(spread(vec![folder.clone()]), vec![folder.join("a.JPG"), folder.join("b.mp4")]);
    }

    #[test]
    fn sweeping_an_empty_library_deletes_nothing() {
        let store = Store::open(std::env::temp_dir().join(format!("mado-sweep-{}", std::process::id()))).unwrap();
        fs::write(store.file("mine.mp4"), "x").unwrap();
        sweep(&store, &Library::default());
        assert!(store.file("mine.mp4").exists());
    }
}
