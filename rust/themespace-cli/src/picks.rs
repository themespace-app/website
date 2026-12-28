//! A theme someone picked inside an app the hub themes. Only for VS Code and those
//! made from it, so far.
use std::{fs, path::Path};

use serde_json::{Map, Value, json};
use themespace::{Appearance, Color, Error, Theme, slugify};

use crate::{
    apps::{code_themes, panel::label},
    files::{Json, mode_name},
    find::shipped,
    jsonc,
    system::{System, read},
};

const FOLLOWS: &str = "window.autoDetectColorScheme";
const ONE: &str = "workbench.colorTheme";
const EACH: [(Appearance, &str); 2] = [
    (Appearance::Dark, "workbench.preferredDarkColorTheme"),
    (Appearance::Light, "workbench.preferredLightColorTheme"),
];

/// What someone picked.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    /// The names the app knows them by, each for a mode, or for both. An empty one is
    /// the app's default.
    themes: Vec<(Option<Appearance>, String)>,
}

impl Pick {
    pub fn name(&self) -> String {
        let mut names: Vec<_> = self.themes.iter().map(|(_, name)| &**name).collect();
        names.dedup();
        match names.join(" and ") {
            none if none.is_empty() => "its default theme".to_owned(),
            names => names,
        }
    }
}

/// Empty settings are none.
fn all(settings: &str) -> Result<Value, Error> {
    match settings.trim() {
        "" => Ok(json!({})),
        _ => jsonc::read(settings),
    }
}

/// The settings with ThemeSpace's themes on. If they are already, they stay as they are:
/// someone may have chosen light or dark.
pub fn choose(settings: &str, mode: &str) -> Result<String, Error> {
    if picked(settings)?.is_none() {
        return Ok(settings.to_owned());
    }
    let one = EACH.iter().find(|(each, _)| mode_name(*each) == mode);
    let mut values = Vec::new();
    match one {
        Some((mode, _)) => {
            values.push((ONE, Json::from(label(*mode))));
            // Left on, the computer's choice would hide this one.
            if all(settings)?[FOLLOWS] == true {
                values.push((FOLLOWS, false.into()));
            }
        }
        None => {
            values.push((FOLLOWS, true.into()));
            values.extend(
                EACH.iter()
                    .rev()
                    .map(|(mode, key)| (*key, label(*mode).into())),
            );
        }
    }
    jsonc::set(settings, &values)
}

/// What the settings have in place of ThemeSpace's themes.
pub fn picked(settings: &str) -> Result<Option<Pick>, Error> {
    let settings = all(settings)?;
    let named = |key: &str| settings[key].as_str().unwrap_or_default().to_owned();
    let is_ours = |name: &str, mode| name == label(mode);
    let themes: Vec<_> = if settings[FOLLOWS] == true {
        let each = EACH.iter();
        each.map(|(mode, key)| (Some(*mode), named(key)))
            .filter(|(mode, name)| mode.is_some_and(|mode| !is_ours(name, mode)))
            .collect()
    } else {
        let name = named(ONE);
        let ours = EACH.iter().any(|(mode, _)| is_ours(&name, *mode));
        (!ours).then_some((None, name)).into_iter().collect()
    };
    Ok((!themes.is_empty()).then_some(Pick { themes }))
}

/// The settings as the hub left them, but for what else changed since.
pub fn without(now: &str, after: &str) -> Result<String, Error> {
    let after = all(after)?;
    let had = all(now)?;
    let keys = [FOLLOWS, ONE]
        .into_iter()
        .chain(EACH.iter().map(|(_, key)| *key));
    let values: Vec<_> = keys
        .clone()
        .filter_map(|key| match &after[key] {
            Value::String(text) => Some((key, Json::from(text.clone()))),
            Value::Bool(yes) => Some((key, (*yes).into())),
            _ => None,
        })
        .collect();
    let new = keys.filter(|key| after[key].is_null() && !had[key].is_null());
    let new: Map<_, _> = new.map(|key| (key.to_owned(), had[key].clone())).collect();
    let now = jsonc::take_back("{}", &Value::Object(new).to_string(), now)?;
    jsonc::set(&now, &values)
}

/// Puts a pick where the app looks for it in these settings, which are the person's own.
pub fn keep(settings: &str, pick: &Pick) -> Result<String, Error> {
    let own = all(settings)?;
    let follows = own[FOLLOWS] == true;
    // VS Code says its default by saying nothing. On its own, that's the dark one.
    let default = |(mode, name): &(Option<Appearance>, String)| {
        name.is_empty() && *mode != Some(Appearance::Light)
    };
    if !follows && pick.themes.iter().all(default) {
        let one = json!({ ONE: own[ONE] }).to_string();
        return match own[ONE].is_null() {
            true => Ok(settings.to_owned()),
            false => jsonc::take_back("{}", &one, settings),
        };
    }
    let mut values = Vec::new();
    for (mode, name) in pick.themes.iter().filter(|(_, name)| !name.is_empty()) {
        let key = EACH.iter().find(|(each, _)| Some(*each) == *mode);
        match key {
            Some((_, key)) if follows => values.push((*key, Json::from(name.clone()))),
            // Without following the computer, there's only one.
            _ if values.is_empty() => values.push((ONE, name.clone().into())),
            _ => {}
        }
        if mode.is_none() && follows {
            values.push((FOLLOWS, false.into()));
        }
    }
    jsonc::set(settings, &values)
}

/// The themes that were picked, each for its mode, or why the hub can't have one.
pub fn themes(s: &System, app: &str, pick: &Pick) -> Result<Vec<(Appearance, Theme)>, String> {
    let find = |(mode, name): &(Option<Appearance>, String)| {
        let unknown = || "The hub can't read its colors".to_owned();
        let (is, colors) = file(s, app, name).ok_or_else(unknown)?;
        if let Some(mode) = mode.filter(|mode| *mode != is) {
            let [is, mode] = [is, mode].map(mode_name);
            return Err(format!("It's a {is} theme, picked for {mode} mode"));
        }
        let made = made(name, is, &colors).ok_or_else(unknown)?;
        Ok((is, ours(name, is, &made).unwrap_or(made)))
    };
    pick.themes.iter().map(find).collect()
}

/// The one ThemeSpace has by that name, if it's the same one.
fn ours(name: &str, mode: Appearance, made: &Theme) -> Option<Theme> {
    let words = [" Color Theme", " Theme", " Dark", " Light"];
    let shorter = words.iter().filter_map(|word| {
        let at = name.len().checked_sub(word.len())?;
        let end = name.get(at..)?;
        end.eq_ignore_ascii_case(word).then(|| &name[..at])
    });
    let has = |theme: &Theme| theme.palette(mode).map(|palette| palette.background);
    let wanted = has(made)?;
    let is_same = |theme: &Theme| {
        has(theme).is_some_and(|color| {
            let pairs = [
                (color.r, wanted.r),
                (color.g, wanted.g),
                (color.b, wanted.b),
            ];
            pairs.iter().all(|(a, b)| a.abs_diff(*b) < 3)
        })
    };
    [name]
        .into_iter()
        .chain(shorter)
        .filter_map(|name| shipped(name).map(|found| found.theme))
        .find(is_same)
}

/// What one of the app's theme files says, with those it builds on.
#[derive(Default)]
struct Colors {
    colors: Map<String, Value>,
    /// The last one for a scope counts.
    tokens: Vec<(String, String)>,
}

/// The file of a theme the app has, and what it's for.
fn file(s: &System, app: &str, name: &str) -> Option<(Appearance, Colors)> {
    for folder in code_themes(s, app) {
        let mut all: Vec<_> = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        // Older versions of one stay behind for a while.
        all.sort_by_key(|entry| std::cmp::Reverse(entry.file_name()));
        for extension in all.iter().map(fs::DirEntry::path) {
            let read = |file: &str| -> Option<Value> {
                jsonc::read(&read(&extension.join(file)).ok()??).ok()
            };
            let Some(about) = read("package.json") else {
                continue;
            };
            let words = read("package.nls.json").unwrap_or_default();
            let is_it = |theme: &&Value| {
                let label = theme["label"].as_str().unwrap_or_default();
                let key = label.strip_prefix('%').and_then(|l| l.strip_suffix('%'));
                let label = key.and_then(|key| words[key].as_str()).unwrap_or(label);
                theme["id"].as_str().unwrap_or(label) == name
            };
            let themes = about["contributes"]["themes"].as_array();
            let Some(theme) = themes.and_then(|all| all.iter().find(is_it)) else {
                continue;
            };
            let mode = match theme["uiTheme"].as_str() {
                Some("vs" | "hc-light") => Appearance::Light,
                _ => Appearance::Dark,
            };
            let mut found = Colors::default();
            found.take(&extension.join(theme["path"].as_str()?), 0)?;
            return Some((mode, found));
        }
    }
    None
}

impl Colors {
    fn take(&mut self, path: &Path, depth: u8) -> Option<()> {
        let theme = jsonc::read(&read(path).ok()??).ok()?;
        if let Some(under) = theme["include"].as_str().filter(|_| depth < 8) {
            self.take(&path.parent()?.join(under), depth + 1)?;
        }
        self.colors
            .extend(theme["colors"].as_object().cloned().unwrap_or_default());
        for token in theme["tokenColors"].as_array().into_iter().flatten() {
            let Some(color) = token["settings"]["foreground"].as_str() else {
                continue;
            };
            let scopes: Vec<String> = match &token["scope"] {
                Value::String(all) => all.split(',').map(|s| s.trim().to_owned()).collect(),
                Value::Array(all) => all
                    .iter()
                    .filter_map(|s| Some(s.as_str()?.to_owned()))
                    .collect(),
                _ => continue,
            };
            self.tokens
                .extend(scopes.into_iter().map(|scope| (scope, color.to_owned())));
        }
        Some(())
    }
}

/// A color as VS Code writes them, over another if some of that shows through.
fn color(text: &str, under: Option<Color>) -> Option<Color> {
    let digits = text.strip_prefix('#').filter(|d| d.is_ascii())?;
    let digits = match digits.len() {
        3 | 4 => digits.chars().flat_map(|c| [c, c]).collect(),
        _ => digits.to_owned(),
    };
    let solid = format!("#{}", digits.get(..6)?).parse().ok()?;
    match (digits.get(6..)?, under) {
        ("", _) => Some(solid),
        (rest, Some(under)) => {
            let part = u8::from_str_radix(rest, 16).ok()?;
            Some(under.mix(solid, f64::from(part) / 255.0))
        }
        (_, None) => Some(solid),
    }
}

/// A theme with the colors in a file of VS Code's. `core/lib/importers.ts` does the same.
fn made(name: &str, mode: Appearance, file: &Colors) -> Option<Theme> {
    let of = |key: &str, under| color(file.colors.get(key)?.as_str()?, under);
    let dark = mode == Appearance::Dark;
    let or = |found: Option<Color>, in_dark, in_light| {
        found.unwrap_or(Color::hex(if dark { in_dark } else { in_light }))
    };
    // What VS Code draws when a theme leaves these out, as some of its own do.
    let background = or(of("editor.background", None), 0x1e1e1e, 0xffffff);
    let foreground = of("editor.foreground", Some(background));
    let foreground = or(foreground, 0xbbbbbb, 0x333333);
    let first = |keys: &[&str]| keys.iter().find_map(|key| of(key, Some(background)));
    let mut overrides = Map::new();
    let mut add = |name: String, color: Option<Color>| {
        if let Some(color) = color {
            overrides.insert(name, color.to_string().into());
        }
    };
    let token = |scopes: &[&str]| {
        scopes.iter().find_map(|scope| {
            let (_, text) = file.tokens.iter().rfind(|(each, _)| each == scope)?;
            color(text, Some(background))
        })
    };
    for (role, scopes) in [
        ("syntaxKeyword", &["keyword", "keyword.control"][..]),
        ("syntaxString", &["string"]),
        ("syntaxNumber", &["constant.numeric"]),
        (
            "syntaxFunction",
            &["entity.name.function", "support.function"],
        ),
        ("syntaxType", &["entity.name.type", "support.type"]),
        ("syntaxComment", &["comment"]),
    ] {
        add(role.to_owned(), token(scopes));
    }
    let hues = [
        "Black", "Red", "Green", "Yellow", "Blue", "Magenta", "Cyan", "White",
    ];
    for (i, hue) in hues.iter().enumerate() {
        add(
            format!("ansi{i}"),
            first(&[&format!("terminal.ansi{hue}")[..]]),
        );
        let bright = format!("terminal.ansiBright{hue}");
        add(format!("ansi{}", i + 8), first(&[&bright[..]]));
    }
    add(
        "selection".to_owned(),
        first(&["editor.selectionBackground"]),
    );
    add(
        "border".to_owned(),
        first(&["editorGroup.border", "panel.border"]),
    );
    let accent = first(&["button.background", "textLink.foreground", "focusBorder"]);
    let warning = first(&["editorWarning.foreground", "terminal.ansiYellow"]);
    let error = first(&["editorError.foreground", "terminal.ansiRed"]);
    let muted = first(&["descriptionForeground", "editorLineNumber.foreground"]);
    let palette = json!({
        "background": background.to_string(),
        "surface": first(&["sideBar.background", "titleBar.activeBackground"])
            .unwrap_or(background.mix(foreground, if dark { 0.06 } else { 0.05 }))
            .to_string(),
        "foreground": foreground.to_string(),
        "muted": muted.unwrap_or(foreground.mix(background, 0.36)).to_string(),
        "accent": or(accent, 0x7aa2f7, 0x2563eb).to_string(),
        "success": or(first(&["terminal.ansiGreen"]), 0x9ece6a, 0x15803d).to_string(),
        "warning": or(warning, 0xe0af68, 0xb45309).to_string(),
        "error": or(error, 0xf7768e, 0xdc2626).to_string(),
        "overrides": overrides,
    });
    // The rest as in any theme that says nothing of it.
    let plain: Value = serde_json::from_str(&Theme::all().first()?.to_json()).ok()?;
    let short: String = name.chars().take(80).collect();
    let id: String = slugify(&short).chars().take(48).collect();
    let theme = json!({
        "schemaVersion": 1,
        // Never the same as one of ThemeSpace's, which looks different.
        "id": format!("{id}-{:06x}", background.to_u32()),
        "name": short,
        "description": "Imported from VS Code JSON.",
        "author": "Imported",
        "license": "Unspecified",
        "defaultAppearance": mode_name(mode),
        "modes": { mode_name(mode): palette },
        "fonts": {},
        "style": plain["style"],
        "targets": plain["targets"],
    });
    Theme::from_json(&theme.to_string()).ok()
}

#[cfg(all(test, unix))]
pub mod tests {
    use super::*;
    use crate::{follow::tests::computer, system::write};

    /// Themes someone installed, as they come: with comments, for a file that builds on
    /// another, and with names kept elsewhere.
    pub fn installed(s: &System) {
        let at = s.home.join(".vscode/extensions/someone.themes-1.0.0");
        for (file, text) in [
            (
                "package.json",
                r#"{"contributes": {"themes": [
                    {"id": "Deep", "label": "%deep%", "uiTheme": "vs-dark", "path": "./deep.json"},
                    {"label": "Dracula Theme", "uiTheme": "vs-dark", "path": "./dracula.json"},
                    {"label": "%day%", "uiTheme": "vs", "path": "./day.json"},
                    {"label": "Empty", "uiTheme": "vs-dark", "path": "./empty.json"}
                ]}}"#,
            ),
            ("package.nls.json", r#"{"deep": "Deep Sea", "day": "Day"}"#),
            (
                "deep.json",
                r##"// Mine
                {"include": "./under.json", "colors": {
                    "editor.background": "#012",
                    "editor.selectionBackground": "#ffffff80", // see-through
                },}"##,
            ),
            (
                "under.json",
                r##"{"colors": {"editor.background": "#ff0000", "editor.foreground": "#ddeeff"},
                    "tokenColors": [{"scope": "comment, string", "settings": {"foreground": "#778899"}},
                        {"scope": ["string"], "settings": {"foreground": "#99cc99"}},
                        {"settings": {"foreground": "#123456"}}]}"##,
            ),
            (
                "dracula.json",
                r##"{"colors": {"editor.background": "#282A36", "editor.foreground": "#F8F8F2"}}"##,
            ),
            (
                "day.json",
                r##"{"colors": {"editor.background": "#FFFFFF", "editor.foreground": "#222222"}}"##,
            ),
            ("empty.json", "{}"),
        ] {
            write(&at.join(file), text).unwrap();
        }
    }

    /// The hub's settings, with this for dark mode.
    fn dark(name: &str) -> Pick {
        let text = format!(
            r#"{{"{FOLLOWS}": true, "{}": "ThemeSpace Light", "{}": "{name}"}}"#,
            EACH[1].1, EACH[0].1
        );
        picked(&text).unwrap().unwrap()
    }

    #[test]
    fn only_the_settings_that_choose_a_theme_count() {
        let ours = format!(
            r#"{{"{FOLLOWS}": true, "{}": "ThemeSpace Light", "{}": "ThemeSpace Dark", // mine
            "cursor.other": 1,}}"#,
            EACH[1].1, EACH[0].1
        );
        assert_eq!(picked(&ours).unwrap(), None);
        assert_eq!(
            dark("Deep").themes,
            [(Some(Appearance::Dark), "Deep".to_owned())]
        );
        let one = picked(&format!(r#"{{"{ONE}": "Deep"}}"#)).unwrap().unwrap();
        assert_eq!(one.themes, [(None, "Deep".to_owned())]);
        assert!(picked("{\"half").is_err());
        assert_eq!(dark("").name(), "its default theme");
    }

    #[test]
    fn a_pick_becomes_the_theme_it_looks_like() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["code"]);
        installed(&s);
        let of = |name: &str| themes(&s, "vscode", &dark(name));

        let (mode, deep) = of("Deep").unwrap().remove(0);
        let colors = deep.colors(mode).unwrap();
        let said = [
            colors.background,
            colors.foreground,
            colors.selection,
            colors.syntax_string,
            colors.syntax_comment,
        ];
        assert_eq!(deep.name, "Deep");
        assert_eq!(
            said.map(|color| color.to_string()),
            ["#001122", "#ddeeff", "#808891", "#99cc99", "#778899"]
        );
        assert!(deep.palette(Appearance::Light).is_none());

        // ThemeSpace's own, when it's the same.
        assert_eq!(of("Dracula Theme").unwrap()[0].1.id, "dracula");
        assert!(of("Day").unwrap_err().contains("a light theme"));
        let (mode, empty) = of("Empty").unwrap().remove(0);
        let colors = empty.colors(mode).unwrap();
        let said = [colors.background, colors.foreground].map(|color| color.to_string());
        assert_eq!(said, ["#1e1e1e", "#bbbbbb"]);
        for unknown in ["Gone", "Deep Sea"] {
            assert!(of(unknown).unwrap_err().contains("can't read"), "{unknown}");
        }
        assert!(themes(&s, "cursor", &dark("Deep")).is_err());
    }

    #[test]
    fn a_theme_of_the_same_name_that_looks_different_isn_t_ours() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["code"]);
        installed(&s);
        let file = ".vscode/extensions/someone.themes-1.0.0/dracula.json";
        let other =
            r##"{"colors": {"editor.background": "#000000", "editor.foreground": "#ffffff"}}"##;
        write(&s.home.join(file), other).unwrap();
        let (_, theme) = themes(&s, "vscode", &dark("Dracula Theme"))
            .unwrap()
            .remove(0);
        assert_eq!(theme.name, "Dracula Theme");
        assert_eq!(theme.id, "dracula-theme-000000");
    }

    #[test]
    fn letting_go_puts_the_pick_where_the_app_looks() {
        let deep = dark("Deep");
        assert_eq!(
            keep("", &deep).unwrap(),
            format!("{{\n  \"{ONE}\": \"Deep\"\n}}\n")
        );
        let own = format!(r#"{{"{ONE}": "Comfy"}}"#);
        assert_eq!(
            keep(&own, &deep).unwrap(),
            format!(r#"{{"{ONE}": "Deep"}}"#)
        );
        let own = format!("{{\n  \"{ONE}\": \"Comfy\",\n  \"a\": 1\n}}");
        assert_eq!(keep(&own, &dark("")).unwrap(), "{\n  \"a\": 1\n}");
        assert_eq!(keep("", &dark("")).unwrap(), "");
        let own = format!(r#"{{"{FOLLOWS}": true, "{}": "Nord"}}"#, EACH[0].1);
        assert_eq!(keep(&own, &deep).unwrap(), own.replace("Nord", "Deep"));
    }
}
