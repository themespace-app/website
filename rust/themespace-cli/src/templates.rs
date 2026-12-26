//! The files of the apps whose formats the website owns. `web/lib/app-templates.ts`
//! makes them from its exporters, and says how a place in one is written.
use std::{collections::BTreeMap, sync::OnceLock};

use serde::Deserialize;
use themespace::{Appearance, Color, Colors, Mode, Theme, slugify};

use crate::files::{File, mode_name};

/// Paths and contents.
type Files = Vec<(String, String)>;

#[derive(Deserialize)]
struct Template {
    system: Files,
    light: Files,
    dark: Files,
}

/// Every file the website would make for an app, for the appearances in use.
pub fn files(app: &str, theme: &Theme, mode: Mode) -> Vec<File> {
    static ALL: OnceLock<BTreeMap<String, Template>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        serde_json::from_str(include_str!("../data/templates.json")).expect("a test reads it")
    });
    let template = &all[app];
    let files = match mode {
        Mode::System => &template.system,
        Mode::Light => &template.light,
        Mode::Dark => &template.dark,
    };
    let colors = [Appearance::Light, Appearance::Dark]
        .map(|mode| (mode_name(mode), theme.colors(mode)))
        .into_iter()
        .filter_map(|(mode, colors)| Some((mode, colors?)))
        .flat_map(|(mode, colors): (_, Colors)| {
            let named = colors.iter().collect::<Vec<_>>();
            let named = named.into_iter();
            named.map(move |(name, color)| (format!("{mode}.{name}"), color))
        });
    let colors = colors.collect();
    let fill = |text: &str| fill(text, theme, &colors);
    let file = |(path, content): &(String, String)| File {
        path: fill(path),
        content: fill(content),
    };
    files.iter().map(file).collect()
}

/// The one file for an appearance.
pub fn file(app: &str, theme: &Theme, mode: Appearance) -> File {
    let mode = match mode {
        Appearance::Light => Mode::Light,
        Appearance::Dark => Mode::Dark,
    };
    files(app, theme, mode).swap_remove(0)
}

fn fill(text: &str, theme: &Theme, colors: &BTreeMap<String, Color>) -> String {
    let mut parts = text.split("{{");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (place, rest) = part.split_once("}}").expect("every place ends");
        let (what, how) = place.split_once('|').unwrap_or((place, ""));
        out += &match what {
            "slug" if how == "under" => slugify(&theme.name).replace('-', "_"),
            "slug" => slugify(&theme.name),
            size if size.starts_with("radius") => {
                let times = size.strip_prefix("radius*").map_or(1.0, number);
                let size = theme.style.radius * times;
                let ends = how.split_once('-');
                let size = ends.map_or(size, |(a, b)| size.clamp(number(a), number(b)));
                size.to_string()
            }
            "name" => written(&theme.name, how),
            "author" => written(&theme.author, how),
            "description" => written(&theme.description, how),
            color => shown(mixed(color, colors), how),
        };
        out += rest;
    }
    out
}

fn number<T: std::str::FromStr>(text: &str) -> T {
    text.parse()
        .unwrap_or_else(|_| panic!("{text} isn't a number"))
}

fn written(text: &str, how: &str) -> String {
    let marks = || text.replace('&', "&amp;").replace('<', "&lt;");
    match how {
        "json" => {
            let text = serde_json::to_string(text).expect("it's text");
            text[1..text.len() - 1].to_owned()
        }
        "xml" => marks().replace('>', "&gt;").replace('"', "&quot;"),
        "text" => marks().replace('>', "&gt;"),
        // It may be in a comment, which it can't end.
        _ => text.replace("*/", "* /").replace(['\r', '\n'], " "),
    }
}

fn mixed(what: &str, colors: &BTreeMap<String, Color>) -> Color {
    let color = |name: &str| colors[name];
    let Some((first, rest)) = what.split_once('+') else {
        return color(what);
    };
    let (second, weight) = rest.split_once('*').expect("a mix says how much");
    color(first).mix(color(second), number(weight))
}

fn shown(color: Color, how: &str) -> String {
    let numbers = |between: &str| {
        let [_, parts @ ..] = color.to_u32().to_be_bytes();
        parts.map(|part| part.to_string()).join(between)
    };
    match how {
        "bare" => color.to_string()[1..].to_owned(),
        "csv" => numbers(","),
        "words" => numbers(" "),
        "on" => color.readable_text().to_string(),
        _ => color.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_filled_file_is_the_websites() {
        #[derive(Deserialize)]
        struct Case {
            theme: Theme,
            files: BTreeMap<String, Files>,
        }
        let cases: Vec<Case> =
            serde_json::from_str(include_str!("../tests/fixtures/templates.json")).unwrap();
        assert_eq!(cases.len(), 3);
        for case in cases {
            let has = |mode| case.theme.palette(mode).is_some();
            let mode = match (has(Appearance::Light), has(Appearance::Dark)) {
                (true, true) => Mode::System,
                (true, false) => Mode::Light,
                _ => Mode::Dark,
            };
            assert!(case.files.len() > 10);
            for (app, theirs) in case.files {
                let ours = files(&app, &case.theme, mode);
                assert_eq!(ours.len(), theirs.len(), "{app}");
                for (ours, (path, content)) in ours.iter().zip(&theirs) {
                    assert_eq!(&ours.path, path, "{app}");
                    for (ours, theirs) in ours.content.lines().zip(content.lines()) {
                        assert_eq!(ours, theirs, "{app}, {}", case.theme.name);
                    }
                    assert_eq!(&ours.content, content, "{app}");
                }
            }
        }
    }
}
