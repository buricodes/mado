use super::SMALLEST;
use crate::{
    geometry::Rect,
    log::report,
    player,
    state::{Mado, on_main_thread},
};
use std::{thread, time::Duration};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Size, WebviewWindow};

const CARD: (f64, f64) = (380.0, 410.0);
const GAP: f64 = 16.0;
const TIME_TO_OPEN: Duration = Duration::from_millis(1000);

fn beside(front: Rect, screen: Rect) -> (f64, f64) {
    let (w, h) = CARD;
    let lowest = screen.y + screen.h - h - GAP;
    let right = front.x + front.w + GAP;
    let left = front.x - w - GAP;
    if right + w <= screen.x + screen.w {
        return (right, front.y.min(lowest));
    }
    if left >= screen.x {
        return (left, front.y.min(lowest));
    }
    (screen.x + screen.w - w - GAP, lowest)
}

fn frame(window: &WebviewWindow) -> tauri::Result<Rect> {
    let scale = window.scale_factor()?;
    let at = window.outer_position()?.to_logical::<f64>(scale);
    let size = window.inner_size()?.to_logical::<f64>(scale);
    Ok(Rect { x: at.x, y: at.y, w: size.width, h: size.height })
}

fn place(window: &WebviewWindow, frame: Rect, smallest: Option<(f64, f64)>, stays_in_front: bool) -> tauri::Result<()> {
    window.set_min_size(smallest.map(|(w, h)| Size::Logical(LogicalSize::new(w, h))))?;
    window.set_size(LogicalSize::new(frame.w, frame.h))?;
    window.set_position(LogicalPosition::new(frame.x, frame.y))?;
    window.set_always_on_top(stays_in_front)
}

fn shrink(app: &AppHandle) {
    let mado = app.state::<Mado>();
    if !mado.lock_screen.lock().unwrap().is_setting_up {
        return;
    }
    let (Some(window), Some(front)) = (app.get_webview_window("main"), player::windows().into_iter().next()) else {
        return;
    };
    let displays = mado.displays.lock().unwrap();
    let middle = (front.x + front.w / 2.0, front.y + front.h / 2.0);
    let Some(display) = displays.iter().find(|d| d.at.holds(middle.0, middle.1)).or(displays.first()) else { return };
    let Some(before) = report("measure its window", frame(&window)) else { return };
    mado.window_before.lock().unwrap().get_or_insert(before);
    let (x, y) = beside(front, display.at);
    report("move its window aside", place(&window, Rect { x, y, w: CARD.0, h: CARD.1 }, None, true));
}

pub fn step_aside(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(TIME_TO_OPEN);
        on_main_thread(&app, shrink);
    });
}

pub fn step_back(app: &AppHandle) {
    let Some(before) = app.state::<Mado>().window_before.lock().unwrap().take() else { return };
    if let Some(window) = app.get_webview_window("main") {
        report("put its window back", place(&window, before, Some(SMALLEST), false).and_then(|()| window.set_focus()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect { x: 0.0, y: 0.0, w: 1512.0, h: 982.0 };

    #[test]
    fn the_card_never_covers_the_settings_when_there_is_room() {
        let settings = |x| Rect { x, y: 60.0, w: 723.0, h: 872.0 };
        assert_eq!(beside(settings(53.0), SCREEN), (792.0, 60.0));
        assert_eq!(beside(settings(700.0), SCREEN), (304.0, 60.0));
    }

    #[test]
    fn the_card_stays_on_the_screen_when_there_is_no_room() {
        let (x, y) = beside(Rect { x: 300.0, y: 900.0, w: 900.0, h: 80.0 }, SCREEN);
        assert_eq!((x, y), (1116.0, 556.0));
    }
}
