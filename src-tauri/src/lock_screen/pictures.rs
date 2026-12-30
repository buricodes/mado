use crate::{
    log::report,
    player,
    state::{Mado, on_main_thread},
};
use std::{collections::HashMap, mem, path::PathBuf};
use tauri::{AppHandle, Manager};

pub(super) fn use_as_system_pictures(app: &AppHandle, stills: Vec<(String, PathBuf)>) {
    let mado = app.state::<Mado>();
    if mado.is_trial {
        return;
    }
    let mut before = HashMap::new();
    for (display, still) in stills {
        let current = player::system_picture(&display);
        if current.as_ref() == Some(&still) {
            continue;
        }
        if let Some(picture) = current.filter(|p| !p.starts_with(&mado.store.home)) {
            before.insert(display.clone(), picture.to_string_lossy().into_owned());
        }
        player::set_system_picture(&display, &still);
    }
    if before.is_empty() {
        return;
    }
    let mut library = mado.library();
    library.before_mado.extend(before);
    report("remember the earlier pictures", mado.store.save(&library));
}

pub fn put_back_system_pictures(app: &AppHandle) {
    let before = mem::take(&mut app.state::<Mado>().library().before_mado);
    on_main_thread(app, move |_| {
        for (display, picture) in before {
            player::set_system_picture(&display, picture.as_ref());
        }
    });
}
