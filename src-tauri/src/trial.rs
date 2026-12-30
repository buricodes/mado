use crate::{
    log::report,
    player,
    state::{Mado, on_main_thread},
};
use serde_json::Value;
use std::{env, fs};
use tauri::{AppHandle, Manager};

pub fn run_test_script(app: &AppHandle) {
    let mado = app.state::<Mado>();
    if !mado.is_trial {
        return;
    }
    if fs::remove_file(mado.store.home.join("knock")).is_ok() {
        on_main_thread(app, |_| player::knock_out_of_place());
    }
    let file = mado.store.home.join("test.js");
    if let (Some(window), Ok(script)) = (app.get_webview_window("main"), fs::read_to_string(&file)) {
        report("tidy the test script", fs::remove_file(&file));
        report("run the test script", window.eval(script));
    }
}

pub fn pretend_release() -> Option<Value> {
    let file = env::var_os("MADO_HOME").map(std::path::PathBuf::from)?.join("release.json");
    serde_json::from_slice(&fs::read(file).ok()?).ok()
}
