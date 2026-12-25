//! What Mado remembers: your wallpapers, what each display shows, and your settings.

use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io, path::{Path, PathBuf}};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Kind { Video, Picture }

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Origin { Starter, Saved, Own }

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum Movement { #[default] Still, Drift, Snow, Rain, Mist, Stars }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Wallpaper {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub origin: Origin,
    /// File names inside Mado's `files` folder.
    pub file: String,
    pub still: String,
    /// A small copy of the still, for lists.
    #[serde(default)]
    pub thumb: String,
    #[serde(default)]
    pub credit: String,
    #[serde(default)]
    pub movement: Movement,
    /// The part of a video that repeats, in seconds. An end of 0 means the whole video.
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub end: f64,
    #[serde(default)]
    pub liked: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum OnBattery { #[default] PauseWhenLow, Pause, KeepPlaying }

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum WhenCovered { #[default] PauseThatDisplay, PauseAll, KeepPlaying }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub open_at_login: bool,
    pub on_battery: OnBattery,
    pub when_covered: WhenCovered,
    pub sound: bool,
    /// From 0 to 1. Kept while the sound is off, so turning it on again sounds the same.
    pub volume: f32,
    pub speed: f32,
    pub fade_seconds: f64,
    /// Also use a still as the normal system wallpaper, so the right picture is there before Mado starts.
    pub set_system_picture: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { open_at_login: true, on_battery: OnBattery::default(), when_covered: WhenCovered::default(), sound: false, volume: 0.5, speed: 1.0, fade_seconds: 1.2, set_system_picture: true }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Library {
    pub wallpapers: Vec<Wallpaper>,
    /// Display id to wallpaper id.
    pub showing: HashMap<String, String>,
    /// The last wallpaper set anywhere. A display Mado hasn't seen before gets this one.
    pub latest: Option<String>,
    pub playing: bool,
    pub welcomed: bool,
    pub settings: Settings,
    /// The system wallpaper each display had before Mado, so it can be put back.
    pub before_mado: HashMap<String, String>,
}

impl Default for Library {
    fn default() -> Self {
        Self { wallpapers: vec![], showing: HashMap::new(), latest: None, playing: true, welcomed: false, settings: Settings::default(), before_mado: HashMap::new() }
    }
}

impl Library {
    pub fn find(&self, id: &str) -> Option<&Wallpaper> {
        self.wallpapers.iter().find(|w| w.id == id)
    }

    pub fn wallpaper_for(&self, display: &str) -> Option<&Wallpaper> {
        self.showing.get(display).or(self.latest.as_ref()).and_then(|id| self.find(id))
    }

    pub fn set(&mut self, displays: &[String], wallpaper: &str) {
        if self.find(wallpaper).is_none() { return }
        for display in displays { self.showing.insert(display.clone(), wallpaper.to_string()); }
        self.latest = Some(wallpaper.to_string());
        self.playing = true;
    }

    pub fn remove(&mut self, id: &str) -> Option<Wallpaper> {
        let place = self.wallpapers.iter().position(|w| w.id == id)?;
        let removed = self.wallpapers.remove(place);
        self.showing.retain(|_, shown| shown != id);
        if self.latest.as_deref() == Some(id) { self.latest = self.wallpapers.first().map(|w| w.id.clone()); }
        Some(removed)
    }
}

/// Mado's folder on disk.
#[derive(Clone)]
pub struct Store { pub home: PathBuf }

impl Store {
    pub fn open(home: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(home.join("files"))?;
        Ok(Self { home })
    }

    pub fn file(&self, name: &str) -> PathBuf { self.home.join("files").join(name) }

    /// Falls back to the previous save if the newest one is damaged, for example by a power cut.
    pub fn load(&self) -> Library {
        ["library.json", "library.previous.json"].iter().find_map(|name| read(&self.home.join(name))).unwrap_or_default()
    }

    /// Writes a new file first and swaps it in, so a crash never leaves half a library behind.
    pub fn save(&self, library: &Library) -> io::Result<()> {
        let (current, draft) = (self.home.join("library.json"), self.home.join("library.draft.json"));
        let file = fs::File::create(&draft)?;
        serde_json::to_writer_pretty(&file, library)?;
        file.sync_all()?;
        if read(&current).is_some() { fs::copy(&current, self.home.join("library.previous.json"))?; }
        fs::rename(draft, current)
    }
}

fn read(path: &Path) -> Option<Library> { serde_json::from_slice(&fs::read(path).ok()?).ok() }

#[cfg(test)]
mod tests {
    use super::*;

    fn wallpaper(id: &str) -> Wallpaper {
        Wallpaper { id: id.into(), name: id.into(), kind: Kind::Video, origin: Origin::Own, file: format!("{id}.mp4"), still: format!("{id}.jpg"), thumb: String::new(), credit: String::new(), movement: Movement::Still, start: 0.0, end: 0.0, liked: false }
    }

    fn store(name: &str) -> Store {
        let home = std::env::temp_dir().join(format!("mado-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        Store::open(home).unwrap()
    }

    fn two_displays() -> Library {
        let mut library = Library { wallpapers: vec![wallpaper("a"), wallpaper("b")], ..Library::default() };
        library.set(&["left".into()], "a");
        library.set(&["right".into()], "b");
        library
    }

    #[test]
    fn every_display_is_remembered_after_a_restart() {
        let store = store("restart");
        store.save(&two_displays()).unwrap();
        let next_day = store.load();
        assert_eq!(next_day.wallpaper_for("left").unwrap().id, "a");
        assert_eq!(next_day.wallpaper_for("right").unwrap().id, "b");
        assert!(next_day.playing && next_day.settings.open_at_login);
    }

    #[test]
    fn a_damaged_file_falls_back_to_the_previous_save() {
        let store = store("damaged");
        store.save(&two_displays()).unwrap();
        store.save(&two_displays()).unwrap();
        fs::write(store.home.join("library.json"), "{\"wallpap").unwrap();
        assert_eq!(store.load().wallpaper_for("left").unwrap().id, "a");
    }

    #[test]
    fn a_new_display_gets_the_latest_wallpaper() {
        assert_eq!(two_displays().wallpaper_for("never seen").unwrap().id, "b");
    }

    #[test]
    fn removing_a_wallpaper_never_leaves_a_display_pointing_at_it() {
        let mut library = two_displays();
        library.remove("b");
        assert_eq!(library.wallpaper_for("right").unwrap().id, "a");
    }

    #[test]
    fn a_library_from_an_older_version_still_opens() {
        let store = store("older");
        fs::write(store.home.join("library.json"), r#"{"showing":{"left":"a"}}"#).unwrap();
        assert_eq!(store.load().showing["left"], "a");
    }
}
