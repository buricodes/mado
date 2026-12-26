use super::{
    Found,
    commons::NARROWEST,
    web::{ask, is_known},
    words::{id, plain, short_name, text},
};
use crate::library::Kind;

pub fn search(words: &str) -> Result<Vec<Found>, String> {
    let answer = ask(
        "https://api.openverse.org/v1/images/",
        &[("q", words), ("license", "cc0,pdm"), ("size", "large"), ("page_size", "20")],
    )?;
    Ok(answer["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let file = text(&r["url"]).to_string();
            if r["width"].as_u64()? < NARROWEST || !is_known(&file) {
                return None;
            }
            let licence = if r["license"] == "cc0" { "CC0" } else { "Public domain" };
            Some(Found {
                id: id("openverse", text(&r["id"])),
                name: short_name(text(&r["title"])),
                kind: Kind::Picture,
                credit: format!("{}, {licence}", plain(text(&r["creator"]))),
                preview: text(&r["thumbnail"]).into(),
                file,
            })
        })
        .collect())
}
