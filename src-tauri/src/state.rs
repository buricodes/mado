use crate::{
    desktop::{
        self,
        rest::{Power, Reason},
    },
    geometry::Rect,
    library::{Kind, Library, Place, Settings, Store, Wallpaper},
    lock_screen::{self, Live, Work},
    log::report,
    player::{Clip, Display},
    tray,
    update::Update,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager, State};

pub struct Mado {
    pub store: Store,
    pub library: Mutex<Library>,
    pub displays: Mutex<Vec<Display>>,
    pub resting: Mutex<HashMap<String, Reason>>,
    pub power: Mutex<Power>,
    pub lock_screen: Mutex<Work>,
    pub is_night: Mutex<bool>,
    pub update: Mutex<Update>,
    pub window_before: Mutex<Option<Rect>>,
    pub is_trial: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct View {
    library: Library,
    displays: Vec<Display>,
    resting: HashMap<String, Reason>,
    folder: PathBuf,
    system: &'static str,
    is_night: bool,
    live: Live,
    screens_left: Vec<String>,
    is_making_lock: bool,
    version: &'static str,
    new_version: Option<String>,
    is_updating: bool,
}

impl Mado {
    pub fn library(&self) -> MutexGuard<'_, Library> {
        self.library.lock().unwrap()
    }

    pub fn view(&self) -> View {
        let library = self.library().clone();
        let (live, screens_left, is_making_lock) = {
            let lock = self.lock_screen.lock().unwrap();
            (lock.live, lock.screens_left.clone(), lock.is_making)
        };
        let (new_version, is_updating) = {
            let update = self.update.lock().unwrap();
            (update.ready.as_ref().map(|release| release.version.clone()), update.is_installing)
        };
        View {
            new_version,
            is_updating,
            version: env!("CARGO_PKG_VERSION"),
            library,
            live,
            screens_left,
            is_making_lock,
            is_night: *self.is_night.lock().unwrap(),
            displays: self.displays.lock().unwrap().clone(),
            resting: self.resting.lock().unwrap().clone(),
            folder: self.store.home.join("files"),
            system: std::env::consts::OS,
        }
    }

    pub fn clip(&self, wallpaper: &Wallpaper, place: Place, settings: &Settings) -> Clip {
        Clip {
            wallpaper: wallpaper.id.clone(),
            file: self.store.file(&wallpaper.file),
            still: self.store.file(&wallpaper.still),
            is_video: wallpaper.kind == Kind::Video,
            start: wallpaper.start,
            end: wallpaper.end,
            movement: wallpaper.movement,
            speed: settings.speed,
            place,
        }
    }
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs())
}

pub fn on_main_thread(app: &AppHandle, job: impl FnOnce(&AppHandle) + Send + 'static) {
    let handle = app.clone();
    report("reach its main thread", app.run_on_main_thread(move || job(&handle)));
}

pub fn change(app: &AppHandle, edit: impl FnOnce(&mut Library)) {
    let mado = app.state::<Mado>();
    let saved = {
        let mut library = mado.library();
        edit(&mut library);
        mado.store.save(&library)
    };
    report("save", saved);
    refresh(app);
}

pub fn refresh(app: &AppHandle) {
    on_main_thread(app, |app| {
        desktop::show(app);
        lock_screen::show(app);
        desktop::look_around(app);
        announce(app);
    });
}

pub fn announce(app: &AppHandle) {
    tray::refresh(app);
    report("update its window", app.emit("changed", app.state::<Mado>().view()));
}

#[tauri::command]
pub fn state(mado: State<Mado>) -> View {
    mado.view()
}
