use super::{
    Found,
    web::ask,
    words::{id, secure, short_name, text},
};
use crate::library::Kind;

pub fn search(words: &str) -> Result<Vec<Found>, String> {
    let answer =
        ask("https://images-api.nasa.gov/search", &[("q", words), ("media_type", "video"), ("page_size", "40")])?;
    Ok(answer["collection"]["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let about = &item["data"][0];
            let links = item["links"].as_array()?;
            let picture = links
                .iter()
                .map(|l| text(&l["href"]))
                .find(|l| l.ends_with("~medium.jpg"))
                .or_else(|| links.iter().map(|l| text(&l["href"])).find(|l| l.ends_with(".jpg")))?;
            Some(Found {
                id: id("nasa", text(&about["nasa_id"])),
                name: short_name(text(&about["title"])),
                kind: Kind::Video,
                credit: "NASA".into(),
                preview: secure(picture),
                file: secure(text(&item["href"])),
            })
        })
        .collect())
}
