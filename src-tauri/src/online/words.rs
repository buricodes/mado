use serde_json::Value;

pub fn id(place: &str, theirs: &str) -> String {
    format!("{place}-{}", theirs.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>())
}

pub fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

pub fn plain(html: &str) -> String {
    let mut inside = false;
    let words: String = html
        .chars()
        .filter_map(|c| match c {
            '<' => {
                inside = true;
                Some(' ')
            }
            '>' => {
                inside = false;
                None
            }
            _ => (!inside).then_some(c),
        })
        .collect();
    words
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn short_name(title: &str) -> String {
    let title = plain(title);
    let mut depth = 0;
    let open: String = title
        .chars()
        .filter(|c| match c {
            '(' | '[' => {
                depth += 1;
                false
            }
            ')' | ']' => {
                depth -= 1;
                false
            }
            _ => depth <= 0,
        })
        .collect();
    let words: Vec<&str> = open
        .split(['_', '-', ' ', ','])
        .filter(|w| !w.is_empty() && w.chars().filter(char::is_ascii_digit).count() < 3)
        .collect();
    let mut name = String::new();
    for word in words {
        if name.chars().count() + word.chars().count() > 34 {
            break;
        }
        if !name.is_empty() {
            name.push(' ');
        }
        name.push_str(word);
    }
    let mut letters = name.chars();
    letters.next().map_or("Untitled".into(), |first| first.to_uppercase().chain(letters).collect())
}

pub fn secure(url: &str) -> String {
    url.replacen("http://", "https://", 1).replace(' ', "%20")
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
}
