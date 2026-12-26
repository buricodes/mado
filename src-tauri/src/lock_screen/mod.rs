#[cfg(target_os = "macos")]
mod live;
#[cfg(not(target_os = "macos"))]
#[path = "none.rs"]
mod live;
mod pictures;
mod work;

pub use pictures::put_back_system_pictures;
pub use work::{Live, Lock, Work};

use crate::{
    library::{LockScreen, Side},
    log::report,
    state::{Mado, announce, on_main_thread, refresh},
    window,
};
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

pub fn show(app: &AppHandle) {
    let mado = app.state::<Mado>();
    let choice = mado.library().settings.lock_screen;
    if choice == LockScreen::LeaveAlone {
        mado.lock_screen.lock().unwrap().asked = None;
        return;
    }
    let locks = wanted(&mado, Side::Lock);
    let desktops = wanted(&mado, Side::Desktop);
    if locks.is_empty() {
        return;
    }
    let Some(moves) = mado.lock_screen.lock().unwrap().begin(choice, &locks, &desktops) else { return };
    let folder = mado.store.home.join("lockscreen");
    if moves { make_videos(app, folder, locks, desktops) } else { make_stills(app, folder, locks) }
}

fn wanted(mado: &Mado, side: Side) -> Vec<Lock> {
    let (library, is_night) = (mado.library().clone(), *mado.is_night.lock().unwrap());
    let displays = mado.displays.lock().unwrap();
    displays
        .iter()
        .filter_map(|display| {
            let (wallpaper, place) = library.shown(&display.id, side, is_night)?;
            Some(Lock { display: display.clone(), clip: mado.clip(wallpaper, place, &library.settings) })
        })
        .collect()
}

fn make_videos(app: &AppHandle, folder: PathBuf, locks: Vec<Lock>, desktops: Vec<Lock>) {
    let handle = app.clone();
    live::fill(folder, locks, desktops, move |result| {
        let has_worked = report("prepare the Lock Screen", result).is_some();
        handle.state::<Mado>().lock_screen.lock().unwrap().finish(has_worked);
        on_main_thread(&handle, announce);
    });
}

fn make_stills(app: &AppHandle, folder: PathBuf, locks: Vec<Lock>) {
    let handle = app.clone();
    live::make_stills(folder, locks, move |stills| {
        on_main_thread(&handle, |app| pictures::use_as_system_pictures(app, stills));
    });
}

pub fn check_live(app: &AppHandle) -> bool {
    let live = live::status();
    let screens_left = if live == Live::On { live::screens_left() } else { vec![] };
    app.state::<Mado>().lock_screen.lock().unwrap().notice(live, screens_left)
}

#[tauri::command]
pub fn set_up_live(app: AppHandle, wanted: bool) {
    app.state::<Mado>().lock_screen.lock().unwrap().is_setting_up = wanted;
    refresh(&app);
    if !wanted {
        return window::step_back(&app);
    }
    if !app.state::<Mado>().is_trial {
        live::open_wallpaper_settings();
    }
    window::step_aside(&app)
}

#[tauri::command]
pub fn lock_now(mado: State<Mado>) {
    if !mado.is_trial {
        live::lock_now()
    }
}
