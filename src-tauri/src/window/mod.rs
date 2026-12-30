mod aside;

pub use aside::{step_aside, step_back};

use crate::log::report;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const SMALLEST: (f64, f64) = (1040.0, 700.0);

pub fn show_in_dock(app: &AppHandle, wanted: bool) {
    #[cfg(target_os = "macos")]
    report(
        "change its Dock icon",
        app.set_activation_policy(if wanted {
            tauri::ActivationPolicy::Regular
        } else {
            tauri::ActivationPolicy::Accessory
        }),
    );
    #[cfg(not(target_os = "macos"))]
    let _ = (app, wanted);
}

pub fn open(app: &AppHandle) {
    show_in_dock(app, true);
    if let Some(window) = app.get_webview_window("main") {
        let shown = window.unminimize().and_then(|()| window.show()).and_then(|()| window.set_focus());
        report("bring its window forward", shown);
        return;
    }
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
        .title("Mado")
        .inner_size(1260.0, 788.0)
        .min_inner_size(SMALLEST.0, SMALLEST.1)
        .center()
        .transparent(true);
    #[cfg(target_os = "macos")]
    let window = window
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(tauri::LogicalPosition::new(22.0, 36.0))
        .effects(tauri::utils::config::WindowEffectsConfig {
            effects: vec![tauri::window::Effect::HudWindow],
            state: Some(tauri::window::EffectState::Active),
            ..Default::default()
        });
    #[cfg(not(target_os = "macos"))]
    let window = window.decorations(false);
    report("open its window", window.build());
}
