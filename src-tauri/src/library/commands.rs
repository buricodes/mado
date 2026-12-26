use super::{Library, LockScreen, Origin, Settings, Side, Spot, Wallpaper};
use crate::{
    desktop, lock_screen, login,
    state::{Mado, change, now, on_main_thread},
};
use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn put(app: AppHandle, displays: Vec<String>, sides: Vec<Side>, wallpaper: String) {
    change(&app, |l| {
        l.set(&displays, &sides, &wallpaper);
        l.welcomed = true;
    })
}

#[tauri::command]
pub fn adjust(app: AppHandle, display: String, side: Side, spot: Spot, is_final: bool) {
    if is_final {
        return change(&app, |l| l.adjust(&display, side, spot, now()));
    }
    app.state::<Mado>().library().adjust(&display, side, spot, now());
    on_main_thread(&app, desktop::show);
}

#[tauri::command]
pub fn follow(app: AppHandle, display: String) {
    change(&app, |l| {
        l.lock.remove(&display);
    })
}

#[tauri::command]
pub fn play(app: AppHandle, playing: bool) {
    change(&app, |l| l.playing = playing)
}

#[tauri::command]
pub fn like(app: AppHandle, id: String, liked: bool) {
    change(&app, |l| {
        if let Some(w) = l.wallpapers.iter_mut().find(|w| w.id == id) {
            w.liked = liked
        }
    })
}

#[tauri::command]
pub fn remove(app: AppHandle, id: String) {
    change(&app, |l| {
        l.remove(&id);
    })
}

#[tauri::command]
pub fn keep(app: AppHandle, wallpaper: Wallpaper) {
    change(&app, |l| match l.wallpapers.iter_mut().find(|w| w.id == wallpaper.id) {
        Some(old) => *old = wallpaper,
        None if wallpaper.origin != Origin::Starter => l.wallpapers.insert(0, wallpaper),
        None => l.wallpapers.push(wallpaper),
    })
}

#[tauri::command]
pub fn set_settings(app: AppHandle, settings: Settings) {
    login::open_at_login(&app, settings.open_at_login);
    let gives_back = settings.lock_screen == LockScreen::LeaveAlone
        && app.state::<Mado>().library().settings.lock_screen != LockScreen::LeaveAlone;
    if gives_back {
        lock_screen::put_back_system_pictures(&app);
    }
    change(&app, |l| l.settings = settings)
}

#[tauri::command]
pub fn set_sound(app: AppHandle, sound: bool, volume: f32, is_final: bool) {
    let edit = move |l: &mut Library| {
        l.settings.sound = sound;
        l.settings.volume = volume.clamp(0.0, 1.0);
    };
    if is_final {
        return change(&app, edit);
    }
    edit(&mut app.state::<Mado>().library());
    on_main_thread(&app, |app| {
        desktop::look_around(app);
    });
}
