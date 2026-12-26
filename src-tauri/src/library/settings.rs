use serde::{Deserialize, Deserializer, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum OnBattery {
    #[default]
    PauseWhenLow,
    Pause,
    KeepPlaying,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum WhenCovered {
    #[default]
    PauseThatDisplay,
    PauseAll,
    KeepPlaying,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum LockScreen {
    #[default]
    Moving,
    Still,
    LeaveAlone,
}

fn lock_screen<'de, D: Deserializer<'de>>(from: D) -> Result<LockScreen, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Wanted(bool),
        Choice(LockScreen),
    }
    Ok(match Saved::deserialize(from)? {
        Saved::Wanted(true) => LockScreen::Moving,
        Saved::Wanted(false) => LockScreen::LeaveAlone,
        Saved::Choice(choice) => choice,
    })
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub open_at_login: bool,
    pub on_battery: OnBattery,
    pub when_covered: WhenCovered,
    pub sound: bool,
    pub volume: f32,
    pub speed: f32,
    pub fade_seconds: f64,
    #[serde(alias = "setSystemPicture", deserialize_with = "lock_screen")]
    pub lock_screen: LockScreen,
    pub look_for_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            open_at_login: true,
            on_battery: OnBattery::default(),
            when_covered: WhenCovered::default(),
            sound: false,
            volume: 0.5,
            speed: 1.0,
            fade_seconds: 1.2,
            lock_screen: LockScreen::default(),
            look_for_updates: true,
        }
    }
}
