use serde_json::Value;

#[cfg(target_os = "macos")]
pub const PAGE: &str = "https://github.com/buricodes/mado/releases/latest";

const DOWNLOADS: &str = "https://github.com/buricodes/mado/releases/download/";
const FILE: &str = "Mado.dmg";

#[derive(Clone, PartialEq, Debug)]
pub struct Release {
    pub version: String,
    pub file: String,
    pub fingerprint: String,
}

fn numbers(version: &str) -> Option<Vec<u64>> {
    let mut parts = version.split('.').map(|part| part.parse().ok()).collect::<Option<Vec<u64>>>()?;
    while parts.last() == Some(&0) {
        parts.pop();
    }
    Some(parts)
}

pub fn is_newer(version: &str, than: &str) -> bool {
    matches!((numbers(version), numbers(than)), (Some(new), Some(old)) if new > old)
}

pub fn read(answer: &Value, downloads: &str) -> Option<Release> {
    let version = answer["tag_name"].as_str()?.trim_start_matches('v').to_string();
    numbers(&version)?;
    let asset = answer["assets"].as_array()?.iter().find(|asset| asset["name"] == FILE)?;
    let file = asset["browser_download_url"].as_str().filter(|url| url.starts_with(downloads))?.to_string();
    let fingerprint = asset["digest"].as_str()?.strip_prefix("sha256:").filter(|f| f.len() == 64)?.to_string();
    Some(Release { version, file, fingerprint })
}

pub fn read_official(answer: &Value) -> Option<Release> {
    read(answer, DOWNLOADS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn answer(url: &str, digest: Value) -> Value {
        json!({ "tag_name": "v0.3.0", "assets": [{ "name": FILE, "browser_download_url": url, "digest": digest }] })
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(is_newer("1.0", "0.9.9"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.2.0", "0.2"));
        assert!(!is_newer("0.1.9", "0.2.0"));
        assert!(!is_newer("nightly", "0.2.0"));
    }

    #[test]
    fn only_our_own_downloads_with_a_fingerprint_are_used() {
        let digest = json!(format!("sha256:{}", "a".repeat(64)));
        let ours = format!("{DOWNLOADS}v0.3.0/{FILE}");
        assert_eq!(read_official(&answer(&ours, digest.clone())).unwrap().version, "0.3.0");
        assert_eq!(read_official(&answer("https://example.com/Mado.dmg", digest)), None);
        assert_eq!(read_official(&answer(&ours, Value::Null)), None);
        assert_eq!(read_official(&json!({ "message": "Not Found" })), None);
    }
}
