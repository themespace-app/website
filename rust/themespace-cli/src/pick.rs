//! What ThemeSpace's plugins inside other apps ask: which themes there are, and to put
//! one on. It works whether the hub's window is open or not.
use std::{collections::BTreeMap, path::PathBuf, thread};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use themespace::{
    Appearance, Error, Settings, Theme,
    hub::{Board, BoardApp, Hub, Pair},
};

use crate::{
    Args,
    apps::APPS,
    files::mode_name,
    follow::follow,
    print, problem, say,
    system::{self, System},
};

const BOTH: [Appearance; 2] = [Appearance::Light, Appearance::Dark];

/// The colors a plugin can show a theme with.
const SHOWN: [&str; 16] = [
    "background",
    "surface",
    "hover",
    "border",
    "foreground",
    "muted",
    "accent",
    "accentFill",
    "accentForeground",
    "selection",
    "syntaxKeyword",
    "syntaxString",
    "syntaxFunction",
    "syntaxNumber",
    "syntaxType",
    "syntaxComment",
];

/// Where one says what it did, for the hub's window to tell.
fn note(s: &System) -> PathBuf {
    s.state.join("themespace/hub/picked-in")
}

#[derive(Serialize, Deserialize)]
pub struct Note {
    pub app: String,
    /// The group, or the app on its own.
    pub item: String,
    pub pair: Pair,
}

/// What was picked in an app since this was last asked.
pub fn heard(s: &System) -> Option<Note> {
    let text = system::read(&note(s)).ok()??;
    let _ = system::remove(&note(s));
    serde_json::from_str(&text).ok()
}

/// What the hub's window keeps, which has the person's own themes.
fn own(s: &System) -> Vec<Theme> {
    #[derive(Deserialize)]
    struct Saved {
        settings: Settings,
    }
    let text = system::read(&s.config.join("themespace/hub.json"));
    let saved = text.ok().flatten().and_then(|text| {
        let saved: Saved = serde_json::from_str(&text).ok()?;
        Some(saved.settings.added().to_vec())
    });
    let added = saved.unwrap_or_default().into_iter();
    added.map(|added| added.theme).collect()
}

/// Those worn now, the person's own, and then every other. The first with an ID counts.
fn themes(s: &System, worn: Option<&Pair>) -> Vec<Theme> {
    let worn = worn.into_iter().flat_map(|pair| [&pair.dark, &pair.light]);
    let mut all: Vec<Theme> = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    let every = worn
        .cloned()
        .chain(own(s))
        .chain(Theme::all().iter().cloned());
    for theme in every {
        if ids.insert(theme.id.clone()) {
            all.push(theme);
        }
    }
    all
}

/// What a group or an app on its own has on.
struct Here<'a> {
    app: &'a BoardApp,
    item: String,
    members: Vec<&'a BoardApp>,
}

fn here<'a>(board: &'a Board, id: &str) -> Result<Here<'a>, Error> {
    let Some(app) = board.app(id).filter(|app| app.by_hub) else {
        let name = crate::apps::name_of(id);
        return problem(format!("{name} isn't in the ThemeSpace hub."));
    };
    Ok(Here {
        item: app.group.clone().unwrap_or_else(|| id.to_owned()),
        members: match &app.group {
            Some(group) => board.members(group).collect(),
            None => vec![app],
        },
        app,
    })
}

/// The pair with a theme put on: for both modes, or the one it has or someone chose.
fn with(pair: Option<&Pair>, theme: &Theme, mode: Option<Appearance>) -> Pair {
    let only = BOTH.into_iter().find(|mode| {
        let other = BOTH.into_iter().find(|other| other != mode);
        other.is_some_and(|other| theme.palette(other).is_none())
    });
    let mode = mode.or(only);
    let mut new = pair.cloned().unwrap_or_else(|| Pair {
        light: theme.clone(),
        dark: theme.clone(),
    });
    if mode != Some(Appearance::Dark) {
        new.light = theme.clone();
    }
    if mode != Some(Appearance::Light) {
        new.dark = theme.clone();
    }
    new
}

pub fn pick(s: &System, args: &Args) -> Result<(), Error> {
    let folder =
        Hub::folder().ok_or_else(|| Error("The hub only works on Linux for now.".to_owned()))?;
    pick_in(s, &Hub::new(&folder, "Hub"), args)
}

pub fn pick_in(s: &System, hub: &Hub, args: &Args) -> Result<(), Error> {
    let Some([id]) = args.app.as_deref() else {
        return problem("Say which app: themespace pick nord --app neovim");
    };
    let board = hub.board()?;
    let here = here(&board, id)?;
    let themes = themes(s, here.app.wears.as_ref());
    let Some(wanted) = args.rest.first() else {
        list(&here, &themes, args);
        return Ok(());
    };
    let Some(theme) = themes.iter().find(|theme| theme.id == *wanted) else {
        return problem(format!("There's no theme called \"{wanted}\"."));
    };
    let mode = match args.mode.as_deref() {
        None | Some("both") => None,
        Some("light") => Some(Appearance::Light),
        Some("dark") => Some(Appearance::Dark),
        Some(_) => return problem("The mode is light, dark or both."),
    };
    if let Some(mode) = mode.filter(|mode| theme.palette(*mode).is_none()) {
        return problem(format!("{} has no {} mode.", theme.name, mode_name(mode)));
    }
    let pair = with(here.app.wears.as_ref(), theme, mode);
    put_on(s, hub, &here, &pair)?;
    let names: Vec<_> = here.members.iter().map(|app| &*app.name).collect();
    match args.json {
        true => print(&json!({ "theme": pair.name(), "apps": names })),
        false => say(format!("{} on {}.", pair.name(), names.join(", "))),
    }
    Ok(())
}

fn put_on(s: &System, hub: &Hub, here: &Here, pair: &Pair) -> Result<(), Error> {
    let said = Note {
        app: here.app.program.clone(),
        item: here.item.clone(),
        pair: pair.clone(),
    };
    // First, so an open hub finds it once it hears of the change. Without it, the hub
    // only says less.
    let text = serde_json::to_string(&said).expect("plain JSON");
    let _ = system::write(&note(s), &text);
    hub.wear(&BTreeMap::from([(here.item.clone(), pair.clone())]))?;
    // An open hub does this too. Only one gets to change an app, and then the other
    // finds nothing left to do.
    let failed: Vec<_> = thread::scope(|scope| {
        let ours = here.members.iter().filter(|app| app.by_hub);
        let known = ours.filter_map(|app| APPS.iter().find(|known| known.id == app.program));
        let all: Vec<_> = known
            .map(|app| (app, scope.spawn(|| follow(s, app, Some(pair)))))
            .collect();
        let done = all.into_iter().map(|(app, one)| (app, one.join()));
        done.filter_map(|(app, one)| match one {
            Ok(Ok(())) => None,
            Ok(Err(error)) => Some(format!("{}: {error}", app.name)),
            Err(_) => Some(format!("{}: it couldn't be changed.", app.name)),
        })
        .collect()
    });
    match failed[..] {
        [] => Ok(()),
        _ => problem(failed.join("\n")),
    }
}

fn shown(theme: &Theme, mode: Appearance) -> Value {
    if theme.palette(mode).is_none() {
        return Value::Null;
    }
    let Some(colors) = theme.colors(mode) else {
        return Value::Null;
    };
    let colors = colors.iter().filter(|(name, _)| SHOWN.contains(&&**name));
    let colors = colors.map(|(name, color)| (name.to_string(), json!(color.to_string())));
    Value::Object(colors.collect::<Map<_, _>>())
}

fn list(here: &Here, themes: &[Theme], args: &Args) {
    let worn = |mode| -> Option<&str> {
        let pair = here.app.wears.as_ref()?;
        Some(match mode {
            Appearance::Light => &pair.light.id,
            Appearance::Dark => &pair.dark.id,
        })
    };
    let [light, dark] = BOTH.map(worn);
    // For plugins in a language that can't read JSON: what's worn, and then a theme each.
    if args.lines {
        let names: Vec<_> = others(here).collect();
        let none = String::new;
        // Lazygit would list what's worn as a theme too.
        if here.app.program != "lazygit" {
            say(format!(
                "{}\t{}\t{}",
                light.unwrap_or_default(),
                dark.unwrap_or_default(),
                names.join(", ")
            ));
        }
        for theme in themes {
            let colors = theme.colors(theme.default_appearance());
            let [back, front, accent] = colors.map_or([none(), none(), none()], |c| {
                [c.background, c.foreground, c.accent].map(|color| color.to_string())
            });
            let has = match BOTH.map(|mode| theme.palette(mode).is_some()) {
                [true, false] => "light",
                [false, true] => "dark",
                _ => "both",
            };
            let name = theme.name.replace(char::is_control, " ");
            say(format!(
                "{}\t{name}\t{has}\t{back}\t{front}\t{accent}",
                theme.id
            ));
        }
        return;
    }
    if !args.json {
        for theme in themes {
            say(format!("{:24} {}", theme.id, theme.name));
        }
        return;
    }
    let all = themes.iter().map(|theme| {
        json!({
            "id": theme.id,
            "name": theme.name,
            "light": shown(theme, Appearance::Light),
            "dark": shown(theme, Appearance::Dark),
        })
    });
    let all = json!({
        "app": here.app.name,
        "others": others(here).collect::<Vec<_>>(),
        "light": light,
        "dark": dark,
        "themes": all.collect::<Vec<_>>(),
    });
    // On one line, as it's only for programs.
    say(all.to_string());
}

/// The other apps a pick changes.
fn others<'a>(here: &'a Here) -> impl Iterator<Item = &'a str> {
    let others = here.members.iter();
    let others = others.filter(|app| app.program != here.app.program);
    others.map(|app| &*app.name)
}
