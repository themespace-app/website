//! Apps with a window of their own.
use std::{
    fs,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use themespace::{Appearance, Error, Mode, Theme, slugify};
use toml_edit::{InlineTable, Item, Table, value};

use super::{
    App, Change, Plan, darkest, file_name, lacks, single,
    terminals::{ended, toml},
};
use crate::{
    files::{Json, mode_name},
    jsonc,
    running::{called, of},
    system::{System, read, write},
    templates,
};

/// Its files, each in a folder.
fn added(app: &str, folder: &Path, theme: &Theme, mode: Mode) -> Vec<Change> {
    let files = templates::files(app, theme, mode).into_iter();
    files
        .map(|file| Change {
            path: folder.join(file.path),
            content: file.content,
            why: format!("Add the {} theme", theme.name),
        })
        .collect()
}

/// An app's settings folder: the computer's own, or the one Flatpak gives it.
fn folder_of(s: &System, name: &str, flatpak: &str) -> PathBuf {
    let own = s.config.join(name);
    let packed = s.home.join(".var/app").join(flatpak).join("config");
    let packed = packed.join(name);
    if !own.exists() && packed.exists() {
        packed
    } else {
        own
    }
}

pub fn vesktop_folder(s: &System) -> PathBuf {
    folder_of(s, "vesktop", "dev.vencord.Vesktop")
}

pub fn vesktop_found(s: &System) -> bool {
    s.which("vesktop").is_some() || vesktop_folder(s).exists()
}

pub fn vesktop_file(s: &System) -> PathBuf {
    vesktop_folder(s).join("settings/settings.json")
}

/// Its files are for Discord's light and dark, so both are on at once.
pub fn vesktop(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let path = vesktop_file(s);
    let folder = vesktop_folder(s).join("themes");
    let mut changes = added("betterdiscord", &folder, theme, mode);
    let names = changes
        .iter()
        .filter_map(|change| change.path.file_name()?.to_str());
    let names: Vec<Json> = names.map(Json::from).collect();
    let text = read(&path)?.unwrap_or_default();
    changes.push(Change {
        // In place of any other, which would cover some of it.
        content: jsonc::set(&text, &[("enabledThemes", names.into())])?,
        path,
        why: format!("Turn on {}", theme.name),
    });
    Ok(Plan {
        changes,
        ..Plan::default()
    })
}

fn obsidian_list(s: &System) -> PathBuf {
    folder_of(s, "obsidian", "md.obsidian.Obsidian").join("obsidian.json")
}

/// Where each vault keeps its settings.
pub fn vaults(s: &System) -> Vec<PathBuf> {
    let list = read(&obsidian_list(s)).ok().flatten().unwrap_or_default();
    let list: serde_json::Value = serde_json::from_str(&list).unwrap_or_default();
    let vaults = list["vaults"].as_object().into_iter().flatten();
    let paths = vaults.filter_map(|(_, vault)| vault["path"].as_str());
    let folders = paths.map(PathBuf::from).filter(|path| path.is_dir());
    folders.map(|path| path.join(".obsidian")).collect()
}

pub fn obsidian_found(s: &System) -> bool {
    !vaults(s).is_empty()
}

pub fn obsidian_file(s: &System) -> PathBuf {
    let first = vaults(s).into_iter().next();
    first.map_or_else(|| obsidian_list(s), |vault| vault.join("appearance.json"))
}

/// Each vault has settings and themes of its own.
pub fn obsidian(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let mut changes = Vec::new();
    let name = file_name(&theme.name);
    for vault in vaults(s) {
        let folder = vault.join("themes").join(&name);
        changes.extend(added("obsidian", &folder, theme, mode));
        let path = vault.join("appearance.json");
        let text = read(&path)?.unwrap_or_default();
        changes.push(Change {
            content: jsonc::set(&text, &[("cssTheme", (&*name).into())])?,
            path,
            why: format!("Set its theme to {}", theme.name),
        });
    }
    if changes.is_empty() {
        return Err(Error("Open a vault in it first.".to_owned()));
    }
    Ok(Plan {
        changes,
        ..Plan::default()
    })
}

/// An open one doesn't see that a theme was added, only that one changed. So it's
/// written again, once the settings ask for it.
pub fn obsidian_again(s: &System, app: &App) -> Result<(), Error> {
    if of(s, app).is_empty() {
        return Ok(());
    }
    thread::sleep(Duration::from_secs(1));
    for vault in vaults(s) {
        let settings = read(&vault.join("appearance.json"))?.unwrap_or_default();
        let settings: serde_json::Value = serde_json::from_str(&settings).unwrap_or_default();
        let Some(name) = settings["cssTheme"]
            .as_str()
            .filter(|name| !name.is_empty())
        else {
            continue;
        };
        let path = vault.join("themes").join(name).join("theme.css");
        if let Some(text) = read(&path)? {
            write(&path, &text)?;
        }
    }
    Ok(())
}

fn sublime_folder(s: &System) -> PathBuf {
    s.config.join("sublime-text/Packages/User")
}

pub fn sublime_file(s: &System) -> PathBuf {
    sublime_folder(s).join("Preferences.sublime-settings")
}

/// The colors of the text. Its tabs and sidebar take theirs from it.
pub fn sublime(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let path = sublime_file(s);
    let text = read(&path)?.unwrap_or_default();
    let slug = slugify(&theme.name);
    let named = |mode| Json::from(format!("{slug}-{}.sublime-color-scheme", mode_name(mode)));
    let values = match single(mode) {
        Some(one) => vec![("color_scheme", named(one))],
        None => vec![
            ("color_scheme", "auto".into()),
            ("light_color_scheme", named(Appearance::Light)),
            ("dark_color_scheme", named(Appearance::Dark)),
        ],
    };
    let mut changes = added("sublime", &sublime_folder(s), theme, mode);
    changes.push(Change {
        content: jsonc::set(&text, &values)?,
        path,
        why: format!("Set its colors to {}", theme.name),
    });
    Ok(Plan {
        changes,
        ..Plan::default()
    })
}

/// The settings of the newest one: each version has its own.
fn smartgit_folder(s: &System) -> Option<PathBuf> {
    let entries = fs::read_dir(s.config.join("smartgit"))
        .into_iter()
        .flatten();
    let versions = entries.flatten().filter_map(|entry| {
        let name = entry.file_name().into_string().ok()?;
        let numbers: Result<Vec<u32>, _> = name.split('.').map(str::parse).collect();
        Some((numbers.ok()?, entry.path()))
    });
    versions.max().map(|(_, path)| path)
}

pub fn smartgit_found(s: &System) -> bool {
    smartgit_folder(s).is_some()
}

pub fn smartgit_file(s: &System) -> PathBuf {
    let folder = smartgit_folder(s).unwrap_or_else(|| s.config.join("smartgit"));
    folder.join("dark-patch.theme")
}

/// It reads these by itself.
pub fn smartgit(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let folder = smartgit_folder(s).ok_or_else(|| Error("Open it once first.".to_owned()))?;
    Ok(Plan {
        changes: added("smartgit", &folder, theme, mode),
        ..Plan::default()
    })
}

pub fn gitcomet_file(s: &System) -> PathBuf {
    s.state.join("gitcomet/session.json")
}

/// One theme at a time, so the dark one.
pub fn gitcomet(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let path = gitcomet_file(s);
    let text = read(&path)?.ok_or_else(|| Error("Open it once first.".to_owned()))?;
    let shown = darkest(theme, mode)?;
    let key = slugify(&theme.name).replace('-', "_");
    let mut changes = added("gitcomet", &s.data[0].join("gitcomet/themes"), theme, mode);
    changes.push(Change {
        content: jsonc::set(
            &text,
            &[("theme_mode", format!("{key}_{}", mode_name(shown)).into())],
        )?,
        path,
        why: format!("Set its theme to {}", theme.name),
    });
    Ok(Plan {
        changes,
        ..Plan::default()
    })
}

pub fn warp_file(s: &System) -> PathBuf {
    s.config.join("warp-terminal/settings.toml")
}

pub fn warp(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let path = warp_file(s);
    let mut settings = toml(&path)?;
    let folder = s.data[0].join("warp-terminal/themes");
    let slug = slugify(&theme.name);
    let file = |mode| folder.join(format!("{slug}-{}.yaml", mode_name(mode)));
    let named = |mode| {
        let mut own = InlineTable::new();
        own.insert("name", format!("{} {}", theme.name, mode_name(mode)).into());
        own.insert("path", file(mode).display().to_string().into());
        let mut custom = InlineTable::new();
        custom.insert("custom", own.into());
        custom
    };
    let table = |table: Option<&mut Item>| match table {
        Some(table) if table.is_table_like() => Ok(()),
        _ => Err(Error(format!("{} has odd themes.", path.display()))),
    };
    let hidden = || {
        let mut table = Table::new();
        table.set_implicit(true);
        Item::Table(table)
    };
    let appearance = settings.entry("appearance").or_insert_with(hidden);
    table(Some(appearance))?;
    let themes = &mut appearance["themes"];
    if themes.is_none() {
        *themes = Item::Table(Table::new());
    }
    table(Some(themes))?;
    match single(mode) {
        Some(one) => {
            themes["system_theme"] = value(false);
            themes["theme"] = value(named(one));
        }
        None => {
            let mut both = InlineTable::new();
            both.insert("dark", named(Appearance::Dark).into());
            both.insert("light", named(Appearance::Light).into());
            themes["system_theme"] = value(true);
            themes["selected_system_themes"] = value(both);
        }
    }
    let used = match single(mode) {
        Some(one) => vec![one],
        None => vec![Appearance::Light, Appearance::Dark],
    };
    let mut changes = Vec::new();
    for mode in used {
        let c = theme.colors(mode).ok_or_else(|| lacks(theme, mode))?;
        let names = [
            "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
        ];
        let part = |colors: &[themespace::Color]| {
            let lines = names.iter().zip(colors);
            lines
                .map(|(name, color)| format!("    {name}: \"{color}\"\n"))
                .collect::<String>()
        };
        let details = match mode {
            Appearance::Dark => "darker",
            Appearance::Light => "lighter",
        };
        let content = format!(
            "name: {}\naccent: \"{}\"\nbackground: \"{}\"\nforeground: \"{}\"\ndetails: {details}\nterminal_colors:\n  normal:\n{}  bright:\n{}",
            serde_json::Value::from(format!("{} {}", theme.name, mode_name(mode))),
            c.accent,
            c.background,
            c.foreground,
            part(&c.ansi[..8]),
            part(&c.ansi[8..]),
        );
        changes.push(Change {
            path: file(mode),
            content,
            why: format!("Add the {} theme", theme.name),
        });
    }
    changes.push(Change {
        path,
        content: settings.to_string(),
        why: format!("Set its theme to {}", theme.name),
    });
    // An open one takes that long to see its files. Asked for one it hasn't seen, it
    // shows plain black.
    let wait = if warp_open(s) { 4 } else { 0 };
    Ok(Plan {
        changes,
        wait: Duration::from_secs(wait),
        ..Plan::default()
    })
}

fn warp_open(s: &System) -> bool {
    !called(s, "warp").is_empty()
}

/// An open Warp reads the colors again only when its settings change, so they do
/// for a moment.
pub fn warp_again(s: &System) -> Result<(), Error> {
    let path = warp_file(s);
    let Some(text) = read(&path)?.filter(|_| warp_open(s)) else {
        return Ok(());
    };
    let mut settings = toml(&path)?;
    settings["appearance"]["themes"]["system_theme"] = value(false);
    let other = settings.to_string();
    write(&path, &other)?;
    thread::sleep(Duration::from_millis(1500));
    if read(&path)?.is_some_and(|now| now == other) {
        write(&path, &text)?;
    }
    Ok(())
}

fn konsole_settings(s: &System) -> PathBuf {
    s.config.join("konsolerc")
}

/// The profile it starts with, if someone made one.
fn konsole_profile(s: &System) -> Option<PathBuf> {
    let settings = read(&konsole_settings(s)).ok()??;
    let name = ini(&settings, "Desktop Entry", "DefaultProfile")?;
    let path = s.data[0].join("konsole").join(name);
    path.exists().then_some(path)
}

pub fn konsole_file(s: &System) -> PathBuf {
    konsole_profile(s).unwrap_or_else(|| konsole_settings(s))
}

/// Its colors are part of a profile: the one it starts with, or one of the hub's.
pub fn konsole(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let folder = s.data[0].join("konsole");
    let shown = darkest(theme, mode)?;
    let mut changes = added("konsole", &folder, theme, mode);
    let scheme = format!("{}-{}", slugify(&theme.name), mode_name(shown));
    let set = |path: PathBuf, values: &[(&str, &str, &str)]| -> Result<Change, Error> {
        let mut text = read(&path)?.unwrap_or_default();
        for (section, key, value) in values {
            text = set_ini(&text, section, key, value);
        }
        Ok(Change {
            path,
            content: text,
            why: format!("Set its colors to {}", theme.name),
        })
    };
    let colors = ("Appearance", "ColorScheme", &*scheme);
    let file = format!("{}.profile", file_name(&theme.name));
    let ours = folder.join(&file);
    match konsole_profile(s).filter(|path| *path != ours) {
        Some(own) => changes.push(set(own, &[colors])?),
        None => {
            let named = [
                colors,
                ("General", "Name", &theme.name),
                ("General", "Parent", "FALLBACK/"),
            ];
            changes.push(set(ours, &named)?);
            changes.push(set(
                konsole_settings(s),
                &[("Desktop Entry", "DefaultProfile", &file)],
            )?);
        }
    }
    Ok(Plan {
        changes,
        ..Plan::default()
    })
}

/// Which lines a section has, without its name.
fn section(lines: &[&str], name: &str) -> Option<(usize, usize)> {
    let start = lines
        .iter()
        .position(|line| line.trim() == format!("[{name}]"))?
        + 1;
    let next = lines[start..].iter().position(|l| l.starts_with('['));
    Some((start, next.map_or(lines.len(), |at| start + at)))
}

fn ini<'a>(text: &'a str, name: &str, key: &str) -> Option<&'a str> {
    let lines: Vec<_> = text.lines().collect();
    let (start, end) = section(&lines, name)?;
    let mut values = lines[start..end].iter().filter_map(|line| {
        let (own, value) = line.split_once('=')?;
        (own.trim() == key).then_some(value.trim())
    });
    values.next_back()
}

fn set_ini(text: &str, name: &str, key: &str, value: &str) -> String {
    let line = format!("{key}={value}");
    let mut lines: Vec<_> = text.lines().collect();
    match section(&lines, name) {
        Some((start, end)) => {
            let is_it = |line: &&str| line.split('=').next().is_some_and(|own| own.trim() == key);
            match lines[start..end].iter().rposition(is_it) {
                Some(at) => lines[start + at] = &line,
                None => lines.insert(start, &line),
            }
            ended(lines.join("\n"))
        }
        None => {
            let gap = if text.trim().is_empty() { "" } else { "\n" };
            format!("{}{gap}[{name}]\n{line}\n", ended(text.to_owned()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_of_a_section_changes() {
        let text = "[A]\nx=1\n\n[B]\ny = 2\nx=3\n";
        assert_eq!(ini(text, "B", "x"), Some("3"));
        assert_eq!(ini(text, "A", "y"), None);
        assert_eq!(set_ini(text, "B", "x", "9"), text.replace("x=3", "x=9"));
        assert_eq!(
            set_ini(text, "A", "z", "9"),
            text.replace("[A]", "[A]\nz=9")
        );
        assert_eq!(set_ini("", "C", "z", "9"), "[C]\nz=9\n");
        assert_eq!(set_ini(text, "C", "z", "9"), format!("{text}\n[C]\nz=9\n"));
    }
}
