#[cfg(target_os = "macos")]
mod install;
#[cfg(not(target_os = "macos"))]
#[path = "none.rs"]
mod install;
mod release;

use crate::{
    log::report,
    online::web,
    state::{Mado, announce, now, on_main_thread},
};
use release::{Release, is_newer};
use serde_json::Value;
use std::{fs, mem, thread, time::Duration};
use tauri::{AppHandle, Emitter, Manager};

const LATEST: &str = "https://api.github.com/repos/buricodes/mado/releases/latest";
const DAY: u64 = 24 * 60 * 60;
const HOUR: Duration = Duration::from_secs(60 * 60);
const SETTLE: Duration = Duration::from_secs(20);

#[derive(Default)]
pub struct Update {
    pub ready: Option<Release>,
    pub is_installing: bool,
}

fn ask() -> Result<Option<Release>, String> {
    #[cfg(debug_assertions)]
    if let Some(answer) = crate::trial::pretend_release() {
        return Ok(release::read(&answer, "http://127.0.0.1"));
    }
    let answer: Value = web::ask(LATEST, &[])?;
    Ok(release::read_official(&answer))
}

fn look(app: &AppHandle) -> Result<bool, String> {
    let have = app.package_info().version.to_string();
    let found = ask()?.filter(|release| is_newer(&release.version, &have));
    let is_ready = found.is_some();
    let mado = app.state::<Mado>();
    let changed = {
        let mut update = mado.update.lock().unwrap();
        let changed = update.ready != found;
        update.ready = found;
        changed
    };
    if changed {
        on_main_thread(app, announce);
    }
    Ok(is_ready)
}

pub fn keep_looking(app: AppHandle) {
    if !cfg!(target_os = "macos") || app.state::<Mado>().is_trial {
        return;
    }
    thread::spawn(move || {
        let mut looked = 0;
        thread::sleep(SETTLE);
        loop {
            let is_wanted = app.state::<Mado>().library().settings.look_for_updates;
            if is_wanted && now() >= looked + DAY && report("look for a new version", look(&app)).is_some() {
                looked = now();
            }
            thread::sleep(HOUR);
        }
    });
}

fn fetch_and_install(app: &AppHandle, release: &Release) -> Result<(), String> {
    let folder = app.state::<Mado>().store.home.join("update");
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let download = folder.join("Mado.dmg");
    let installed = web::download(&release.file, &download, |part| {
        report("show its progress", app.emit("updating", part));
    })
    .and_then(|()| install::install(&download, release));
    report("tidy after updating", fs::remove_dir_all(&folder));
    install::open_after_quitting(&installed?)
}

pub fn begin(app: &AppHandle) {
    let mado = app.state::<Mado>();
    let release = {
        let mut update = mado.update.lock().unwrap();
        let Some(release) = update.ready.clone() else { return };
        if mem::replace(&mut update.is_installing, true) {
            return;
        }
        release
    };
    announce(app);
    let app = app.clone();
    thread::spawn(move || {
        if report("update itself", fetch_and_install(&app, &release)).is_some() {
            return app.exit(0);
        }
        app.state::<Mado>().update.lock().unwrap().is_installing = false;
        on_main_thread(&app, announce);
        report("say it could not update", app.emit("updateFailed", ()));
    });
}

#[tauri::command(async)]
pub fn look_for_update(app: AppHandle) -> Result<bool, String> {
    look(&app)
}

#[tauri::command]
pub fn install_update(app: AppHandle) {
    begin(&app)
}

#[tauri::command]
pub fn open_download_page() {
    #[cfg(target_os = "macos")]
    report("open the download page", std::process::Command::new("/usr/bin/open").arg(release::PAGE).spawn());
}
