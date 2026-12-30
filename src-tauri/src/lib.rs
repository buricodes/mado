mod desktop;
mod files;
mod geometry;
mod library;
mod lock_screen;
mod log;
mod login;
mod online;
mod player;
mod state;
mod tray;
#[cfg(debug_assertions)]
mod trial;
mod update;
mod watch;
mod window;

use library::{Library, Store};
use state::Mado;
use std::{error::Error, path::PathBuf, sync::Mutex};
use tauri::{Manager, RunEvent};

fn open_store(app: &tauri::App, trial: Option<PathBuf>) -> Result<(Store, Library), Box<dyn Error>> {
    let store = Store::open(match trial {
        Some(home) => home,
        None => app.path().app_data_dir()?,
    })?;
    let mut library = store.load();
    if library.wallpapers.is_empty() && !library.welcomed {
        library.wallpapers = files::starters(&app.path().resource_dir()?.join("starters"), &store);
        store.save(&library)?;
    }
    files::sweep(&store, &library);
    Ok((store, library))
}

fn start(app: &mut tauri::App) -> Result<(), Box<dyn Error>> {
    let trial = std::env::var_os("MADO_HOME").map(PathBuf::from);
    let is_trial = trial.is_some();
    let (store, library) = open_store(app, trial)?;
    app.asset_protocol_scope().allow_directory(store.home.join("files"), false)?;
    let (wants_login, welcomed) = (library.settings.open_at_login, library.welcomed);
    app.manage(Mado {
        store,
        library: Mutex::new(library),
        displays: Mutex::default(),
        resting: Mutex::default(),
        power: Mutex::default(),
        lock_screen: Mutex::new(lock_screen::Work::new()),
        is_night: Mutex::new(watch::is_night_now()),
        update: Mutex::default(),
        window_before: Mutex::default(),
        is_trial,
    });

    let handle = app.handle();
    login::open_at_login(handle, wants_login);
    tray::build(handle)?;
    desktop::show(handle);
    lock_screen::show(handle);
    watch::keep_watch(handle.clone());
    update::keep_looking(handle.clone());
    let opened_by_the_system = std::env::args().any(|a| a == "--quiet");
    if opened_by_the_system && welcomed {
        window::show_in_dock(handle, false);
    } else {
        window::open(handle);
    }
    Ok(())
}

pub fn run() {
    let mut builder = tauri::Builder::default();
    if std::env::var_os("MADO_HOME").is_none() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| window::open(app)));
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--quiet"])))
        .invoke_handler(tauri::generate_handler![
            state::state,
            library::commands::put,
            library::commands::adjust,
            library::commands::follow,
            lock_screen::set_up_live,
            lock_screen::lock_now,
            library::commands::play,
            library::commands::like,
            library::commands::remove,
            library::commands::keep,
            library::commands::set_settings,
            library::commands::set_sound,
            files::bring_in,
            files::save_still,
            online::search,
            online::video_of,
            online::fetch,
            update::look_for_update,
            update::install_update,
            update::open_download_page
        ])
        .setup(start)
        .build(tauri::generate_context!())
        .expect("Mado could not start")
        .run(|app, event| match event {
            RunEvent::ExitRequested { code: None, api, .. } => {
                api.prevent_exit();
                window::show_in_dock(app, false);
            }
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => window::open(app),
            _ => {}
        });
}
