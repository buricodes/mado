use super::{
    EXTENSION,
    maker::{facts, fingerprint},
};
use objc2_core_foundation::{CFNotificationCenter, CFString};
use serde_json::json;
use std::{
    collections::{HashMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
    ptr,
};

const MADO_LIVE: &str = "4D41444F-4C49-5645-8000-000000000001";
const PREFERENCES: &[u8] = br#"{"alwaysPauseDesktop":true}"#;

type Made = [(String, PathBuf)];

pub fn hand_over(folder: &Path, made: &Made, desktops: &Made) -> io::Result<()> {
    put_desktops(&folder.join("desktops"), desktops)?;
    let Some((_, first)) = made.first() else { return Ok(()) };
    let videos = folder.join("videos");
    let mut screens = screens_seen_before(folder);
    for (display, video) in made {
        let id = screen_id(display);
        put_video(&videos.join(&id), &id, video)?;
        screens.insert(display.clone(), id);
    }
    put_video(&videos.join(MADO_LIVE), MADO_LIVE, first)?;
    swap_in(&folder.join("screens.json"), json!(screens).to_string().as_bytes())?;
    swap_in(&folder.join("prefs.json"), PREFERENCES)?;
    tell("prefsChanged");
    tell("libraryChanged");
    remove_unused(&videos, &screens)
}

fn put_desktops(place: &Path, desktops: &Made) -> io::Result<()> {
    fs::create_dir_all(place)?;
    for (display, still) in desktops {
        let draft = place.join(format!("{display}.draft"));
        fs::copy(still, &draft)?;
        fs::rename(draft, place.join(format!("{display}.jpg")))?;
    }
    Ok(())
}

fn screens_seen_before(folder: &Path) -> HashMap<String, String> {
    let page = fs::read(folder.join("screens.json")).unwrap_or_default();
    let mut screens: HashMap<String, String> = serde_json::from_slice(&page).unwrap_or_default();
    screens.retain(|_, id| folder.join("videos").join(id).join("live.mov").exists());
    screens
}

fn screen_id(display: &str) -> String {
    format!("4D41444F-4C49-5645-8001-{}", &fingerprint(display)[4..])
}

fn put_video(place: &Path, id: &str, video: &Path) -> io::Result<()> {
    let source = video.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let is_there = fs::read_to_string(place.join("source")).is_ok_and(|s| s == source);
    if is_there && place.join("live.mov").exists() {
        return Ok(());
    }
    fs::create_dir_all(place)?;
    let mut page = facts(video)?;
    page["id"] = json!(id);
    page["name"] = json!("Mado Live");
    page["filename"] = json!("live.mov");
    page["dateAdded"] = json!(0);
    page["sourceIsHDR"] = json!(false);
    let draft = place.join("draft.mov");
    fs::copy(video, &draft)?;
    fs::rename(draft, place.join("live.mov"))?;
    swap_in(&place.join("metadata.json"), page.to_string().as_bytes())?;
    swap_in(&place.join("source"), source.as_bytes())
}

fn swap_in(file: &Path, content: &[u8]) -> io::Result<()> {
    let draft = file.with_extension("draft");
    fs::write(&draft, content)?;
    fs::rename(draft, file)
}

fn remove_unused(videos: &Path, screens: &HashMap<String, String>) -> io::Result<()> {
    let used: HashSet<&str> = screens.values().map(String::as_str).chain([MADO_LIVE]).collect();
    for entry in fs::read_dir(videos)?.flatten() {
        if entry.path().is_dir() && !used.contains(entry.file_name().to_string_lossy().as_ref()) {
            fs::remove_dir_all(entry.path())?;
        }
    }
    Ok(())
}

fn tell(what: &str) {
    let name = CFString::from_str(&format!("{EXTENSION}.{what}"));
    if let Some(centre) = CFNotificationCenter::darwin_notify_center() {
        unsafe { centre.post_notification(Some(&name), ptr::null(), None, true) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_screen_keeps_its_own_video_even_when_unplugged() {
        let folder = std::env::temp_dir().join(format!("mado-hand-over-{}", std::process::id()));
        fs::create_dir_all(folder.join("videos/old")).unwrap();
        let video = |name: &str| {
            let file = folder.join(format!("{name}.mov"));
            fs::write(&file, name).unwrap();
            fs::write(file.with_extension("json"), r#"{"duration":16}"#).unwrap();
            file
        };
        hand_over(
            &folder,
            &[("left".into(), video("a")), ("right".into(), video("b"))],
            &[("left".into(), video("d"))],
        )
        .unwrap();
        let on = |id: &str| fs::read_to_string(folder.join("videos").join(id).join("live.mov")).unwrap();
        assert_eq!(
            (on(&screen_id("left")), on(&screen_id("right")), on(MADO_LIVE)),
            ("a".into(), "b".into(), "a".into())
        );
        assert!(!folder.join("videos/old").exists());
        assert_eq!(fs::read_to_string(folder.join("desktops/left.jpg")).unwrap(), "d");
        hand_over(&folder, &[("right".into(), video("c"))], &[]).unwrap();
        assert_eq!((on(&screen_id("left")), on(&screen_id("right"))), ("a".into(), "c".into()));
        fs::remove_dir_all(folder).unwrap();
    }
}
