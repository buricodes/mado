use crate::{
    desktop::{self, rest},
    lock_screen,
    log::report,
    player,
    state::{Mado, announce, now, on_main_thread, refresh},
};
use chrono::Timelike;
use std::{mem, thread, time::Duration};
use tauri::{AppHandle, Manager};

const LOOK_AGAIN: Duration = Duration::from_secs(2);

const LOOKS_PER_SLOW_CHECK: u32 = 10;

const NIGHT_STARTS: u32 = 19;

const NIGHT_ENDS: u32 = 7;

pub fn is_night_now() -> bool {
    !(NIGHT_ENDS..NIGHT_STARTS).contains(&chrono::Local::now().hour())
}

pub fn keep_watch(app: AppHandle) {
    thread::spawn(move || {
        for look in (0..LOOKS_PER_SLOW_CHECK).cycle() {
            let is_slow_check = look == 0;
            if is_slow_check {
                *app.state::<Mado>().power.lock().unwrap() = rest::read_power();
            }
            if time_to_change(&app) {
                refresh(&app);
            }
            on_main_thread(&app, move |app| check_screens(app, is_slow_check));
            #[cfg(debug_assertions)]
            crate::trial::run_test_script(&app);
            thread::sleep(LOOK_AGAIN);
        }
    });
}

fn check_screens(app: &AppHandle, is_slow_check: bool) {
    let mado = app.state::<Mado>();
    let plugged_or_moved = player::displays() != *mado.displays.lock().unwrap();
    let is_setting_up = mado.lock_screen.lock().unwrap().is_setting_up;
    let live_changed = (is_slow_check || is_setting_up) && lock_screen::check_live(app);
    if plugged_or_moved {
        desktop::show(app);
    }
    let have_settled = mado.lock_screen.lock().unwrap().screens_have_settled(plugged_or_moved);
    if have_settled || live_changed {
        lock_screen::show(app);
    }
    player::stay_in_place();
    if desktop::look_around(app) || plugged_or_moved || live_changed {
        announce(app);
    }
}

fn time_to_change(app: &AppHandle) -> bool {
    let mado = app.state::<Mado>();
    let is_night = is_night_now();
    let night_changed = mem::replace(&mut *mado.is_night.lock().unwrap(), is_night) != is_night;
    let mut library = mado.library();
    let turned = library.playing && library.turn(now());
    if turned {
        report("save", mado.store.save(&library));
    }
    night_changed || turned
}
