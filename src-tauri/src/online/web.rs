use crate::log::report;
use serde_json::Value;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    time::Duration,
};

const PATIENCE: Duration = Duration::from_secs(20);

const BIGGEST_FILE: u64 = 600 * 1024 * 1024;

const HOSTS: [&str; 4] = ["wikimedia.org", "images-assets.nasa.gov", "rawpixel.com", "staticflickr.com"];

fn agent(whole_call: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent("MadoWallpaper/0.1")
        .https_only(!cfg!(debug_assertions))
        .timeout_connect(Some(PATIENCE))
        .timeout_recv_response(Some(PATIENCE))
        .timeout_global(whole_call)
        .build()
        .into()
}

pub fn ask(url: &str, words: &[(&str, &str)]) -> Result<Value, String> {
    let mut request = agent(Some(PATIENCE)).get(url);
    for (key, value) in words {
        request = request.query(*key, *value);
    }
    request.call().map_err(|e| e.to_string())?.body_mut().read_json().map_err(|e| e.to_string())
}

pub fn is_known(url: &str) -> bool {
    let Some(host) = url.strip_prefix("https://").and_then(|rest| rest.split('/').next()) else { return false };
    HOSTS.iter().any(|known| host == *known || host.ends_with(&format!(".{known}")))
}

pub fn download(url: &str, path: &Path, tell: impl Fn(f64)) -> Result<(), String> {
    let answer = agent(None).get(url).call().map_err(|e| e.to_string())?;
    let whole = answer.body().content_length();
    if whole.is_some_and(|size| size > BIGGEST_FILE) {
        return Err("That file is too big".into());
    }
    let mut from = answer.into_body().into_with_config().limit(BIGGEST_FILE).reader();
    let mut to = fs::File::create(path).map_err(|e| e.to_string())?;
    let (mut piece, mut done, mut told) = (vec![0; 128 * 1024], 0u64, 0.0);
    loop {
        let size = from.read(&mut piece).map_err(|e| e.to_string())?;
        if size == 0 {
            break;
        }
        to.write_all(&piece[..size]).map_err(|e| e.to_string())?;
        done += size as u64;
        let part = whole.map_or(0.0, |whole| done as f64 / whole.max(1) as f64);
        if part - told > 0.01 {
            told = part;
            tell(part);
        }
    }
    if whole.is_some_and(|whole| done < whole) {
        return Err("The download stopped early".into());
    }
    Ok(())
}

pub fn discard(path: &Path) {
    if path.exists() {
        report("remove a broken download", fs::remove_file(path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_known_places_are_downloaded_from() {
        assert!(is_known("https://upload.wikimedia.org/a.jpg"));
        assert!(!is_known("https://wikimedia.org.example.com/a.jpg"));
        assert!(!is_known("https://notwikimedia.org/a.jpg"));
        assert!(!is_known("http://upload.wikimedia.org/a.jpg"));
    }
}
