use crate::{log::report, state::Mado};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

pub fn open_at_login(app: &AppHandle, wanted: bool) {
    if app.state::<Mado>().is_trial || cfg!(debug_assertions) {
        return;
    }
    let login = app.autolaunch();
    let result = if wanted {
        login.enable()
    } else if login.is_enabled().unwrap_or(false) {
        login.disable()
    } else {
        Ok(())
    };
    report("change opening at login", result);
}
