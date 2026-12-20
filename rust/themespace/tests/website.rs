//! The website writes these fixtures, so this is the proof that a theme looks
//! the same here as it does there.
use serde_json::Value;
use themespace::{Appearance, Pasted, Theme, upload_link};

fn fixture(text: &str) -> Vec<Value> {
    serde_json::from_str(text).unwrap()
}

#[test]
fn colours_match_the_website() {
    let cases = fixture(include_str!("fixtures/colors.json"));
    assert!(!cases.is_empty());
    for case in cases {
        let mut theme = Theme::all()
            .iter()
            .find(|t| case["id"] == t.id)
            .unwrap()
            .clone();
        theme.style.contrast = case["contrast"].as_f64().unwrap();
        let appearance = match case["appearance"].as_str() {
            Some("dark") => Appearance::Dark,
            _ => Appearance::Light,
        };
        let ours: Value = theme
            .colors(appearance)
            .unwrap()
            .iter()
            .map(|(name, color)| (name, Value::from(color.to_string())))
            .collect();
        assert_eq!(
            ours, case["colors"],
            "{} {} at {}",
            case["id"], case["appearance"], case["contrast"]
        );
    }
}

#[test]
fn files_are_read_and_refused_like_the_website() {
    for case in fixture(include_str!("fixtures/parse.json")) {
        let ours = Theme::from_json(&case["input"].to_string());
        match ours {
            Ok(theme) => {
                let written: Value = serde_json::from_str(&theme.to_json()).unwrap();
                assert_eq!(written, case["theme"], "{}", case["name"]);
            }
            Err(error) => assert_eq!(error.to_string(), case["error"], "{}", case["name"]),
        }
    }
}

#[test]
fn text_that_is_not_json_is_refused() {
    assert_eq!(
        Theme::from_json("{").unwrap_err().to_string(),
        "That file isn't valid JSON."
    );
}

#[test]
fn a_picture_gives_the_same_colours_as_the_website() {
    for case in fixture(include_str!("fixtures/image.json")) {
        let text = case["pixels"].as_str().unwrap();
        let pixels: Vec<u8> = (0..text.len() / 2)
            .map(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).unwrap())
            .collect();
        let mut draft = themespace::Settings::default().create();
        match draft.use_image(&pixels) {
            Ok(()) => {
                let written: Value = serde_json::from_str(&draft.theme().to_json()).unwrap();
                assert_eq!(written["modes"], case["modes"], "{}", case["name"]);
            }
            Err(error) => assert_eq!(error.to_string(), case["error"], "{}", case["name"]),
        }
    }
}

#[test]
fn links_that_carry_a_theme_are_the_websites() {
    let cases = fixture(include_str!("fixtures/links.json"));
    let mut same = 0;
    for case in cases {
        let theme = Theme::all().iter().find(|t| case["id"] == t.id).unwrap();
        let link = case["link"].as_str().unwrap();
        let read = Ok(Pasted::Theme(Box::new(theme.clone())));
        assert_eq!(Pasted::read(link), read);
        let ours = upload_link("https://themespace.app", theme);
        assert_eq!(Pasted::read(&ours), read);
        // Overrides may be in another order here, which changes nothing but the letters.
        let one = |a| theme.palette(a).is_none_or(|p| p.overrides.len() < 2);
        if one(Appearance::Dark) && one(Appearance::Light) {
            assert_eq!(ours, link);
            same += 1;
        }
    }
    assert!(same > 0);
}
