//! ThemeSpace's own extension, with its panel, for VS Code and those made from it. Its
//! source is in `vscode/`.
use std::{
    io::{self, Read as _, Write as _},
    path::{Path, PathBuf},
    process,
};

use serde_json::{Value, json};
use themespace::{Appearance, Error, Settings, Theme, hub::Pair};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::{App, Change, Code, Plan, code};
use crate::{
    files::{self, mode_name},
    picks,
    system::{System, read, remove, write},
};

/// `npm run hub` in `vscode/` makes it, and a test there says when it's old.
static PACKAGE: &[u8] = include_bytes!("../../data/vscode.vsix");
const ID: &str = "themespace.themespace";
const BOTH: [Appearance; 2] = [Appearance::Light, Appearance::Dark];

/// What VS Code calls the theme for a mode.
pub fn label(mode: Appearance) -> &'static str {
    match mode {
        Appearance::Light => "ThemeSpace Light",
        Appearance::Dark => "ThemeSpace Dark",
    }
}

fn theme_file(mode: Appearance) -> String {
    format!("dist/themes/{}.json", mode_name(mode))
}

fn package() -> ZipArchive<io::Cursor<&'static [u8]>> {
    ZipArchive::new(io::Cursor::new(PACKAGE)).expect("it was made with the hub")
}

/// The version the hub has.
fn version() -> String {
    let mut about = String::new();
    let mut package = package();
    let file = package.by_name("extension/package.json");
    let read = file.map(|mut file| file.read_to_string(&mut about));
    read.expect("likewise").expect("it's text");
    let about: Value = serde_json::from_str(&about).expect("it's JSON");
    about["version"].as_str().unwrap_or_default().to_owned()
}

/// The package with these files in place of its own, so its first theme is the right one.
fn package_with(files: &[(String, String)]) -> Vec<u8> {
    let mut package = package();
    let mut new = ZipWriter::new(io::Cursor::new(Vec::new()));
    for i in 0..package.len() {
        let file = package.by_index_raw(i).expect("it's counted");
        let other = files.iter().find(|(path, _)| {
            file.name()
                .strip_prefix("extension/")
                .is_some_and(|name| name == path)
        });
        let Some((_, content)) = other else {
            new.raw_copy_file(file).expect("it's in memory");
            continue;
        };
        let name = file.name().to_owned();
        new.start_file(name, SimpleFileOptions::default())
            .expect("every name is new");
        new.write_all(content.as_bytes()).expect("it's in memory");
    }
    new.finish().expect("it's in memory").into_inner()
}

/// Where it's installed, and its version. VS Code leaves the folder behind when it removes
/// one, so only its list tells.
fn installed(code: &Code, s: &System) -> Option<(PathBuf, String)> {
    let folder = s.home.join(code.extensions);
    let list = read(&folder.join("extensions.json")).ok()??;
    let list: Vec<Value> = serde_json::from_str(&list).ok()?;
    let is_it = |one: &&Value| {
        let id = one["identifier"]["id"].as_str().unwrap_or_default();
        id.eq_ignore_ascii_case(ID)
    };
    let one = list.iter().find(is_it)?;
    let path = folder.join(one["relativeLocation"].as_str()?);
    let version = one["version"].as_str().unwrap_or_default();
    path.exists().then(|| (path, version.to_owned()))
}

/// Whether removing it would find nothing: someone did already.
pub fn is_gone(s: &System, app: &App) -> bool {
    code(app).is_some_and(|code| installed(code, s).is_none())
}

fn is_older(version: &str, than: &str) -> bool {
    let numbers = |text: &str| -> Vec<u32> {
        let parts = text.split(['.', '-']);
        parts.map_while(|part| part.parse().ok()).collect()
    };
    numbers(version) < numbers(than)
}

/// Where the extension keeps what it has.
fn folder(app: &App, s: &System) -> PathBuf {
    beside(&(app.file)(s))
}

fn beside(settings: &Path) -> PathBuf {
    settings.with_file_name("globalStorage").join(ID)
}

/// The panel's settings, which are for the panel and the hub both.
pub fn settings(s: &System, app: &App) -> Option<PathBuf> {
    code(app).map(|_| folder(app, s).join("settings.json"))
}

/// The panel only takes a theme for a mode it has, so one without gets its other colors
/// for that.
fn half(theme: &Theme, mode: Appearance) -> Theme {
    if theme.palette(mode).is_some() {
        return theme.clone();
    }
    let both = Pair {
        light: theme.clone(),
        dark: theme.clone(),
    };
    let mut filled = both.as_one(&theme.name);
    filled.id.clone_from(&theme.id);
    filled
}

fn worn_in(settings: &Value) -> Option<[Theme; 2]> {
    let theme = |mode| Theme::from_json(&settings[mode_name(mode)].to_string()).ok();
    Some([theme(Appearance::Light)?, theme(Appearance::Dark)?])
}

fn halves(pair: &Pair) -> [Theme; 2] {
    [
        half(&pair.light, Appearance::Light),
        half(&pair.dark, Appearance::Dark),
    ]
}

/// What the panel has on, if that isn't the pair the hub gave it.
pub fn picked(s: &System, app: &App, given: &Pair) -> Option<Pair> {
    let text = read(&settings(s, app)?).ok()??;
    let now = worn_in(&serde_json::from_str(&text).ok()?)?;
    let had = halves(given);
    if now == had {
        return None;
    }
    let [light, dark] = now;
    // The half that stayed is the one the hub gave, however it had to be written.
    Some(Pair {
        light: if light == had[0] {
            given.light.clone()
        } else {
            light
        },
        dark: if dark == had[1] {
            given.dark.clone()
        } else {
            dark
        },
    })
}

/// A file as the hub left it, but for what's someone's own: the themes they made. Which one
/// is on goes back with VS Code's own settings.
pub fn without(path: &Path, now: &str, after: &str) -> String {
    if !path.ends_with("settings.json") {
        return after.to_owned();
    }
    let read = |text: &str| serde_json::from_str::<Value>(text).ok();
    let (Some(mut kept), Some(given)) = (read(now).filter(Value::is_object), read(after)) else {
        return now.to_owned();
    };
    for key in ["mode", "light", "dark"] {
        kept[key] = given[key].clone();
    }
    match kept == given {
        true => after.to_owned(),
        false => kept.to_string(),
    }
}

pub(super) fn plan(code: &Code, s: &System, pair: &Pair, temporary: &Path) -> Result<Plan, Error> {
    let file = code.file(s);
    let own = beside(&file).join("settings.json");
    let text = read(&own)?;
    let kept = text
        .as_deref()
        .and_then(|text| serde_json::from_str(text).ok());
    let kept = kept.filter(Value::is_object);
    let mut now = kept.unwrap_or_else(|| json!({"mode": "system", "changes": {}, "added": []}));
    let [light, dark] = halves(pair);
    let is_on = worn_in(&now).is_some_and(|[l, d]| (&l, &d) == (&light, &dark));
    let mode = now["mode"].as_str().unwrap_or("system").to_owned();
    let content = match text.filter(|_| is_on) {
        Some(text) => text,
        None => {
            now["light"] = json!(light);
            now["dark"] = json!(dark);
            now.to_string()
        }
    };
    // As the panel itself would write them.
    let mut worn = Settings::default();
    worn.changes = serde_json::from_value(now["changes"].clone()).unwrap_or_default();
    worn.wear(light, dark);
    let themes = BOTH.map(|mode| {
        let made = files::vscode(&worn.worn(mode)).themes;
        let end = format!("-{}.json", mode_name(mode));
        let made = made.into_iter().find(|file| file.path.ends_with(&end));
        (theme_file(mode), made.expect("it has this half").content)
    });

    let mut changes = vec![Change {
        path: own,
        content,
        why: "Put it on in the panel".to_owned(),
    }];
    let found = installed(code, s);
    let is_new = found.is_none();
    let found = found.filter(|(_, has)| !is_older(has, &version()));
    let package = temporary.join("themespace.vsix");
    let (install, remove) = code.commands(s, &package, ID)?;
    let mut plan = Plan::default();
    match found {
        // VS Code reads them again when they change, so once is enough.
        Some((at, _)) => changes.extend(themes.into_iter().map(|(path, content)| Change {
            path: at.join(path),
            content,
            why: "Change the colors".to_owned(),
        })),
        None => {
            plan.package = Some((package, package_with(&themes)));
            plan.after.push(install);
        }
    }
    // Someone's own copy stays.
    if is_new {
        plan.undo.push(remove);
    }
    let text = read(&file)?.unwrap_or_default();
    changes.push(Change {
        content: picks::choose(&text, &mode)?,
        path: file,
        why: "Set the color theme to ThemeSpace".to_owned(),
    });
    plan.changes = changes;
    Ok(plan)
}

/// Tells the panel which other apps change with this one, while the hub is open.
pub fn tell(s: &System, app: &App, others: &[String]) -> Result<(), Error> {
    let path = folder(app, s).join("group.json");
    match others {
        [] => remove(&path),
        _ => write(
            &path,
            &json!({"pid": process::id(), "apps": others}).to_string(),
        ),
    }
}

/// Removes what's only there for the hub.
pub fn forget(s: &System, app: &App) {
    if code(app).is_some() {
        let _ = tell(s, app, &[]);
        // Themes someone made there stay.
        let _ = std::fs::remove_dir(folder(app, s));
    }
}
