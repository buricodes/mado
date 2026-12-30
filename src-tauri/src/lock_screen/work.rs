use super::live;
use crate::{
    library::LockScreen,
    player::{Clip, Display},
};
use serde::Serialize;

#[derive(Clone, PartialEq, Debug)]
pub struct Lock {
    pub display: Display,
    pub clip: Clip,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Live {
    #[default]
    Unsupported,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    NotChosen,
    On,
}

#[derive(Default)]
pub struct Work {
    pub live: Live,
    pub screens_left: Vec<String>,
    pub is_waiting_for_screens: bool,
    pub is_setting_up: bool,
    pub is_making: bool,
    pub asked: Option<(bool, Vec<Lock>, Vec<Lock>)>,
}

impl Work {
    pub fn new() -> Self {
        Self { live: live::status(), ..Self::default() }
    }

    pub fn begin(&mut self, choice: LockScreen, locks: &[Lock], desktops: &[Lock]) -> Option<bool> {
        let moves = choice == LockScreen::Moving && (self.live == Live::On || self.is_setting_up);
        let wanted = Some((moves, locks.to_vec(), if moves { desktops.to_vec() } else { vec![] }));
        if self.asked == wanted {
            return None;
        }
        self.asked = wanted;
        self.is_making = moves;
        Some(moves)
    }

    pub fn finish(&mut self, has_worked: bool) {
        self.is_making = false;
        if !has_worked {
            self.asked = None;
        }
    }

    pub fn screens_have_settled(&mut self, moved: bool) -> bool {
        std::mem::replace(&mut self.is_waiting_for_screens, moved) && !moved
    }

    pub fn notice(&mut self, live: Live, screens_left: Vec<String>) -> bool {
        if self.live == live && self.screens_left == screens_left {
            return false;
        }
        self.live = live;
        self.screens_left = screens_left;
        if live == Live::On && self.screens_left.is_empty() {
            self.is_setting_up = false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moves(live: Live, is_setting_up: bool, choice: LockScreen) -> Option<bool> {
        Work { live, is_setting_up, ..Work::default() }.begin(choice, &[], &[])
    }

    #[test]
    fn the_lock_screen_moves_only_once_mado_live_is_on() {
        assert_eq!(moves(Live::On, false, LockScreen::Moving), Some(true));
        assert_eq!(moves(Live::NotChosen, false, LockScreen::Moving), Some(false));
        assert_eq!(moves(Live::NotChosen, true, LockScreen::Moving), Some(true));
        assert_eq!(moves(Live::On, false, LockScreen::Still), Some(false));
    }

    #[test]
    fn the_same_lock_screen_is_made_once_unless_it_failed() {
        let mut work = Work { live: Live::On, ..Work::default() };
        assert!(work.begin(LockScreen::Moving, &[], &[]).is_some());
        assert!(work.begin(LockScreen::Moving, &[], &[]).is_none());
        work.finish(false);
        assert!(work.begin(LockScreen::Moving, &[], &[]).is_some());
    }

    #[test]
    fn setting_up_ends_when_every_screen_has_mado_live() {
        let mut work = Work { live: Live::NotChosen, is_setting_up: true, ..Work::default() };
        assert!(work.notice(Live::On, vec!["tall".into()]) && work.is_setting_up);
        assert!(work.notice(Live::On, vec![]) && !work.is_setting_up);
        assert!(!work.notice(Live::On, vec![]));
    }

    #[test]
    fn a_screen_that_is_still_waking_up_is_left_to_settle() {
        let mut work = Work::default();
        let moved = [true, true, false, false];
        assert_eq!(moved.map(|m| work.screens_have_settled(m)), [false, false, true, false]);
    }
}
