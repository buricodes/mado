use super::{spot::Pool, *};
use std::fs;

fn wallpaper(id: &str) -> Wallpaper {
    Wallpaper {
        id: id.into(),
        name: id.into(),
        kind: Kind::Video,
        origin: Origin::Own,
        file: format!("{id}.mp4"),
        still: format!("{id}.jpg"),
        thumb: String::new(),
        credit: String::new(),
        movement: Movement::Still,
        start: 0.0,
        end: 0.0,
        liked: false,
    }
}

fn store(name: &str) -> Store {
    let home = std::env::temp_dir().join(format!("mado-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    Store::open(home).unwrap()
}

fn two_displays() -> Library {
    let mut library =
        Library { wallpapers: vec![wallpaper("a"), wallpaper("b"), wallpaper("c")], ..Library::default() };
    library.set(&["left".into()], &[Side::Desktop], "a");
    library.set(&["right".into()], &[Side::Desktop], "b");
    library
}

fn on(library: &Library, display: &str, side: Side) -> String {
    library.shown(display, side, false).unwrap().0.id.clone()
}

#[test]
fn every_display_is_remembered_after_a_restart() {
    let store = store("restart");
    store.save(&two_displays()).unwrap();
    let next_day = store.load();
    assert_eq!(on(&next_day, "left", Side::Desktop), "a");
    assert_eq!(on(&next_day, "right", Side::Desktop), "b");
    assert!(next_day.playing && next_day.settings.open_at_login);
}

#[test]
fn a_damaged_file_falls_back_to_the_previous_save() {
    let store = store("damaged");
    store.save(&two_displays()).unwrap();
    store.save(&two_displays()).unwrap();
    fs::write(store.home.join("library.json"), "{\"wallpap").unwrap();
    assert_eq!(on(&store.load(), "left", Side::Desktop), "a");
}

#[test]
fn a_new_display_gets_the_latest_wallpaper() {
    assert_eq!(on(&two_displays(), "never seen", Side::Desktop), "b");
}

#[test]
fn removing_a_wallpaper_never_leaves_a_display_pointing_at_it() {
    let mut library = two_displays();
    library.adjust("left", Side::Lock, Spot { plan: Plan::DayAndNight, night: Some("b".into()), ..Spot::of("a") }, 0);
    library.remove("b");
    assert_eq!(on(&library, "right", Side::Desktop), "a");
    assert_eq!(library.shown("left", Side::Lock, true).unwrap().0.id, "a");
}

#[test]
fn a_library_from_an_older_version_still_opens() {
    let store = store("older");
    fs::write(store.home.join("library.json"), r#"{"showing":{"left":"a"},"settings":{"setSystemPicture":false}}"#)
        .unwrap();
    let library = store.load();
    assert_eq!(library.showing["left"].wallpaper, "a");
    assert_eq!(library.settings.lock_screen, LockScreen::LeaveAlone);
}

#[test]
fn a_lock_screen_follows_its_desktop_until_it_gets_its_own() {
    let mut library = two_displays();
    assert_eq!(on(&library, "left", Side::Lock), "a");
    library.set(&["left".into()], &[Side::Lock], "c");
    assert_eq!((on(&library, "left", Side::Desktop), on(&library, "left", Side::Lock)), ("a".into(), "c".into()));
    assert_eq!(on(&library, "right", Side::Lock), "b");
}

#[test]
fn a_changing_screen_moves_on_when_its_time_is_up() {
    let mut library = two_displays();
    library.adjust("left", Side::Desktop, Spot { plan: Plan::Hour, ..Spot::of("a") }, 1000);
    assert!(!library.turn(1000 + 3599));
    assert!(library.turn(1000 + 3600));
    assert_eq!((on(&library, "left", Side::Desktop), on(&library, "right", Side::Desktop)), ("b".into(), "b".into()));
    for _ in 0..2 {
        library.turn(u64::MAX / 2);
        library.showing.get_mut("left").unwrap().turned = 0;
    }
    assert_eq!(on(&library, "left", Side::Desktop), "a");
}

#[test]
fn only_liked_wallpapers_are_picked_when_asked() {
    let mut library = two_displays();
    library.wallpapers[2].liked = true;
    library.adjust("left", Side::Desktop, Spot { plan: Plan::Day, pool: Pool::Liked, ..Spot::of("a") }, 0);
    library.turn(u64::MAX / 2);
    assert_eq!(on(&library, "left", Side::Desktop), "c");
}

#[test]
fn day_and_night_show_different_wallpapers() {
    let mut library = two_displays();
    library.adjust(
        "left",
        Side::Desktop,
        Spot { plan: Plan::DayAndNight, night: Some("c".into()), ..Spot::of("a") },
        0,
    );
    assert_eq!(library.shown("left", Side::Desktop, true).unwrap().0.id, "c");
    assert_eq!(library.shown("left", Side::Desktop, false).unwrap().0.id, "a");
}

#[test]
fn a_tall_screen_can_show_either_end_of_a_wide_wallpaper() {
    let frame = |x| Place { x, ..Place::default() }.frame((1600.0, 900.0), (450.0, 900.0));
    assert_eq!((frame(0.0).x, frame(1.0).x, frame(0.5).w), (0.0, -1150.0, 1600.0));
}
