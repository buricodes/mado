use super::wallpaper::{Origin, Wallpaper};
#[cfg(any(target_os = "macos", test))]
use crate::geometry::Rect;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(default)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Default for Place {
    fn default() -> Self {
        Self { x: 0.5, y: 0.5, zoom: 1.0 }
    }
}

impl Place {
    #[cfg(any(target_os = "macos", test))]
    pub fn frame(&self, wallpaper: (f64, f64), screen: (f64, f64)) -> Rect {
        let scale = (screen.0 / wallpaper.0).max(screen.1 / wallpaper.1) * self.zoom.clamp(1.0, 4.0);
        let (w, h) = (wallpaper.0 * scale, wallpaper.1 * scale);
        Rect { x: (screen.0 - w) * self.x.clamp(0.0, 1.0), y: (screen.1 - h) * self.y.clamp(0.0, 1.0), w, h }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Desktop,
    Lock,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum Plan {
    #[default]
    Always,
    HalfHour,
    Hour,
    Day,
    DayAndNight,
}

impl Plan {
    pub fn seconds(self) -> Option<u64> {
        match self {
            Plan::HalfHour => Some(30 * 60),
            Plan::Hour => Some(60 * 60),
            Plan::Day => Some(24 * 60 * 60),
            Plan::Always | Plan::DayAndNight => None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum Pool {
    #[default]
    All,
    Liked,
    Own,
}

impl Pool {
    pub fn holds(self, wallpaper: &Wallpaper) -> bool {
        match self {
            Pool::All => true,
            Pool::Liked => wallpaper.liked,
            Pool::Own => wallpaper.origin == Origin::Own,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Spot {
    pub wallpaper: String,
    pub plan: Plan,
    pub pool: Pool,
    pub night: Option<String>,
    pub turned: u64,
    pub places: HashMap<String, Place>,
}

impl Spot {
    pub fn of(wallpaper: &str) -> Self {
        Self { wallpaper: wallpaper.into(), ..Self::default() }
    }

    pub fn now(&self, is_night: bool) -> &str {
        match &self.night {
            Some(night) if is_night && self.plan == Plan::DayAndNight => night,
            _ => &self.wallpaper,
        }
    }
}

pub fn spots<'de, D: Deserializer<'de>>(from: D) -> Result<HashMap<String, Spot>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Id(String),
        Spot(Spot),
    }
    let saved = HashMap::<String, Saved>::deserialize(from)?;
    Ok(saved
        .into_iter()
        .map(|(display, s)| {
            (
                display,
                match s {
                    Saved::Id(id) => Spot::of(&id),
                    Saved::Spot(spot) => spot,
                },
            )
        })
        .collect())
}
