pub mod commands;
mod settings;
mod spot;
mod store;
#[cfg(test)]
mod tests;
mod wallpaper;

pub use settings::{LockScreen, OnBattery, Settings, WhenCovered};
pub use spot::{Place, Plan, Side, Spot};
pub use store::Store;
pub use wallpaper::{Kind, Movement, Origin, Wallpaper};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Library {
    pub wallpapers: Vec<Wallpaper>,
    #[serde(deserialize_with = "spot::spots")]
    pub showing: HashMap<String, Spot>,
    pub lock: HashMap<String, Spot>,
    pub latest: Option<String>,
    pub playing: bool,
    pub welcomed: bool,
    pub settings: Settings,
    pub before_mado: HashMap<String, String>,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            wallpapers: vec![],
            showing: HashMap::new(),
            lock: HashMap::new(),
            latest: None,
            playing: true,
            welcomed: false,
            settings: Settings::default(),
            before_mado: HashMap::new(),
        }
    }
}

impl Library {
    pub fn find(&self, id: &str) -> Option<&Wallpaper> {
        self.wallpapers.iter().find(|w| w.id == id)
    }

    pub fn spot(&self, display: &str, side: Side) -> Spot {
        let own = if side == Side::Lock { self.lock.get(display) } else { None };
        own.or(self.showing.get(display))
            .cloned()
            .unwrap_or_else(|| Spot::of(self.latest.as_deref().unwrap_or_default()))
    }

    pub fn shown(&self, display: &str, side: Side, is_night: bool) -> Option<(&Wallpaper, Place)> {
        let spot = self.spot(display, side);
        let wallpaper = self.find(spot.now(is_night)).or_else(|| self.find(self.latest.as_deref()?))?;
        Some((wallpaper, spot.places.get(&wallpaper.id).copied().unwrap_or_default()))
    }

    fn side(&mut self, side: Side) -> &mut HashMap<String, Spot> {
        if side == Side::Lock { &mut self.lock } else { &mut self.showing }
    }

    pub fn set(&mut self, displays: &[String], sides: &[Side], wallpaper: &str) {
        if self.find(wallpaper).is_none() {
            return;
        }
        for &side in sides {
            for display in displays {
                let places = self.spot(display, side).places;
                self.side(side).insert(display.clone(), Spot { places, ..Spot::of(wallpaper) });
            }
        }
        if sides.contains(&Side::Desktop) {
            self.latest = Some(wallpaper.to_string());
        }
        self.playing = true;
    }

    pub fn adjust(&mut self, display: &str, side: Side, mut spot: Spot, now: u64) {
        if self.find(&spot.wallpaper).is_none() {
            return;
        }
        let before = self.spot(display, side);
        if (spot.plan, &spot.wallpaper) != (before.plan, &before.wallpaper) {
            spot.turned = now;
        }
        self.side(side).insert(display.into(), spot);
    }

    pub fn turn(&mut self, now: u64) -> bool {
        let wallpapers = &self.wallpapers;
        let mut moved = false;
        for spot in self.showing.values_mut().chain(self.lock.values_mut()) {
            let Some(wait) = spot.plan.seconds() else { continue };
            if now < spot.turned + wait {
                continue;
            }
            let at = wallpapers.iter().position(|w| w.id == spot.wallpaper).map_or(0, |p| p + 1);
            let next = wallpapers.iter().cycle().skip(at).take(wallpapers.len()).find(|w| spot.pool.holds(w));
            if let Some(next) = next {
                spot.wallpaper = next.id.clone();
            }
            spot.turned = now;
            moved = true;
        }
        moved
    }

    pub fn remove(&mut self, id: &str) -> Option<Wallpaper> {
        let place = self.wallpapers.iter().position(|w| w.id == id)?;
        let removed = self.wallpapers.remove(place);
        for list in [&mut self.showing, &mut self.lock] {
            list.retain(|_, spot| spot.wallpaper != id);
            for spot in list.values_mut() {
                spot.places.remove(id);
                if spot.night.as_deref() == Some(id) {
                    (spot.night, spot.plan) = (None, Plan::Always);
                }
            }
        }
        if self.latest.as_deref() == Some(id) {
            self.latest = self.wallpapers.first().map(|w| w.id.clone());
        }
        Some(removed)
    }
}
