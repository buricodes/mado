use super::EXTENSION;
use crate::player::Spot;
use plist::Value;

fn within<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(value, |inner, key| inner.as_dictionary()?.get(key))
}

fn provider(entry: &Value) -> Option<&str> {
    let part = within(entry, &["Linked"]).or_else(|| within(entry, &["Desktop"]))?;
    let choice = within(part, &["Content", "Choices"])?.as_array()?.first()?;
    within(choice, &["Provider"])?.as_string()
}

fn is_live(choices: &Value, spot: &Spot) -> bool {
    let (display, space) = (spot.system_id.as_str(), spot.space.as_str());
    let from_closest_to_widest: [&[&str]; 5] = [
        &["AllSpacesAndDisplays"],
        &["Spaces", space, "Displays", display],
        &["Spaces", space, "Default"],
        &["Displays", display],
        &["SystemDefault"],
    ];
    let chosen = from_closest_to_widest.iter().find_map(|path| provider(within(choices, path)?));
    chosen == Some(EXTENSION)
}

pub fn screens_left(choices: &Value, spots: &[Spot]) -> Vec<String> {
    spots.iter().filter(|spot| !is_live(choices, spot)).map(|spot| spot.display.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHOTO: &str = "com.apple.wallpaper.choice.image";

    fn entry(provider: &str) -> Value {
        let page = format!(
            "<plist version=\"1.0\"><dict><key>Desktop</key><dict><key>Content</key><dict><key>Choices</key>\
             <array><dict><key>Provider</key><string>{provider}</string></dict></array></dict></dict></dict></plist>"
        );
        plist::from_bytes(page.as_bytes()).unwrap()
    }

    fn tree(pairs: Vec<(&str, Value)>) -> Value {
        Value::Dictionary(pairs.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
    }

    fn spot(display: &str, space: &str) -> Spot {
        Spot { display: display.into(), system_id: display.into(), space: space.into() }
    }

    #[test]
    fn a_photo_on_one_screens_own_space_is_noticed() {
        let own = |display, provider| tree(vec![("Displays", tree(vec![(display, entry(provider))]))]);
        let choices = tree(vec![
            ("AllSpacesAndDisplays", tree(vec![])),
            ("Spaces", tree(vec![("", own("wide", EXTENSION)), ("second", own("tall", PHOTO))])),
            ("SystemDefault", entry(EXTENSION)),
        ]);
        let spots = [spot("wide", ""), spot("tall", "second"), spot("new", "third")];
        assert_eq!(screens_left(&choices, &spots), ["tall"]);
    }

    #[test]
    fn one_choice_for_all_spaces_covers_every_screen() {
        let choices =
            tree(vec![("AllSpacesAndDisplays", entry(EXTENSION)), ("Displays", tree(vec![("a", entry(PHOTO))]))]);
        assert!(screens_left(&choices, &[spot("a", "")]).is_empty());
    }
}
