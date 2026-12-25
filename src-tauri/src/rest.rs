//! When a wallpaper should stand still to save power.

use crate::library::{OnBattery, Settings, WhenCovered};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }

impl Rect {
    fn holds(&self, x: f64, y: f64) -> bool { x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Power { pub on_battery: bool, pub level: f32 }

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason { You, Covered, Battery }

const COLUMNS: usize = 24;
const ROWS: usize = 14;
const LOW_BATTERY: f32 = 20.0;

/// True when windows hide the whole display. The top strip is skipped: a sliver beside the menu bar isn't worth playing for.
pub fn is_covered(display: Rect, windows: &[Rect]) -> bool {
    (1..ROWS).all(|row| (0..COLUMNS).all(|column| {
        let x = display.x + (column as f64 + 0.5) / COLUMNS as f64 * display.w;
        let y = display.y + (row as f64 + 0.5) / ROWS as f64 * display.h;
        windows.iter().any(|w| w.holds(x, y))
    }))
}

pub fn reason(playing: bool, settings: &Settings, power: Power, covered: bool, any_covered: bool) -> Option<Reason> {
    if !playing { return Some(Reason::You) }
    let hidden = match settings.when_covered {
        WhenCovered::PauseThatDisplay => covered,
        WhenCovered::PauseAll => any_covered,
        WhenCovered::KeepPlaying => false,
    };
    if hidden { return Some(Reason::Covered) }
    let saving = power.on_battery && match settings.on_battery {
        OnBattery::PauseWhenLow => power.level < LOW_BATTERY,
        OnBattery::Pause => true,
        OnBattery::KeepPlaying => false,
    };
    saving.then_some(Reason::Battery)
}

pub fn read_power() -> Power {
    use starship_battery::{Manager, State, units::ratio::percent};
    let battery = Manager::new().ok().and_then(|m| m.batteries().ok()?.next()?.ok());
    battery.map(|b| Power { on_battery: b.state() == State::Discharging, level: b.state_of_charge().get::<percent>() }).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCREEN: Rect = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };

    #[test]
    fn a_maximised_window_covers_but_a_small_one_does_not() {
        assert!(is_covered(SCREEN, &[Rect { x: 0.0, y: 38.0, w: 1920.0, h: 1042.0 }]));
        assert!(!is_covered(SCREEN, &[Rect { x: 200.0, y: 100.0, w: 900.0, h: 700.0 }]));
        assert!(!is_covered(SCREEN, &[]));
    }

    #[test]
    fn two_windows_side_by_side_cover_together() {
        let half = |x| Rect { x, y: 0.0, w: 960.0, h: 1080.0 };
        assert!(is_covered(SCREEN, &[half(0.0), half(960.0)]));
        assert!(!is_covered(SCREEN, &[half(0.0)]));
    }

    #[test]
    fn rests_only_on_the_covered_display_by_default() {
        let (settings, power) = (Settings::default(), Power::default());
        assert_eq!(reason(true, &settings, power, true, true), Some(Reason::Covered));
        assert_eq!(reason(true, &settings, power, false, true), None);
        assert_eq!(reason(false, &settings, power, false, false), Some(Reason::You));
    }

    #[test]
    fn rests_on_a_low_battery_but_not_while_charging() {
        let settings = Settings::default();
        assert_eq!(reason(true, &settings, Power { on_battery: true, level: 12.0 }, false, false), Some(Reason::Battery));
        assert_eq!(reason(true, &settings, Power { on_battery: true, level: 80.0 }, false, false), None);
        assert_eq!(reason(true, &settings, Power { on_battery: false, level: 12.0 }, false, false), None);
    }
}
