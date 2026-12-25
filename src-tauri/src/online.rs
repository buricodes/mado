//! Finding free wallpapers online. Only the search words are sent, and only public domain work comes back.

use crate::{Mado, library::{Kind, Movement, Origin, Wallpaper}, player};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, io::{Read, Write}, path::Path, thread::sleep, time::Duration};
use tauri::{AppHandle, Emitter, State};

const PATIENCE: Duration = Duration::from_secs(20);
const BUSY_WAITS: [u64; 3] = [600, 1200, 2000];
const BIGGEST_FILE: u64 = 600 * 1024 * 1024;
const NARROWEST: u64 = 1900;
const WIDEST: u64 = 3840;
const PREVIEW: &str = "/960px-";
const HOSTS: [&str; 4] = ["wikimedia.org", "images-assets.nasa.gov", "rawpixel.com", "staticflickr.com"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Found { id: String, name: String, kind: Kind, credit: String, preview: String, file: String }

fn agent(whole_call: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder().user_agent("MadoWallpaper/0.1").https_only(true).timeout_connect(Some(PATIENCE)).timeout_recv_response(Some(PATIENCE)).timeout_global(whole_call).build().into()
}

fn ask(url: &str, words: &[(&str, &str)]) -> Result<Value, String> {
    let mut request = agent(Some(PATIENCE)).get(url);
    for (key, value) in words { request = request.query(*key, *value); }
    request.call().map_err(|e| e.to_string())?.body_mut().read_json().map_err(|e| e.to_string())
}

/// Ids double as file names, so only plain letters, digits and hyphens are kept.
fn id(place: &str, theirs: &str) -> String { format!("{place}-{}", theirs.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>()) }

fn text(value: &Value) -> &str { value.as_str().unwrap_or_default() }

/// Names and credits arrive as HTML. Keeps only the words.
fn plain(html: &str) -> String {
    let mut inside = false;
    let words: String = html.chars().filter_map(|c| match c { '<' => { inside = true; Some(' ') } '>' => { inside = false; None } _ => (!inside).then_some(c) }).collect();
    words.replace("&amp;", "&").replace("&quot;", "\"").replace("&#039;", "'").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "20230719-FS-Misty forest (Unsplash) (53319743010).jpg" becomes "Misty forest".
fn short_name(title: &str) -> String {
    let title = plain(title);
    let mut depth = 0;
    let open: String = title.chars().filter(|c| match c { '(' | '[' => { depth += 1; false } ')' | ']' => { depth -= 1; false } _ => depth <= 0 }).collect();
    let words: Vec<&str> = open.split(['_', '-', ' ', ',']).filter(|w| !w.is_empty() && w.chars().filter(char::is_ascii_digit).count() < 3).collect();
    let mut name = String::new();
    for word in words {
        if name.chars().count() + word.chars().count() > 34 { break }
        if !name.is_empty() { name.push(' '); }
        name.push_str(word);
    }
    let mut letters = name.chars();
    letters.next().map_or("Untitled".into(), |first| first.to_uppercase().chain(letters).collect())
}

fn commons(words: &str) -> Result<Vec<Found>, String> {
    let search = format!("{words} filetype:bitmap filew:>{NARROWEST} haslicense:unrestricted");
    let ask_once = || ask("https://commons.wikimedia.org/w/api.php", &[
        ("action", "query"), ("format", "json"), ("generator", "search"), ("gsrnamespace", "6"), ("gsrlimit", "40"), ("gsrsearch", &search),
        ("prop", "imageinfo"), ("iiprop", "url|size|mime|extmetadata"), ("iiextmetadatafilter", "LicenseShortName|Artist"), ("iiurlwidth", "960"),
    ]);
    let mut answer = ask_once()?;
    // Commons says it is busy quite often, and is usually fine a moment later.
    for wait in BUSY_WAITS {
        if answer["error"].is_null() { break }
        sleep(Duration::from_millis(wait));
        answer = ask_once()?;
    }
    if !answer["error"].is_null() { return Err(text(&answer["error"]["info"]).into()) }
    Ok(from_commons(&answer))
}

fn from_commons(answer: &Value) -> Vec<Found> {
    let mut pages: Vec<&Value> = answer["query"]["pages"].as_object().into_iter().flat_map(|p| p.values()).collect();
    pages.sort_by_key(|p| p["index"].as_u64());
    pages.into_iter().filter_map(|page| {
        let info = &page["imageinfo"][0];
        let about = |key: &str| plain(text(&info["extmetadata"][key]["value"]));
        let licence = about("LicenseShortName");
        if !matches!(text(&info["mime"]), "image/jpeg" | "image/png") || !(licence == "CC0" || licence.starts_with("Public domain")) { return None }
        let preview = text(&info["thumburl"]).split('?').next()?.to_string();
        let file = if info["width"].as_u64()? > WIDEST && preview.contains(PREVIEW) { preview.replace(PREVIEW, &format!("/{WIDEST}px-")) } else { text(&info["url"]).split('?').next()?.to_string() };
        let title = text(&page["title"]).trim_start_matches("File:");
        let title = title.rsplit_once('.').map_or(title, |(name, _)| name);
        let artist = about("Artist").chars().take(40).collect::<String>();
        Some(Found { id: id("commons", &page["pageid"].to_string()), name: short_name(title), kind: Kind::Picture, credit: if artist.is_empty() { licence } else { format!("{artist}, {licence}") }, preview, file })
    }).collect()
}

/// A backup for when Commons is busy. It allows only a few searches a day, so it is never asked first.
fn openverse(words: &str) -> Result<Vec<Found>, String> {
    let answer = ask("https://api.openverse.org/v1/images/", &[("q", words), ("license", "cc0,pdm"), ("size", "large"), ("page_size", "20")])?;
    Ok(answer["results"].as_array().into_iter().flatten().filter_map(|r| {
        let file = text(&r["url"]).to_string();
        if r["width"].as_u64()? < NARROWEST || !is_known(&file) { return None }
        let licence = if r["license"] == "cc0" { "CC0" } else { "Public domain" };
        Some(Found { id: id("openverse", text(&r["id"])), name: short_name(text(&r["title"])), kind: Kind::Picture, credit: format!("{}, {licence}", plain(text(&r["creator"]))), preview: text(&r["thumbnail"]).into(), file })
    }).collect())
}

fn secure(url: &str) -> String { url.replacen("http://", "https://", 1).replace(' ', "%20") }

fn nasa(words: &str) -> Result<Vec<Found>, String> {
    let answer = ask("https://images-api.nasa.gov/search", &[("q", words), ("media_type", "video"), ("page_size", "40")])?;
    Ok(answer["collection"]["items"].as_array().into_iter().flatten().filter_map(|item| {
        let about = &item["data"][0];
        let links = item["links"].as_array()?;
        let picture = links.iter().map(|l| text(&l["href"])).find(|l| l.ends_with("~medium.jpg")).or_else(|| links.iter().map(|l| text(&l["href"])).find(|l| l.ends_with(".jpg")))?;
        Some(Found { id: id("nasa", text(&about["nasa_id"])), name: short_name(text(&about["title"])), kind: Kind::Video, credit: "NASA".into(), preview: secure(picture), file: secure(text(&item["href"])) })
    }).collect())
}

fn is_known(url: &str) -> bool {
    let Some(host) = url.strip_prefix("https://").and_then(|rest| rest.split('/').next()) else { return false };
    HOSTS.iter().any(|known| host == *known || host.ends_with(&format!(".{known}")))
}

#[tauri::command(async)]
pub fn search(words: String, kind: Kind) -> Result<Vec<Found>, String> {
    let words = words.trim();
    if kind == Kind::Video { return nasa(words) }
    commons(words).or_else(|busy| { eprintln!("Commons did not answer: {busy}"); openverse(words) })
}

/// NASA lists several sizes of each video. Picks one that is sharp without being enormous.
#[tauri::command(async)]
pub fn video_of(found: Found) -> Result<String, String> {
    if !is_known(&found.file) { return Err("Unknown place".into()) }
    let sizes = ask(&found.file, &[])?;
    let all: Vec<&str> = sizes.as_array().into_iter().flatten().map(text).collect();
    ["~large.mp4", "~medium.mp4", "~orig.mp4", "~small.mp4", "~mobile.mp4"].iter().find_map(|size| all.iter().find(|url| url.ends_with(size))).map(|url| secure(url)).ok_or("No video to play".into())
}

/// Downloads one wallpaper, telling the window how far along it is.
#[tauri::command(async)]
pub fn fetch(app: AppHandle, mado: State<Mado>, found: Found) -> Result<Wallpaper, String> {
    if !is_known(&found.file) { return Err("Unknown place".into()) }
    let ending = if found.kind == Kind::Video { "mp4" } else if found.file.to_lowercase().ends_with(".png") { "png" } else { "jpg" };
    // Worked out again here, because it becomes a file name.
    let id = id("saved", &found.id);
    let file = format!("{id}.{ending}");
    let path = mado.store.file(&file);
    let saved = download(&found.file, &path, |part| { let _ = app.emit("fetching", part); });
    if let Err(problem) = saved.and_then(|()| if found.kind == Kind::Video && !player::can_play(&path) { Err("This video can't be played here".into()) } else { Ok(()) }) {
        let _ = fs::remove_file(&path);
        return Err(problem);
    }
    let movement = if found.kind == Kind::Video { Movement::Still } else { Movement::Drift };
    Ok(Wallpaper { id: found.id, name: found.name, kind: found.kind, origin: Origin::Saved, still: file.clone(), file, thumb: String::new(), credit: found.credit, movement, start: 0.0, end: 0.0, liked: false })
}

fn download(url: &str, path: &Path, tell: impl Fn(f64)) -> Result<(), String> {
    let answer = agent(None).get(url).call().map_err(|e| e.to_string())?;
    let whole = answer.body().content_length();
    if whole.is_some_and(|size| size > BIGGEST_FILE) { return Err("That file is too big".into()) }
    let mut from = answer.into_body().into_with_config().limit(BIGGEST_FILE).reader();
    let mut to = fs::File::create(path).map_err(|e| e.to_string())?;
    let (mut piece, mut done, mut told) = (vec![0; 128 * 1024], 0u64, 0.0);
    loop {
        let size = from.read(&mut piece).map_err(|e| e.to_string())?;
        if size == 0 { break }
        to.write_all(&piece[..size]).map_err(|e| e.to_string())?;
        done += size as u64;
        let part = whole.map_or(0.0, |whole| done as f64 / whole.max(1) as f64);
        if part - told > 0.01 { told = part; tell(part); }
    }
    if whole.is_some_and(|whole| done < whole) { return Err("The download stopped early".into()) }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_lose_codes_and_brackets() {
        assert_eq!(short_name("20230719-FS-BA-Tongass-misty-0020 (53319743010)"), "FS BA Tongass misty");
        assert_eq!(short_name("<div class='fn'> Misty Forest</div>"), "Misty Forest");
        assert_eq!(short_name("1234"), "Untitled");
    }

    #[test]
    fn only_known_places_are_downloaded_from() {
        assert!(is_known("https://upload.wikimedia.org/a.jpg"));
        assert!(!is_known("https://wikimedia.org.example.com/a.jpg"));
        assert!(!is_known("https://notwikimedia.org/a.jpg"));
        assert!(!is_known("http://upload.wikimedia.org/a.jpg"));
    }

    #[test]
    fn only_free_pictures_come_back_in_order() {
        let page = |index: u32, licence: &str, width: u32| serde_json::json!({ "index": index, "pageid": index, "title": "File:Sea view.jpg", "imageinfo": [{ "mime": "image/jpeg", "width": width, "url": "https://upload.wikimedia.org/sea.jpg", "thumburl": "https://thumb.wikimedia.org/960px-sea.jpg?x=1".replace("/960px-", "/s/960px-"), "extmetadata": { "LicenseShortName": { "value": licence }, "Artist": { "value": "<a>Ana</a>" } } }] });
        let found = from_commons(&serde_json::json!({ "query": { "pages": { "9": page(2, "CC0", 5000), "8": page(1, "Public domain", 3000), "7": page(3, "CC BY-SA 4.0", 5000) } } }));
        assert_eq!(found.iter().map(|f| f.file.as_str()).collect::<Vec<_>>(), ["https://upload.wikimedia.org/sea.jpg", "https://thumb.wikimedia.org/s/3840px-sea.jpg"]);
        assert_eq!(found[0].credit, "Ana, Public domain");
    }
}
