//! The file of themes an app offers, which `Catalog::from_json` reads.
use std::{
    collections::{HashMap, HashSet},
    path::{Component, Path, PathBuf},
};

use serde::Serialize;
use serde_json::Value;
use themespace::{Added, Error};

use crate::{
    find::{Found, is_file},
    system::{read, write},
};

#[derive(Serialize)]
pub struct Done {
    file: String,
    pub written: bool,
    pub themes: Vec<String>,
    pub changed: Vec<String>,
    pub gone: Vec<String>,
}

/// An existing catalogue: what it was made from, and its themes.
fn before(text: &str) -> Option<(Vec<String>, Vec<Value>)> {
    let mut file: Value = serde_json::from_str(text).ok()?;
    let from = serde_json::from_value(file.get_mut("from")?.take()).ok()?;
    let themes = serde_json::from_value(file.get_mut("themes")?.take()).ok()?;
    Some((from, themes))
}

fn is_local(name: &str) -> bool {
    is_file(name) && !name.contains("://")
}

/// A full path without `.` and `..`.
fn full(path: &Path) -> Result<PathBuf, Error> {
    let path = std::path::absolute(path)
        .map_err(|error| Error(format!("Couldn't find {}: {error}.", path.display())))?;
    let mut full = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => drop(full.pop()),
            Component::CurDir => {}
            part => full.push(part),
        }
    }
    Ok(full)
}

/// How to get to a file from a folder.
fn from_folder(folder: &Path, file: &Path) -> String {
    let (a, b): (Vec<_>, Vec<_>) = (folder.components().collect(), file.components().collect());
    let shared = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    if shared == 0 {
        return file.to_string_lossy().into_owned();
    }
    let up = a[shared..].iter().map(|_| "..".to_owned());
    let down = b[shared..]
        .iter()
        .map(|part| part.as_os_str().to_string_lossy().into_owned());
    up.chain(down).collect::<Vec<_>>().join("/")
}

/// Writes the themes an app offers, or fetches the ones it lists again when none
/// are named. If one can't be found nothing is written.
pub fn write_catalog(
    file: &str,
    names: &[String],
    find: impl Fn(&str) -> Result<Vec<Found>, Error>,
) -> Result<Done, Error> {
    let path = full(Path::new(file))?;
    let folder = path.parent().unwrap_or(&path);
    let text = read(&path)?;
    let (listed, old) = match &text {
        Some(text) => before(text)
            .ok_or_else(|| Error(format!("{file} isn't a catalogue, so it was left alone.")))?,
        None => Default::default(),
    };
    // Paths are kept from the file's own folder, so it works from anywhere.
    let from = if names.is_empty() {
        listed
    } else {
        let kept = |name: &String| match is_local(name) {
            true => Ok(from_folder(folder, &full(Path::new(name))?)),
            false => Ok(name.clone()),
        };
        names.iter().map(kept).collect::<Result<_, Error>>()?
    };
    if from.is_empty() {
        return Err(Error(format!(
            "Name the themes for {file}, such as: nord KQMX-HTZR ./brand.theme.json"
        )));
    }
    let mut themes: Vec<Added> = Vec::new();
    for name in &from {
        let at = match is_local(name) {
            true => folder.join(name).to_string_lossy().into_owned(),
            false => name.clone(),
        };
        for Found { theme, code } in find(&at)? {
            match themes.iter().find(|added| added.theme.id == theme.id) {
                Some(same) if same.theme != theme => {
                    return Err(Error(format!(
                        "Two of these themes have the ID \"{}\". Rename one.",
                        theme.id
                    )));
                }
                Some(_) => {}
                None => themes.push(Added {
                    theme,
                    code,
                    private: false,
                }),
            }
        }
    }
    // A theme a line, so a review shows which ones changed.
    let lines: Vec<_> = themes.iter().map(line).collect();
    let made = format!(
        "{{\n\"from\": {},\n\"themes\": [\n{}\n]\n}}\n",
        serde_json::to_string(&from).expect("plain JSON"),
        lines.join(",\n")
    );
    let written = text.as_ref() != Some(&made);
    if written {
        write(&path, &made)?;
    }
    let id = |entry: &Value| entry["theme"]["id"].as_str().unwrap_or_default().to_owned();
    let ids: HashSet<_> = themes.iter().map(|added| &added.theme.id).collect();
    let was: HashMap<_, _> = old.iter().map(|entry| (id(entry), entry)).collect();
    let is_new = |added: &&Added| {
        let now = serde_json::to_value(added).expect("plain JSON");
        text.is_some() && was.get(&added.theme.id) != Some(&&now)
    };
    let name = |added: &Added| added.theme.name.clone();
    Ok(Done {
        file: file.to_owned(),
        written,
        changed: themes.iter().filter(is_new).map(name).collect(),
        gone: old
            .iter()
            .filter(|entry| !ids.contains(&id(entry)))
            .map(|entry| {
                entry["theme"]["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect(),
        themes: themes.iter().map(name).collect(),
    })
}

/// The code first, where a review looks for it.
fn line(added: &Added) -> String {
    let theme = serde_json::to_string(&added.theme).expect("plain JSON");
    match &added.code {
        Some(code) => format!("{{\"code\":\"{code}\",\"theme\":{theme}}}"),
        None => format!("{{\"theme\":{theme}}}"),
    }
}
