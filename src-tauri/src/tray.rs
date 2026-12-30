use crate::{
    library::{Library, Side},
    log::report,
    state::{Mado, change},
    update, window,
};
use tauri::{
    AppHandle, Manager,
    image::Image,
    menu::{Menu, MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
};

fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let mado = app.state::<Mado>();
    let playing = mado.library().playing;
    let new_version = mado.update.lock().unwrap().ready.as_ref().map(|release| release.version.clone());
    let item = |id: &str, text: &str| MenuItemBuilder::with_id(id, text).build(app);
    let mut menu = MenuBuilder::new(app).item(&item("open", "Open Mado")?);
    if let Some(version) = new_version {
        menu = menu.item(&item("update", &format!("Update to Mado {version}"))?);
    }
    menu.separator()
        .item(&item("play", if playing { "Pause" } else { "Play" })?)
        .item(&item("next", "Next Wallpaper")?)
        .separator()
        .item(&item("quit", "Quit Mado")?)
        .build()
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id("mado")
        .icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
        .tooltip("Mado")
        .menu(&menu(app)?)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => window::open(app),
            "update" => {
                window::open(app);
                update::begin(app)
            }
            "play" => change(app, |l| l.playing = !l.playing),
            "next" => next(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

pub fn refresh(app: &AppHandle) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id("mado"), menu(app)) {
        report("update its menu", tray.set_menu(Some(menu)));
    }
}

fn next(app: &AppHandle) {
    let displays: Vec<String> = app.state::<Mado>().displays.lock().unwrap().iter().map(|d| d.id.clone()).collect();
    change(app, |library| {
        if let Some(id) = after_latest(library) {
            library.set(&displays, &[Side::Desktop], &id)
        }
    });
}

fn after_latest(library: &Library) -> Option<String> {
    let place = library.wallpapers.iter().position(|w| Some(&w.id) == library.latest.as_ref()).map_or(0, |p| p + 1);
    library.wallpapers.get(place % library.wallpapers.len().max(1)).map(|w| w.id.clone())
}
