use super::{
    Found,
    web::ask,
    words::{id, plain, short_name, text},
};
use crate::library::Kind;
use serde_json::Value;
use std::{thread::sleep, time::Duration};

const BUSY_WAITS: [u64; 3] = [600, 1200, 2000];

pub(super) const NARROWEST: u64 = 1900;

const WIDEST: u64 = 3840;

const PREVIEW: &str = "/960px-";

pub fn search(words: &str) -> Result<Vec<Found>, String> {
    let search = format!("{words} filetype:bitmap filew:>{NARROWEST} haslicense:unrestricted");
    let ask_once = || {
        ask(
            "https://commons.wikimedia.org/w/api.php",
            &[
                ("action", "query"),
                ("format", "json"),
                ("generator", "search"),
                ("gsrnamespace", "6"),
                ("gsrlimit", "40"),
                ("gsrsearch", &search),
                ("prop", "imageinfo"),
                ("iiprop", "url|size|mime|extmetadata"),
                ("iiextmetadatafilter", "LicenseShortName|Artist"),
                ("iiurlwidth", "960"),
            ],
        )
    };
    let mut answer = ask_once()?;
    for wait in BUSY_WAITS {
        if answer["error"].is_null() {
            break;
        }
        sleep(Duration::from_millis(wait));
        answer = ask_once()?;
    }
    if !answer["error"].is_null() {
        return Err(text(&answer["error"]["info"]).into());
    }
    Ok(from_commons(&answer))
}

fn from_commons(answer: &Value) -> Vec<Found> {
    let mut pages: Vec<&Value> = answer["query"]["pages"].as_object().into_iter().flat_map(|p| p.values()).collect();
    pages.sort_by_key(|p| p["index"].as_u64());
    pages.into_iter().filter_map(from_page).collect()
}

fn from_page(page: &Value) -> Option<Found> {
    let info = &page["imageinfo"][0];
    let about = |key: &str| plain(text(&info["extmetadata"][key]["value"]));
    let licence = about("LicenseShortName");
    if !matches!(text(&info["mime"]), "image/jpeg" | "image/png")
        || !(licence == "CC0" || licence.starts_with("Public domain"))
    {
        return None;
    }
    let preview = text(&info["thumburl"]).split('?').next()?.to_string();
    let file = if info["width"].as_u64()? > WIDEST && preview.contains(PREVIEW) {
        preview.replace(PREVIEW, &format!("/{WIDEST}px-"))
    } else {
        text(&info["url"]).split('?').next()?.to_string()
    };
    let title = text(&page["title"]).trim_start_matches("File:");
    let title = title.rsplit_once('.').map_or(title, |(name, _)| name);
    let artist = about("Artist").chars().take(40).collect::<String>();
    Some(Found {
        id: id("commons", &page["pageid"].to_string()),
        name: short_name(title),
        kind: Kind::Picture,
        credit: if artist.is_empty() { licence } else { format!("{artist}, {licence}") },
        preview,
        file,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_free_pictures_come_back_in_order() {
        let page = |index: u32, licence: &str, width: u32| serde_json::json!({ "index": index, "pageid": index, "title": "File:Sea view.jpg", "imageinfo": [{ "mime": "image/jpeg", "width": width, "url": "https://upload.wikimedia.org/sea.jpg", "thumburl": "https://thumb.wikimedia.org/960px-sea.jpg?x=1".replace("/960px-", "/s/960px-"), "extmetadata": { "LicenseShortName": { "value": licence }, "Artist": { "value": "<a>Ana</a>" } } }] });
        let found = from_commons(
            &serde_json::json!({ "query": { "pages": { "9": page(2, "CC0", 5000), "8": page(1, "Public domain", 3000), "7": page(3, "CC BY-SA 4.0", 5000) } } }),
        );
        assert_eq!(
            found.iter().map(|f| f.file.as_str()).collect::<Vec<_>>(),
            ["https://upload.wikimedia.org/sea.jpg", "https://thumb.wikimedia.org/s/3840px-sea.jpg"]
        );
        assert_eq!(found[0].credit, "Ana, Public domain");
    }
}
