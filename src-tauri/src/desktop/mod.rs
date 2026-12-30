pub mod rest;

use crate::{library::Side, player, state::Mado};
use rest::Reason;
use std::collections::HashMap;
use tauri::{AppHandle, Manager};

pub fn show(app: &AppHandle) {
    let mado = app.state::<Mado>();
    let displays = player::displays();
    player::keep_only(&displays);
    let (library, is_night) = (mado.library().clone(), *mado.is_night.lock().unwrap());
    for display in &displays {
        let Some((wallpaper, place)) = library.shown(&display.id, Side::Desktop, is_night) else { continue };
        player::show(display, &mado.clip(wallpaper, place, &library.settings), library.settings.fade_seconds);
    }
    *mado.displays.lock().unwrap() = displays;
}

pub fn look_around(app: &AppHandle) -> bool {
    let mado = app.state::<Mado>();
    let (displays, windows, power) =
        (mado.displays.lock().unwrap().clone(), player::windows(), *mado.power.lock().unwrap());
    let covered: Vec<bool> = displays.iter().map(|d| rest::is_covered(d.at, &windows)).collect();
    let any = covered.contains(&true);
    let (resting, loudness): (HashMap<String, Reason>, f32) = {
        let library = mado.library();
        let resting = displays
            .iter()
            .zip(&covered)
            .filter_map(|(d, c)| {
                Some((d.id.clone(), rest::reason(library.playing, &library.settings, power, *c, any)?))
            })
            .collect();
        (resting, if library.settings.sound { library.settings.volume } else { 0.0 })
    };
    for display in &displays {
        player::rest(&display.id, resting.contains_key(&display.id));
    }
    let awake: Vec<&str> = displays.iter().map(|d| d.id.as_str()).filter(|id| !resting.contains_key(*id)).collect();
    player::hear(&awake, loudness);
    let mut last = mado.resting.lock().unwrap();
    let changed = *last != resting;
    *last = resting;
    changed
}
