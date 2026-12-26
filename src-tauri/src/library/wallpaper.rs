use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Video,
    Picture,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Origin {
    Starter,
    Saved,
    Own,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum Movement {
    #[default]
    Still,
    Drift,
    Snow,
    Rain,
    Mist,
    Stars,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Wallpaper {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub origin: Origin,
    pub file: String,
    pub still: String,
    #[serde(default)]
    pub thumb: String,
    #[serde(default)]
    pub credit: String,
    #[serde(default)]
    pub movement: Movement,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub end: f64,
    #[serde(default)]
    pub liked: bool,
}
