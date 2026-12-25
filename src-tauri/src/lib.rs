mod files;
mod online;
mod library;
mod player;
mod rest;
mod tray;

use library::{Library, Origin, Settings, Store, Wallpaper};
use player::{Clip, Display};
use rest::{Power, Reason};
use serde::Serialize;
use std::{collections::HashMap, path::PathBuf, sync::{Mutex, MutexGuard}, time::Duration};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;

const LOOK_AGAIN: Duration = Duration::from_secs(2);
const LOOKS_PER_BATTERY_CHECK: u32 = 10;

pub struct Mado {
    store: Store,
    library: Mutex<Library>,
    displays: Mutex<Vec<Display>>,
    resting: Mutex<HashMap<String, Reason>>,
    power: Mutex<Power>,
    /// Set by MADO_HOME: use another folder and leave the system's own settings alone.
    is_trial: bool,
}

/// Everything the window needs to draw itself.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct View { library: Library, displays: Vec<Display>, resting: HashMap<String, Reason>, folder: PathBuf, system: &'static str }

impl Mado {
    fn library(&self) -> MutexGuard<'_, Library> { self.library.lock().unwrap() }

    fn view(&self) -> View {
        let library = self.library().clone();
        View { library, displays: self.displays.lock().unwrap().clone(), resting: self.resting.lock().unwrap().clone(), folder: self.store.home.join("files"), system: std::env::consts::OS }
    }

    fn clip(&self, wallpaper: &Wallpaper, settings: &Settings) -> Clip {
        Clip {
            wallpaper: wallpaper.id.clone(), file: self.store.file(&wallpaper.file), still: self.store.file(&wallpaper.still), is_video: wallpaper.kind == library::Kind::Video,
            start: wallpaper.start, end: wallpaper.end, movement: wallpaper.movement, speed: settings.speed,
        }
    }
}

/// Changes the library, saves it, then brings the desktop and the window up to date.
pub fn change(app: &AppHandle, edit: impl FnOnce(&mut Library)) {
    let mado = app.state::<Mado>();
    let saved = { let mut library = mado.library(); edit(&mut library); mado.store.save(&library) };
    if let Err(problem) = saved { eprintln!("Mado could not save: {problem}"); }
    refresh(app);
}

fn refresh(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || { show_all(&handle); look_around(&handle); announce(&handle); });
}

fn announce(app: &AppHandle) {
    tray::update(app);
    let _ = app.emit("changed", app.state::<Mado>().view());
}

/// Puts the remembered wallpaper on every connected display. Runs on the main thread.
fn show_all(app: &AppHandle) {
    let mado = app.state::<Mado>();
    let displays = player::displays();
    player::keep_only(&displays);
    let library = mado.library().clone();
    let mut before = HashMap::new();
    for display in &displays {
        let Some(wallpaper) = library.wallpaper_for(&display.id) else { continue };
        let clip = mado.clip(wallpaper, &library.settings);
        player::show(display, &clip, library.settings.fade_seconds);
        if mado.is_trial || !library.settings.set_system_picture { continue }
        let current = player::system_picture(&display.id);
        if current.as_ref() == Some(&clip.still) { continue }
        if let Some(picture) = current.filter(|p| !p.starts_with(&mado.store.home)) { before.insert(display.id.clone(), picture.to_string_lossy().into_owned()); }
        player::set_system_picture(&display.id, &clip.still);
    }
    *mado.displays.lock().unwrap() = displays;
    if !before.is_empty() {
        let mut library = mado.library();
        library.before_mado.extend(before);
        let _ = mado.store.save(&library);
    }
}

/// Rests the wallpapers nobody can see. Returns true if anything changed. Runs on the main thread.
fn look_around(app: &AppHandle) -> bool {
    let mado = app.state::<Mado>();
    let (displays, windows, power) = (mado.displays.lock().unwrap().clone(), player::windows(), *mado.power.lock().unwrap());
    let covered: Vec<bool> = displays.iter().map(|d| rest::is_covered(d.at, &windows)).collect();
    let any = covered.contains(&true);
    let (resting, loudness): (HashMap<String, Reason>, f32) = {
        let library = mado.library();
        let resting = displays.iter().zip(&covered).filter_map(|(d, c)| Some((d.id.clone(), rest::reason(library.playing, &library.settings, power, *c, any)?))).collect();
        (resting, if library.settings.sound { library.settings.volume } else { 0.0 })
    };
    for display in &displays { player::rest(&display.id, resting.contains_key(&display.id)); }
    let awake: Vec<&str> = displays.iter().map(|d| d.id.as_str()).filter(|id| !resting.contains_key(*id)).collect();
    player::hear(&awake, loudness);
    let mut last = mado.resting.lock().unwrap();
    let changed = *last != resting;
    *last = resting;
    changed
}

fn keep_watch(app: AppHandle) {
    std::thread::spawn(move || for look in 0u32.. {
        if look % LOOKS_PER_BATTERY_CHECK == 0 { *app.state::<Mado>().power.lock().unwrap() = rest::read_power(); }
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let plugged_or_moved = player::displays() != *handle.state::<Mado>().displays.lock().unwrap();
            if plugged_or_moved { show_all(&handle); }
            player::stay_in_place();
            if look_around(&handle) || plugged_or_moved { announce(&handle); }
        });
        #[cfg(debug_assertions)]
        run_test_script(&app);
        std::thread::sleep(LOOK_AGAIN);
    });
}

/// Test builds only: runs `test.js` from the trial folder in the window, so tests can press real buttons.
#[cfg(debug_assertions)]
fn run_test_script(app: &AppHandle) {
    let mado = app.state::<Mado>();
    let file = mado.store.home.join("test.js");
    if !mado.is_trial { return }
    if std::fs::remove_file(mado.store.home.join("knock")).is_ok() { let _ = app.run_on_main_thread(player::knock_out_of_place); }
    if let (Some(window), Ok(script)) = (app.get_webview_window("main"), std::fs::read_to_string(&file)) {
        let _ = std::fs::remove_file(&file);
        let _ = window.eval(script);
    }
}

/// The window only exists while it is open. Closing it frees everything it used.
pub fn open_window(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(window) = app.get_webview_window("main") { let _ = window.unminimize(); let _ = window.show(); let _ = window.set_focus(); return }
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default()).title("Mado").inner_size(1260.0, 788.0).min_inner_size(1040.0, 700.0).center().transparent(true);
    #[cfg(target_os = "macos")]
    let window = window.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true).traffic_light_position(tauri::LogicalPosition::new(22.0, 28.0))
        .effects(tauri::utils::config::WindowEffectsConfig { effects: vec![tauri::window::Effect::HudWindow], state: Some(tauri::window::EffectState::Active), ..Default::default() });
    #[cfg(not(target_os = "macos"))]
    let window = window.decorations(false);
    if let Err(problem) = window.build() { eprintln!("Mado could not open its window: {problem}"); }
}

#[tauri::command]
fn state(mado: State<Mado>) -> View { mado.view() }

#[tauri::command]
fn put(app: AppHandle, displays: Vec<String>, wallpaper: String) { change(&app, |l| { l.set(&displays, &wallpaper); l.welcomed = true; }) }

#[tauri::command]
fn play(app: AppHandle, playing: bool) { change(&app, |l| l.playing = playing) }

#[tauri::command]
fn like(app: AppHandle, id: String, liked: bool) { change(&app, |l| if let Some(w) = l.wallpapers.iter_mut().find(|w| w.id == id) { w.liked = liked }) }

#[tauri::command]
fn remove(app: AppHandle, id: String) { change(&app, |l| { l.remove(&id); }) }

/// Adds a new wallpaper, or replaces the one with the same id.
#[tauri::command]
fn keep(app: AppHandle, wallpaper: Wallpaper) {
    change(&app, |l| match l.wallpapers.iter_mut().find(|w| w.id == wallpaper.id) {
        Some(old) => *old = wallpaper,
        None if wallpaper.origin != Origin::Starter => l.wallpapers.insert(0, wallpaper),
        None => l.wallpapers.push(wallpaper),
    })
}

#[tauri::command]
fn set_settings(app: AppHandle, settings: Settings) {
    open_at_login(&app, settings.open_at_login);
    let gives_back = !settings.set_system_picture && app.state::<Mado>().library().settings.set_system_picture;
    if gives_back { put_back_system_pictures(&app); }
    change(&app, |l| l.settings = settings)
}

/// Changes the sound straight away. While the slider is still moving nothing is written to disk.
#[tauri::command]
fn set_sound(app: AppHandle, sound: bool, volume: f32, is_final: bool) {
    let edit = move |l: &mut Library| { l.settings.sound = sound; l.settings.volume = volume.clamp(0.0, 1.0); };
    if is_final { return change(&app, edit) }
    edit(&mut app.state::<Mado>().library());
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || { look_around(&handle); });
}

/// Gives every display the system wallpaper it had before Mado.
fn put_back_system_pictures(app: &AppHandle) {
    let before = std::mem::take(&mut app.state::<Mado>().library().before_mado);
    let _ = app.run_on_main_thread(move || for (display, picture) in before { player::set_system_picture(&display, std::path::Path::new(&picture)); });
}

fn open_at_login(app: &AppHandle, wanted: bool) {
    if app.state::<Mado>().is_trial || cfg!(debug_assertions) { return }
    let login = app.autolaunch();
    let result = if wanted { login.enable() } else if login.is_enabled().unwrap_or(false) { login.disable() } else { Ok(()) };
    if let Err(problem) = result { eprintln!("Mado could not change opening at login: {problem}"); }
}

fn start(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let trial = std::env::var_os("MADO_HOME").map(PathBuf::from);
    let is_trial = trial.is_some();
    let store = Store::open(match trial { Some(home) => home, None => app.path().app_data_dir()? })?;
    app.asset_protocol_scope().allow_directory(store.home.join("files"), false)?;
    let mut library = store.load();
    if library.wallpapers.is_empty() && !library.welcomed {
        library.wallpapers = files::starters(&app.path().resource_dir()?.join("starters"), &store);
        store.save(&library)?;
    }
    files::sweep(&store, &library);
    let (wants_login, welcomed) = (library.settings.open_at_login, library.welcomed);
    app.manage(Mado { store, library: Mutex::new(library), displays: Mutex::default(), resting: Mutex::default(), power: Mutex::default(), is_trial });

    let handle = app.handle();
    open_at_login(handle, wants_login);
    tray::build(handle)?;
    show_all(handle);
    keep_watch(handle.clone());
    let opened_by_the_system = std::env::args().any(|a| a == "--quiet");
    if opened_by_the_system && welcomed {
        #[cfg(target_os = "macos")]
        let _ = handle.set_activation_policy(tauri::ActivationPolicy::Accessory);
    } else {
        open_window(handle);
    }
    Ok(())
}

pub fn run() {
    let mut builder = tauri::Builder::default();
    // A trial copy may run beside the real one.
    if std::env::var_os("MADO_HOME").is_none() { builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| open_window(app))); }
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--quiet"])))
        .invoke_handler(tauri::generate_handler![state, put, play, like, remove, keep, set_settings, set_sound, files::bring_in, files::save_still, online::search, online::video_of, online::fetch])
        .setup(start)
        .build(tauri::generate_context!())
        .expect("Mado could not start")
        .run(|app, event| match event {
            RunEvent::ExitRequested { code: None, api, .. } => {
                api.prevent_exit();
                #[cfg(target_os = "macos")]
                let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => open_window(app),
            _ => {}
        });
}
