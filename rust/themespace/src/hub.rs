//! The folder that apps on one computer share themes through. The rules are in
//! `specs/themespace-everywhere/slices/14-hub.md`.
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fs::{self, File},
    hash::{BuildHasher as _, Hasher as _, RandomState},
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    thread,
    time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

mod board;
mod waiting;

pub use board::{Board, BoardApp, BoardGroup, Change, Piece};
pub use waiting::Waiting;

use crate::{
    Added, Appearance, Error, Settings, Theme, app_name, colors::can_override, private_file,
    slugify,
};

/// The newest file this can read.
const VERSION: u32 = 1;

/// What an app last saw in the folder. It's kept in the app's own settings, so an
/// app that lost those never looks like it removed every theme.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Seen {
    /// Which folder this was. A new one starts over.
    folder: String,
    /// The mark of each shared theme.
    themes: BTreeMap<String, String>,
    /// The mark of what this app wore.
    worn: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    group: Option<String>,
}

impl Settings {
    /// Whether this app shares its themes with others on this computer.
    pub fn is_shared(&self) -> bool {
        self.seen.is_some()
    }

    /// Whether this app is in a group, whose apps change theme together.
    pub fn is_grouped(&self) -> bool {
        self.seen.as_ref().is_some_and(|s| s.group.is_some())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Shared {
    version: u32,
    id: String,
    /// By the path of each one's program.
    #[serde(default)]
    apps: BTreeMap<String, SharingApp>,
    /// By an ID of its own. Kept as they came, as themes are.
    #[serde(default)]
    groups: BTreeMap<String, Value>,
    /// Kept as they came, so what a newer version adds to one isn't lost.
    #[serde(default)]
    themes: BTreeMap<String, Value>,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// An app that shares its themes, or one the hub themes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct SharingApp {
    name: String,
    /// It doesn't know this folder. The hub's window changes its settings.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    by_hub: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    group: Option<String>,
    /// So another app can start a group with what this one wears. Null is a theme of
    /// its own, which only one the hub themes can have.
    #[serde(default)]
    wears: Value,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// Apps that change theme together.
#[derive(Serialize, Deserialize)]
struct Group {
    /// What someone called it, if they did.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    name: String,
    /// Nothing while every app in it has its own.
    #[serde(default)]
    wears: Option<Pair>,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// The themes chosen for light and dark.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pair {
    pub light: Theme,
    pub dark: Theme,
}

impl Pair {
    /// Both names, or the one they share.
    pub fn name(&self) -> String {
        match self.light.name == self.dark.name {
            true => self.light.name.clone(),
            false => format!("{} / {}", self.light.name, self.dark.name),
        }
    }

    /// One theme that looks like each of them in its mode, for an app that only
    /// takes one.
    pub fn as_one(&self, name: &str) -> Theme {
        let palette = |theme: &Theme, appearance| {
            let nearest = theme.nearest(appearance);
            let colors = theme.colors(nearest).expect("a theme has the nearest");
            let mut palette = theme.palette(nearest).expect("likewise").clone();
            palette.foreground = colors.foreground;
            palette.muted = colors.muted;
            // Every one, so it doesn't matter what they were worked out from.
            let rest = colors.iter().filter(|(name, _)| can_override(name));
            palette.overrides = rest.collect();
            Some(palette)
        };
        let mut one = self.dark.clone();
        one.id = slugify(name);
        name.clone_into(&mut one.name);
        one.light = palette(&self.light, Appearance::Light);
        one.dark = palette(&self.dark, Appearance::Dark);
        one.default_appearance = Appearance::Dark;
        // It's in the colors already.
        one.style.contrast = 100.0;
        one
    }
}

/// Another app that shares its themes, or a group of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// What to call it: the app, what someone named the group, or the apps in it.
    pub name: String,
    /// The other apps in it.
    pub apps: Vec<String>,
    /// Whether this app is in it too.
    pub joined: bool,
    /// Whether there's a theme to take from it.
    wears: bool,
    at: At,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum At {
    /// The path of its program.
    App(String),
    Group(String),
}

impl Place {
    pub fn is_group(&self) -> bool {
        matches!(self.at, At::Group(_))
    }

    /// One line on what it is, or what joining does. `grouped` is whether the app
    /// that shows this is in a group already.
    pub fn about(&self, grouped: bool) -> String {
        let apps = listed(&self.apps);
        // A name someone chose says nothing about who's in it.
        let named = self.name != apps;
        match (&self.at, self.joined, grouped) {
            (_, true, _) if named => format!("{apps} and this app change theme together"),
            (_, true, _) => match self.apps.len() {
                1 => "Changes theme together with this app".to_owned(),
                _ => "Change theme together with this app".to_owned(),
            },
            (At::App(_), _, true) => "Shares themes".to_owned(),
            (_, _, false) if !self.wears => {
                format!("Group to give {apps} this app's theme, and change theme together")
            }
            (At::App(_), ..) => format!("Group to wear {apps}'s theme, and change theme together"),
            (At::Group(_), _, true) if named => format!("{apps} change theme together"),
            (At::Group(_), _, true) => "Change theme together".to_owned(),
            (At::Group(_), ..) if named => {
                format!("Join {apps} to wear their theme, and change theme together")
            }
            (At::Group(_), ..) => "Join to wear their theme, and change theme together".to_owned(),
        }
    }
}

fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [one, two] => format!("{one} and {two}"),
        [one, two, more @ ..] => format!("{one}, {two} and {} more", more.len()),
    }
}

/// Where an app goes when it syncs.
enum Move<'a> {
    Stay,
    To(&'a At),
    Leave,
    /// Anyone's, not only this app's.
    Change(&'a Change),
}

/// What someone should know after [`Hub::sync`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Synced {
    /// This app and its group both changed theme while apart, so it kept its own
    /// and is no longer in the group.
    pub left_group: bool,
}

/// A theme that was changed here and in another app. Each keeps its own until
/// someone chooses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp(SystemTime, u64);

/// An app's place in the folder. Only [`share`](Self::share) makes the folder.
#[derive(Clone, Debug)]
pub struct Hub {
    folder: PathBuf,
    program: String,
    name: String,
    /// The file as it was last read, if there was one. The outer `None` reads again.
    stamp: Option<Option<Stamp>>,
    places: Vec<Place>,
    clashes: Vec<Clash>,
    waiting: waiting::Heard,
}

/// Which of two changed copies of a theme to keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    Mine,
    Theirs,
}

/// One line on how things stand, for the row that opens these settings.
pub fn summary(settings: &Settings, places: &[Place], clashes: &[Clash]) -> String {
    if let [clash, ..] = clashes {
        return format!(
            "{} was changed in two apps. Choose which to keep.",
            clash.name
        );
    }
    if !settings.is_shared() {
        return "Share your themes, or change theme together".to_owned();
    }
    if let Some(group) = places.iter().find(|place| place.joined) {
        return format!("Grouped with {}", listed(&group.apps));
    }
    let mut apps: Vec<_> = places.iter().flat_map(|p| p.apps.clone()).collect();
    apps.sort_by_key(|name| name.to_lowercase());
    match apps[..] {
        [] => "On. Now turn it on in another app too.".to_owned(),
        _ => format!("Sharing themes with {}", listed(&apps)),
    }
}

/// A new ID that nothing else has.
fn new_id() -> String {
    format!("{:016x}", RandomState::new().build_hasher().finish())
}

fn uncoded(added: &Added) -> Added {
    Added {
        theme: added.theme.clone(),
        code: None,
        private: false,
    }
}

/// A short mark of something, the same for the same JSON.
pub(crate) fn mark(value: &impl Serialize) -> String {
    let text = serde_json::to_string(value).expect("a theme is plain JSON");
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

fn stamp(file: &Path) -> Option<Stamp> {
    let about = fs::metadata(file).ok()?;
    Some(Stamp(about.modified().ok()?, about.len()))
}

fn read<T: for<'a> Deserialize<'a>>(value: &Value) -> Option<T> {
    T::deserialize(value).ok()
}

fn write(value: &impl Serialize) -> Value {
    serde_json::to_value(value).expect("a theme is plain JSON")
}

impl Hub {
    /// Where the folder is on this computer, for systems it has been tried on.
    pub fn folder() -> Option<PathBuf> {
        if !cfg!(target_os = "linux") {
            return None;
        }
        let data = env::var_os("XDG_DATA_HOME").map(PathBuf::from);
        let data = data.filter(|path| path.is_absolute());
        let data = data.or_else(|| Some(env::home_dir()?.join(".local/share")))?;
        Some(data.join("themespace"))
    }

    /// This app's place in a folder. `name` is what people call the app.
    pub fn new(folder: &Path, name: &str) -> Self {
        // An AppImage runs from somewhere new each time.
        let program = env::var_os("APPIMAGE").map(PathBuf::from);
        let program = program.or_else(|| env::current_exe().ok());
        let program = program.unwrap_or_else(|| app_name().into());
        let program = program.to_string_lossy();
        // Linux adds this once an update has replaced the running program.
        let program = program.strip_suffix(" (deleted)").unwrap_or(&program);
        Self::of_program(folder, name, program)
    }

    /// For tests, where one program stands in for several.
    #[doc(hidden)]
    pub fn of_program(folder: &Path, name: &str, program: &str) -> Self {
        Self {
            folder: folder.to_owned(),
            program: program.to_owned(),
            name: name.to_owned(),
            stamp: None,
            places: Vec::new(),
            clashes: Vec::new(),
            waiting: waiting::Heard::default(),
        }
    }

    /// The other apps that share and their groups, as of the last sync. The one
    /// this app is in comes first.
    pub fn places(&self) -> &[Place] {
        &self.places
    }

    /// Themes to ask someone about.
    pub fn clashes(&self) -> &[Clash] {
        &self.clashes
    }

    fn file(&self) -> PathBuf {
        self.folder.join("hub.json")
    }

    fn look(&self) -> Option<Stamp> {
        stamp(&self.file())
    }

    /// Whether another app changed something since the last sync. It only looks at
    /// the file's date, so ask as often as you like.
    pub fn has_news(&self) -> bool {
        Some(self.look()) != self.stamp
    }

    /// Whether there's news since the last glance, or a change that waits came or
    /// went. For a thread that only wakes the app.
    pub fn glance(&mut self) -> bool {
        let news = self.has_news();
        self.stamp = Some(self.look());
        self.glance_waiting() || news
    }

    /// Starts sharing this app's themes.
    pub fn share(&mut self, settings: &mut Settings) -> Result<Synced, Error> {
        let mut next = settings.clone();
        next.seen.get_or_insert_default();
        self.commit(settings, next, &Move::Stay)
    }

    /// Stops sharing. Every theme stays where it is.
    pub fn stop(&mut self, settings: &mut Settings) -> Result<(), Error> {
        let mut next = settings.clone();
        next.seen = None;
        self.commit(settings, next, &Move::Stay).map(drop)
    }

    /// Groups this app with another, or puts it in a group. It takes what they
    /// wear, and changes theme together with them from now on.
    pub fn join(&mut self, settings: &mut Settings, place: &Place) -> Result<Synced, Error> {
        let next = settings.clone();
        self.commit(settings, next, &Move::To(&place.at))
    }

    /// Takes this app out of its group. It keeps what it wears.
    pub fn leave(&mut self, settings: &mut Settings) -> Result<Synced, Error> {
        let next = settings.clone();
        self.commit(settings, next, &Move::Leave)
    }

    /// Brings `settings` and the folder in step, if this app shares. Save the
    /// settings when they changed. When it fails, neither did.
    pub fn sync(&mut self, settings: &mut Settings) -> Result<Synced, Error> {
        if !settings.is_shared() {
            return Ok(Synced::default());
        }
        let next = settings.clone();
        self.commit(settings, next, &Move::Stay)
    }

    /// Settles a clash.
    pub fn settle(
        &mut self,
        settings: &mut Settings,
        id: &str,
        keep: Keep,
    ) -> Result<Synced, Error> {
        let mut next = settings.clone();
        let theirs = self.open()?.and_then(|shared| read(shared.themes.get(id)?));
        if let (Some(theirs), Some(seen)) = (theirs, &mut next.seen) {
            let theirs: Added = theirs;
            // Having seen theirs, mine is the newer.
            seen.themes.insert(id.to_owned(), mark(&theirs));
            if keep == Keep::Theirs {
                next.keep(theirs);
            }
        }
        self.commit(settings, next, &Move::Stay)
    }

    fn open(&self) -> Result<Option<Shared>, Error> {
        let text = match fs::read_to_string(self.file()) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(Error("Couldn't read the shared themes.".to_owned())),
        };
        let value: Value = serde_json::from_str(&text).unwrap_or_default();
        if value["version"].as_u64() > Some(VERSION.into()) {
            return Err(Error(
                "A newer app shares themes in a way this one can't read. Try updating it."
                    .to_owned(),
            ));
        }
        read(&value).map(Some).ok_or_else(|| {
            Error(format!(
                "The shared themes are damaged, so they were left alone: {}",
                self.file().display()
            ))
        })
    }

    /// `None` when another program keeps it.
    fn lock(&self, name: &str) -> io::Result<Option<File>> {
        private_file::folder(&self.folder)?;
        let lock = private_file::open(&self.folder.join(name))?;
        for _ in 0..20 {
            if lock.try_lock().is_ok() {
                return Ok(Some(lock));
            }
            thread::sleep(Duration::from_millis(5));
        }
        Ok(None)
    }

    /// Merges `next` with the folder and, if that worked, makes it `settings`.
    fn commit(
        &mut self,
        settings: &mut Settings,
        next: Settings,
        to: &Move,
    ) -> Result<Synced, Error> {
        // Before reading, so a change during it is news.
        self.stamp = Some(self.look());
        let before = self.open()?;
        let mut merged = next.clone();
        let mut done = self.merge(before.as_ref(), &mut merged, to);
        if done.shared != before {
            let failed = |_| Error("Couldn't save the shared themes.".to_owned());
            // It's held for a moment. An app that draws can't wait for one that's stuck.
            let Some(_lock) = self.lock("hub.lock").map_err(failed)? else {
                self.stamp = None;
                return Err(Error(
                    "Another app is saving the shared themes. Try again.".to_owned(),
                ));
            };
            // Someone else may have been first.
            let before = self.open()?;
            merged = next;
            done = self.merge(before.as_ref(), &mut merged, to);
            if let Some(shared) = done.shared.as_ref().filter(|s| Some(*s) != before.as_ref()) {
                let text = serde_json::to_string(shared).expect("plain JSON");
                private_file::write(&self.file(), &text).map_err(failed)?;
            }
            self.stamp = Some(self.look());
        }
        self.places = done.places;
        self.clashes = done.clashes;
        *settings = merged;
        Ok(done.synced)
    }

    fn merge(&self, before: Option<&Shared>, settings: &mut Settings, to: &Move) -> Merged {
        let mut shared = before.cloned();
        let Some(mut seen) = settings.seen.take() else {
            if let Some(shared) = &mut shared {
                shared.apps.remove(&self.program);
                shared.tidy();
            }
            return Merged {
                shared,
                ..Merged::default()
            };
        };
        let mut file = shared.unwrap_or_else(|| Shared {
            version: VERSION,
            id: new_id(),
            apps: BTreeMap::new(),
            themes: BTreeMap::new(),
            groups: BTreeMap::new(),
            rest: Map::new(),
        });
        let wore = mark(&worn(settings));
        let known = seen.folder == file.id;
        if !known {
            // Nothing in it was removed: this app has never seen it.
            seen.themes.clear();
            seen.folder = file.id.clone();
            seen.worn.clone_from(&wore);
        }
        if let Move::Change(change) = to {
            file.change(change);
        }
        match to {
            // Another app may have moved this one.
            Move::Stay | Move::Change(_) => {
                if let Some(this) = file.apps.get(&self.program) {
                    seen.group.clone_from(&this.group);
                }
            }
            Move::Leave => seen.group = None,
            Move::To(at) => {
                if let Some(group) = file.group_at(at) {
                    seen.group = Some(group);
                    // As if they had agreed on this, so what they wear is the news.
                    seen.worn.clone_from(&wore);
                }
            }
        }
        let clashes = file.merge_themes(&mut seen, settings);
        if known && seen.group.is_none() && !matches!(to, Move::Leave) {
            file.take_worn(&self.program, &seen, settings, &wore);
        }
        let left_group = file.merge_worn(&mut seen, settings, &wore);
        let wears = worn(settings);
        seen.worn = mark(&wears);
        let rest = file.apps.remove(&self.program).map(|this| this.rest);
        let this = SharingApp {
            name: self.name.clone(),
            by_hub: false,
            group: seen.group.take(),
            wears: write(&wears),
            rest: rest.unwrap_or_default(),
        };
        file.apps.insert(self.program.clone(), this);
        file.tidy();
        // Its group ends with the last of the others.
        let this = file.apps.get(&self.program);
        seen.group = this.and_then(|this| this.group.clone());
        settings.seen = Some(seen);
        Merged {
            places: file.places(&self.program),
            shared: Some(file),
            clashes,
            synced: Synced { left_group },
        }
    }
}

#[derive(Default)]
struct Merged {
    shared: Option<Shared>,
    places: Vec<Place>,
    clashes: Vec<Clash>,
    synced: Synced,
}

/// What an app's settings have chosen for light and dark.
fn worn(settings: &Settings) -> Pair {
    Pair {
        light: settings.light.clone(),
        dark: settings.dark.clone(),
    }
}

impl Shared {
    /// Forgets apps that are gone, and groups with fewer than two.
    fn tidy(&mut self) {
        self.apps
            .retain(|program, app| app.by_hub || Path::new(program).exists());
        let mut sizes = BTreeMap::new();
        for group in self.apps.values().filter_map(|app| app.group.clone()) {
            *sizes.entry(group).or_insert(0) += 1;
        }
        for app in self.apps.values_mut() {
            let ends = |id: &mut String| sizes.get(id) == Some(&1) || !self.groups.contains_key(id);
            let ended = app.group.take_if(ends);
            // It may not have heard what the group wore last.
            if let Some(group) = ended.and_then(|id| self.groups.get(&id)) {
                app.wears = group["wears"].clone();
            }
        }
        self.groups.retain(|id, _| sizes.get(id) > Some(&1));
    }

    /// The group there, which it starts if that's an app on its own. `None` if
    /// it's gone.
    fn group_at(&mut self, at: &At) -> Option<String> {
        let program = match at {
            At::Group(id) => return self.groups.contains_key(id).then(|| id.clone()),
            At::App(program) => program,
        };
        let app = self.apps.get_mut(program)?;
        if app.group.is_none() {
            let group = Group {
                name: String::new(),
                wears: read(&app.wears)?,
                rest: Map::new(),
            };
            let id = new_id();
            self.groups.insert(id.clone(), write(&group));
            app.group = Some(id);
        }
        app.group.clone()
    }

    /// Everything but the app whose program this is.
    fn places(&self, program: &str) -> Vec<Place> {
        let mut places: Vec<Place> = Vec::new();
        for (path, app) in self.apps.iter().filter(|(path, _)| *path != program) {
            let at = match &app.group {
                Some(id) => At::Group(id.clone()),
                None => At::App(path.clone()),
            };
            match places.iter_mut().find(|place| place.at == at) {
                Some(place) => place.apps.push(app.name.clone()),
                None => places.push(Place {
                    name: String::new(),
                    apps: vec![app.name.clone()],
                    joined: false,
                    wears: match &app.group {
                        Some(id) => self.groups.get(id).is_some_and(|g| !g["wears"].is_null()),
                        None => !app.wears.is_null(),
                    },
                    at,
                }),
            }
        }
        let own = self.apps.get(program).and_then(|app| app.group.as_ref());
        for place in &mut places {
            place.apps.sort_by_key(|name| name.to_lowercase());
            place.name = listed(&place.apps);
            if let At::Group(id) = &place.at {
                place.joined = own == Some(id);
                let named = self.groups.get(id).and_then(|group| group["name"].as_str());
                if let Some(name) = named.filter(|name| !name.is_empty()) {
                    name.clone_into(&mut place.name);
                }
            }
        }
        places.sort_by_key(|place| (!place.joined, place.name.to_lowercase()));
        places
    }

    fn merge_themes(&mut self, seen: &mut Seen, settings: &mut Settings) -> Vec<Clash> {
        let mut clashes = Vec::new();
        let own = settings.added.iter().map(|a| &a.theme.id);
        let ids: BTreeSet<String> = own
            .chain(self.themes.keys())
            .chain(seen.themes.keys())
            .cloned()
            .collect();
        for id in ids {
            let mine = settings.added.iter().find(|a| a.theme.id == id).cloned();
            let theirs = match self.themes.get(&id) {
                None => None,
                Some(value) => match read::<Added>(value).filter(|a| a.theme.id == id) {
                    Some(added) => Some(added),
                    // From a newer app. It's not this one's to change.
                    None => continue,
                },
            };
            let last = seen.themes.get(&id).cloned();
            let was = |added: &Added| last.as_ref() == Some(&mark(added));
            match (mine, theirs) {
                (None, None) => {}
                (Some(mine), Some(theirs)) if mine == theirs => {}
                // Removed in another app. This one may still wear it.
                (Some(mine), None) if was(&mine) => {
                    settings.added.retain(|a| a.theme.id != id);
                }
                (Some(mine), None) => {
                    self.themes.insert(id.clone(), write(&mine));
                }
                // The app has its own theme by that name.
                (None, Some(_)) if Theme::by_id(&id).is_some() => {}
                (None, Some(theirs)) if was(&theirs) => {
                    self.themes.remove(&id);
                }
                (None, Some(theirs)) => settings.keep(theirs),
                // Two themes that only share an ID.
                (Some(mine), Some(theirs)) if last.is_none() => {
                    let new = self.free_id(settings, &id);
                    settings.rename(&id, &new);
                    let mut mine = mine;
                    mine.theme.id.clone_from(&new);
                    seen.themes.insert(new.clone(), mark(&mine));
                    self.themes.insert(new, write(&mine));
                    settings.keep(theirs);
                }
                (Some(mine), Some(theirs)) if was(&mine) => settings.keep(theirs),
                (Some(mine), Some(theirs)) if was(&theirs) => {
                    self.themes.insert(id.clone(), write(&mine));
                }
                // A code came with it when it was saved online, which is no edit.
                (Some(mine), Some(theirs)) if was(&uncoded(&mine)) => settings.keep(theirs),
                (Some(mine), Some(theirs)) if was(&uncoded(&theirs)) => {
                    self.themes.insert(id.clone(), write(&mine));
                }
                (Some(mine), Some(_)) => {
                    clashes.push(Clash {
                        id,
                        name: mine.theme.name,
                    });
                    continue;
                }
            }
            // Now the same on both sides, or on neither.
            match settings.added.iter().find(|a| a.theme.id == id) {
                Some(added) => seen.themes.insert(id, mark(added)),
                None => seen.themes.remove(&id),
            };
        }
        clashes
    }

    fn free_id(&self, settings: &Settings, id: &str) -> String {
        (2..)
            .map(|n| format!("{id}-{n}"))
            .find(|id| settings.find(id).is_none() && !self.themes.contains_key(id))
            .expect("there's always another number")
    }

    /// Puts on what another app gave this one, unless it changed theme itself.
    fn take_worn(&self, program: &str, seen: &Seen, settings: &mut Settings, wore: &str) {
        let given = self.apps.get(program).and_then(|app| read(&app.wears));
        let Some(given) = given.filter(|given: &Pair| mark(given) != seen.worn) else {
            return;
        };
        if wore == seen.worn {
            settings.light = given.light;
            settings.dark = given.dark;
        }
    }

    /// `wore` is the mark of what the app chose, before its themes were merged.
    /// Whether it had to take the app out of its group.
    fn merge_worn(&mut self, seen: &mut Seen, settings: &mut Settings, wore: &str) -> bool {
        let Some(id) = &seen.group else {
            return false;
        };
        // One this can't read is from a newer app.
        let Some(mut group) = self.groups.get(id).and_then(read::<Group>) else {
            return false;
        };
        let mine = worn(settings);
        if group.wears.as_ref() == Some(&mine) {
            return false;
        }
        let theirs = group.wears.take();
        let Some(theirs) = theirs.filter(|theirs| mark(theirs) != seen.worn) else {
            group.wears = Some(mine);
            self.groups.insert(id.clone(), write(&group));
            return false;
        };
        if wore != seen.worn {
            seen.group = None;
            return true;
        }
        settings.light = theirs.light;
        settings.dark = theirs.dark;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Color, Draft};

    /// Apps in one folder, each with settings of its own.
    struct Desk(PathBuf);

    impl Desk {
        fn new(name: &str) -> Self {
            let folder = format!("themespace-hub-{}-{name}", std::process::id());
            let folder = env::temp_dir().join(folder);
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(folder.join("programs")).unwrap();
            Self(folder)
        }

        fn app(&self, name: &str) -> App {
            let program = self.0.join("programs").join(name);
            fs::write(&program, "").unwrap();
            App {
                hub: Hub::of_program(&self.folder(), name, program.to_str().unwrap()),
                settings: Settings::default(),
            }
        }

        fn sharing(&self, name: &str) -> App {
            let mut app = self.app(name);
            app.hub.share(&mut app.settings).unwrap();
            app
        }

        fn folder(&self) -> PathBuf {
            self.0.join("shared")
        }

        fn json(&self) -> Value {
            let text = fs::read_to_string(self.folder().join("hub.json")).unwrap();
            serde_json::from_str(&text).unwrap()
        }
    }

    impl Drop for Desk {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct App {
        hub: Hub,
        settings: Settings,
    }

    impl App {
        fn sync(&mut self) -> Synced {
            // As when the app closes and opens again.
            let saved = serde_json::to_string(&self.settings).unwrap();
            self.settings = serde_json::from_str(&saved).unwrap();
            self.hub.sync(&mut self.settings).unwrap()
        }

        /// Joins the app or group with this name.
        fn join(&mut self, name: &str) {
            self.sync();
            let place = self.hub.places().iter().find(|place| place.name == name);
            let place = place.unwrap().clone();
            let done = self.hub.join(&mut self.settings, &place).unwrap();
            assert_eq!(done, Synced::default());
        }

        fn make(&mut self, name: &str) -> String {
            let mut draft: Draft = self.settings.create();
            draft.name = name.to_owned();
            self.settings.save(draft).unwrap()
        }

        fn edit(&mut self, id: &str, accent: u32) {
            let mut draft = self.settings.edit(id).unwrap();
            let role = &crate::ROLES.iter().find(|r| r.name() == "accent").unwrap();
            for appearance in [Appearance::Light, Appearance::Dark] {
                draft.set_color(role, appearance, Color::hex(accent));
            }
            self.settings.save(draft).unwrap();
        }

        fn names(&self) -> Vec<&str> {
            let mut names: Vec<_> = self.settings.added.iter().map(|a| &*a.theme.name).collect();
            names.sort_unstable();
            names
        }

        fn accent(&self, id: &str) -> Option<u32> {
            let theme = &self.settings.added.iter().find(|a| a.theme.id == id)?.theme;
            Some(theme.palette(Appearance::Dark)?.accent.to_u32())
        }

        fn wears(&self) -> [&str; 2] {
            [&self.settings.light.id, &self.settings.dark.id]
        }
    }

    /// As an app sees it that hasn't taken in anything else.
    fn a_place(desk: &Desk, name: &str) -> Place {
        let program = desk.0.join("programs").join(name);
        Place {
            name: name.to_owned(),
            apps: vec![name.to_owned()],
            joined: false,
            wears: true,
            at: At::App(program.to_str().unwrap().to_owned()),
        }
    }

    #[test]
    fn nothing_is_made_or_read_until_someone_shares() {
        let desk = Desk::new("off");
        let mut app = desk.app("notes");
        app.make("Rose");
        let before = app.settings.clone();
        assert_eq!(app.sync(), Synced::default());
        app.hub.stop(&mut app.settings).unwrap();
        assert_eq!(app.settings, before);
        assert!(!desk.folder().exists());
        assert!(!serde_json::to_string(&before).unwrap().contains("seen"));
    }

    #[test]
    fn themes_come_go_and_change_in_every_app() {
        let desk = Desk::new("themes");
        let (mut a, mut b) = (desk.app("a"), desk.app("b"));
        a.make("From a");
        b.make("From b");
        let wears = b.wears().map(str::to_owned);
        a.hub.share(&mut a.settings).unwrap();
        b.hub.share(&mut b.settings).unwrap();
        assert!(a.hub.has_news() && !b.hub.has_news());
        a.sync();
        assert!(!a.hub.has_news());
        assert_eq!(
            (a.names(), b.names()),
            (vec!["From a", "From b"], vec!["From a", "From b"])
        );
        assert_eq!(b.wears(), wears, "which is in use isn't shared");
        let place = &a.hub.places()[0];
        assert_eq!(
            (&*place.name, place.joined, place.is_group()),
            ("b", false, false)
        );

        a.edit("from-b", 0x112233);
        a.sync();
        b.sync();
        assert_eq!(b.accent("from-b"), Some(0x112233));
        assert_eq!(b.settings.dark.id, "from-b");
        assert_eq!(
            b.settings
                .dark
                .palette(Appearance::Dark)
                .unwrap()
                .accent
                .to_u32(),
            0x112233
        );

        a.settings.remove("from-b");
        a.sync();
        b.sync();
        assert_eq!(b.names(), ["From a"]);
        assert_eq!(b.settings.dark.id, "from-b", "still worn where it was");
        a.sync();
        assert_eq!(a.names(), ["From a"], "and it doesn't come back");
    }

    #[test]
    fn lost_settings_or_a_lost_folder_remove_nothing() {
        let desk = Desk::new("lost");
        let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
        a.make("Rose");
        a.make("Mint");
        a.sync();
        b.sync();
        // An app that forgot everything.
        a.settings = Settings::default();
        a.hub.share(&mut a.settings).unwrap();
        b.sync();
        assert_eq!(
            (a.names(), b.names()),
            (vec!["Mint", "Rose"], vec!["Mint", "Rose"])
        );
        // A folder that's gone.
        fs::remove_dir_all(desk.folder()).unwrap();
        assert!(a.hub.has_news());
        a.sync();
        assert_eq!(a.names(), ["Mint", "Rose"]);
        // One that another app made anew, without these.
        fs::remove_dir_all(desk.folder()).unwrap();
        desk.sharing("c");
        b.sync();
        a.sync();
        assert_eq!(
            (a.names(), b.names()),
            (vec!["Mint", "Rose"], vec!["Mint", "Rose"])
        );
    }

    #[test]
    fn a_theme_changed_in_two_places_waits_for_an_answer() {
        for keep in [Keep::Mine, Keep::Theirs] {
            let desk = Desk::new(&format!("clash-{keep:?}"));
            let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
            a.make("Rose");
            a.sync();
            b.sync();
            a.edit("rose", 0xaa0000);
            b.edit("rose", 0x0000bb);
            b.make("Mint");
            a.sync();
            b.sync();
            let clash = Clash {
                id: "rose".into(),
                name: "Rose".into(),
            };
            assert_eq!(b.hub.clashes(), [clash]);
            assert_eq!(b.accent("rose"), Some(0x0000bb), "until someone says");
            b.sync();
            assert_eq!(b.hub.clashes().len(), 1);
            a.sync();
            assert_eq!((a.accent("rose"), a.names().len()), (Some(0xaa0000), 2));

            b.hub.settle(&mut b.settings, "rose", keep).unwrap();
            a.sync();
            let chosen = if keep == Keep::Mine {
                0x0000bb
            } else {
                0xaa0000
            };
            assert_eq!(
                (a.accent("rose"), b.accent("rose")),
                (Some(chosen), Some(chosen))
            );
            assert!(a.hub.clashes().is_empty() && b.hub.clashes().is_empty());
        }
    }

    #[test]
    fn a_code_that_comes_with_saving_online_is_no_edit() {
        for code_first in [true, false] {
            let desk = Desk::new(&format!("code-{code_first}"));
            let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
            a.make("Rose");
            a.sync();
            b.sync();
            let saved = &mut a.settings.added[0];
            saved.code = Some("KQMXHTZR".to_owned());
            saved.private = true;
            b.edit("rose", 0x0000bb);
            let order = match code_first {
                true => [&mut a, &mut b],
                false => [&mut b, &mut a],
            };
            for app in order {
                app.sync();
            }
            a.sync();
            assert!(a.hub.clashes().is_empty() && b.hub.clashes().is_empty());
            assert_eq!(
                (a.accent("rose"), b.accent("rose")),
                (Some(0x0000bb), Some(0x0000bb))
            );
        }
    }

    #[test]
    fn a_change_wins_over_a_removal() {
        let desk = Desk::new("removal");
        let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
        for changed_first in [true, false] {
            a.make("Rose");
            a.sync();
            b.sync();
            a.edit("rose", 0x123456);
            b.settings.remove("rose");
            if changed_first {
                a.sync();
                b.sync();
            } else {
                b.sync();
                a.sync();
                b.sync();
            }
            assert_eq!(b.accent("rose"), Some(0x123456));
            a.settings.remove("rose");
            a.sync();
            b.sync();
            assert!(b.names().is_empty());
        }
    }

    #[test]
    fn two_themes_with_one_id_both_stay() {
        let desk = Desk::new("same-id");
        let (mut a, mut b) = (desk.app("a"), desk.app("b"));
        for (app, accent) in [(&mut a, 0xaa0000), (&mut b, 0x0000bb)] {
            app.make("My theme");
            app.edit("my-theme", accent);
            app.hub.share(&mut app.settings).unwrap();
        }
        a.sync();
        for app in [&a, &b] {
            assert_eq!(app.accent("my-theme"), Some(0xaa0000));
            assert_eq!(app.accent("my-theme-2"), Some(0x0000bb));
        }
        assert_eq!(b.wears(), ["my-theme-2"; 2], "each still wears its own");
        assert_eq!(a.wears(), ["my-theme"; 2]);
    }

    #[test]
    fn grouped_apps_change_theme_together() {
        let desk = Desk::new("grouped");
        let (mut a, mut b, mut c) = (desk.sharing("a"), desk.sharing("b"), desk.sharing("c"));
        a.make("Rose");
        a.sync();
        b.settings.choose("dracula");
        b.settings.mode = crate::Mode::Dark;
        c.sync();
        let c_wears = c.wears().map(str::to_owned);
        b.join("a");
        assert_eq!(b.wears(), ["rose"; 2], "the one that joins takes theirs");
        assert_eq!(b.settings.mode, crate::Mode::Dark, "but keeps its own mode");
        assert_eq!(a.sync(), Synced::default());
        assert!(a.settings.is_grouped(), "the other is put in the group too");
        assert_eq!(a.wears(), ["rose"; 2], "and keeps what it wears");

        b.settings.choose("dracula");
        b.sync();
        assert_eq!(a.sync(), Synced::default());
        c.sync();
        assert_eq!(a.settings.dark.id, "dracula");
        assert_eq!(c.wears(), c_wears, "it isn't in the group");
        assert_eq!(a.sync(), Synced::default(), "and it stays");
        assert!(a.settings.is_grouped() && b.settings.is_grouped());

        // One outside the group changes a theme they wear.
        a.settings.choose("rose");
        a.sync();
        b.sync();
        c.sync();
        c.edit("rose", 0x445566);
        c.sync();
        for app in [&mut a, &mut b] {
            assert_eq!(app.sync(), Synced::default());
            let accent = app.settings.dark.palette(Appearance::Dark).unwrap().accent;
            assert_eq!(accent.to_u32(), 0x445566);
            assert!(app.settings.is_grouped());
        }
    }

    #[test]
    fn there_can_be_many_groups() {
        let desk = Desk::new("many");
        let [mut a, mut b, mut c, mut d, mut e] =
            ["a", "b", "c", "d", "e"].map(|name| desk.sharing(name));
        for (app, theme) in [(&mut a, "nord"), (&mut c, "dracula")] {
            app.settings.choose(theme);
            app.sync();
        }
        b.join("a");
        d.join("c");
        e.join("a and b");
        for app in [&mut a, &mut b, &mut c, &mut d, &mut e] {
            app.sync();
        }
        let dark = |app: &App| app.settings.dark.id.clone();
        assert_eq!([&a, &b, &e].map(dark), ["nord"; 3]);
        assert_eq!([&c, &d].map(dark), ["dracula"; 2]);
        let seen: Vec<_> = e
            .hub
            .places()
            .iter()
            .map(|p| (&*p.name, p.joined))
            .collect();
        assert_eq!(seen, [("a and b", true), ("c and d", false)]);

        // From one group to the other. The one it left still has two.
        e.join("c and d");
        a.sync();
        assert_eq!(dark(&e), "dracula");
        assert!(a.settings.is_grouped());
        e.settings.choose("nord");
        e.sync();
        c.sync();
        a.settings.choose("dracula");
        a.sync();
        c.sync();
        assert_eq!((dark(&c), dark(&a)), ("nord".into(), "dracula".into()));
    }

    #[test]
    fn a_group_of_one_is_no_group() {
        let desk = Desk::new("one");
        let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
        a.settings.choose("nord");
        a.sync();
        b.join("a");
        a.sync();
        b.hub.leave(&mut b.settings).unwrap();
        assert!(!b.settings.is_grouped());
        assert_eq!(b.settings.dark.id, "nord", "it keeps what it wears");
        a.sync();
        assert!(!a.settings.is_grouped());
        assert_eq!(a.settings.dark.id, "nord");
        assert_eq!(desk.json()["groups"], serde_json::json!({}));

        // The same when one stops sharing, or its program is gone.
        b.join("a");
        a.sync();
        b.hub.stop(&mut b.settings).unwrap();
        a.sync();
        assert!(!a.settings.is_grouped());
        b.hub.share(&mut b.settings).unwrap();
        b.join("a");
        fs::remove_file(&b.hub.program).unwrap();
        a.sync();
        assert!(!a.settings.is_grouped() && a.hub.places().is_empty());
        assert_eq!(desk.json()["groups"], serde_json::json!({}));
    }

    #[test]
    fn an_app_that_changed_while_apart_leaves_its_group() {
        let desk = Desk::new("apart");
        let (mut a, mut b, mut c) = (desk.sharing("a"), desk.sharing("b"), desk.sharing("c"));
        b.join("a");
        c.join("a and b");
        a.sync();
        a.settings.choose("nord");
        b.settings.choose("dracula");
        a.sync();
        assert_eq!(b.sync(), Synced { left_group: true });
        assert_eq!(b.settings.dark.id, "dracula");
        assert!(!b.settings.is_grouped() && b.settings.is_shared());
        assert_eq!(b.sync(), Synced::default());
        a.sync();
        c.sync();
        assert_eq!((a.wears(), c.wears()), (["nord"; 2], ["nord"; 2]));
        b.join("a and c");
        assert_eq!(b.settings.dark.id, "nord");
    }

    #[test]
    fn a_change_the_others_have_not_heard_survives_being_grouped() {
        let desk = Desk::new("unheard");
        let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
        a.settings.choose("nord");
        b.join("a");
        assert_eq!(a.sync(), Synced::default());
        b.sync();
        assert_eq!((a.wears(), b.wears()), (["nord"; 2], ["nord"; 2]));
    }

    #[test]
    fn grouping_with_news_waiting_still_groups() {
        let desk = Desk::new("news");
        let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
        let id = b.make("Rose");
        b.sync();
        a.sync();
        a.settings.choose(&id);
        a.edit(&id, 0x010203);
        a.sync();
        // Its own theme changed under it, and it hasn't looked yet.
        let place = a_place(&desk, "a");
        assert_eq!(
            b.hub.join(&mut b.settings, &place).unwrap(),
            Synced::default()
        );
        assert!(b.settings.is_grouped());
        assert_eq!(b.wears(), a.wears());
    }

    #[test]
    fn a_place_that_is_gone_changes_nothing() {
        let desk = Desk::new("no-place");
        let (mut a, mut b, mut c) = (desk.sharing("a"), desk.sharing("b"), desk.sharing("c"));
        b.join("a");
        c.sync();
        let group = c.hub.places()[0].clone();
        assert!(group.is_group());
        a.hub.stop(&mut a.settings).unwrap();
        let wears = c.wears().map(str::to_owned);
        c.hub.join(&mut c.settings, &group).unwrap();
        assert!(!c.settings.is_grouped());
        assert_eq!(c.wears(), wears);
    }

    #[test]
    fn an_app_that_lost_its_settings_is_still_in_its_group() {
        let desk = Desk::new("lost-group");
        let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
        a.settings.choose("nord");
        a.sync();
        b.join("a");
        b.settings = Settings::default();
        let done = b.hub.share(&mut b.settings).unwrap();
        assert_eq!(done, Synced::default());
        assert!(b.settings.is_grouped());
        assert_eq!(b.settings.dark.id, "nord");
    }

    /// The hub's window: an app that also moves the others.
    fn change(hub: &mut App, change: impl FnOnce(&Board) -> Change) {
        let change = change(&hub.hub.board().unwrap());
        hub.hub.change(&mut hub.settings, &change).unwrap();
    }

    fn group(board: &Board, app: &str, with: &str) -> Change {
        Change::Group {
            app: board.named(app).program.clone(),
            with: board.named(with).program.clone(),
        }
    }

    #[test]
    fn the_hub_groups_apps_and_gives_back_what_they_wore() {
        let desk = Desk::new("board");
        let [mut hub, mut a, mut b] = ["hub", "a", "b"].map(|name| desk.sharing(name));
        a.settings.choose("dracula");
        a.sync();
        b.settings.choose("nord");
        b.sync();
        let before = hub.hub.board().unwrap();
        assert_eq!(before.named("a").dark(), "dracula");

        change(&mut hub, |board| group(board, "a", "b"));
        let grouped = hub.hub.board().unwrap();
        assert_eq!(grouped.groups.len(), 1);
        assert_eq!(grouped.named("a").dark(), "nord");
        // Neither was open. Both follow when they are.
        a.sync();
        b.sync();
        assert_eq!((a.wears(), b.wears()), (["nord"; 2], ["nord"; 2]));
        assert!(a.settings.is_grouped() && b.settings.is_grouped());
        assert_eq!(hub.hub.board().unwrap(), grouped);

        change(&mut hub, |_| Change::Back(before.clone()));
        assert_eq!(hub.hub.board().unwrap(), before);
        a.sync();
        b.sync();
        assert_eq!((a.wears(), b.wears()), (["dracula"; 2], ["nord"; 2]));
        assert!(!a.settings.is_grouped() && !b.settings.is_grouped());
        assert_eq!(hub.hub.board().unwrap(), before);
    }

    #[test]
    fn the_hub_takes_apps_out_wearing_what_the_board_showed() {
        let desk = Desk::new("out");
        let mut hub = desk.sharing("hub");
        let [mut a, mut b, mut c] = ["a", "b", "c"].map(|name| desk.sharing(name));
        change(&mut hub, |board| group(board, "a", "b"));
        change(&mut hub, |board| group(board, "c", "b"));
        a.sync();
        a.settings.choose("nord");
        a.sync();
        // B and C haven't heard of Nord yet.
        change(&mut hub, |board| {
            Change::Out(board.named("c").program.clone())
        });
        let board = hub.hub.board().unwrap();
        assert_eq!(board.named("c").group, None);
        assert_eq!(board.named("c").dark(), "nord");
        c.sync();
        assert_eq!(c.wears(), ["nord"; 2]);

        let whole = hub.hub.board().unwrap();
        change(&mut hub, |board| Change::Split(board.groups[0].id.clone()));
        let board = hub.hub.board().unwrap();
        assert!(board.groups.is_empty());
        b.sync();
        assert_eq!(b.wears(), ["nord"; 2]);
        change(&mut hub, |_| Change::Back(whole.clone()));
        assert_eq!(hub.hub.board().unwrap(), whole);
    }

    #[test]
    fn an_app_the_hub_themes_starts_with_its_own() {
        let desk = Desk::new("by-hub");
        let [mut hub, mut a] = ["hub", "a"].map(|name| desk.sharing(name));
        a.settings.choose("nord");
        a.sync();
        let add = |id: &str| Change::Add {
            app: id.to_owned(),
            name: id.to_uppercase(),
        };
        change(&mut hub, |_| add("term"));
        change(&mut hub, |_| add("edit"));
        let board = hub.hub.board().unwrap();
        assert!(board.named("TERM").by_hub && board.named("TERM").wears.is_none());

        // Two without a theme make a group without one.
        change(&mut hub, |board| group(board, "TERM", "EDIT"));
        let bare = hub.hub.board().unwrap();
        assert_eq!(bare.groups[0].wears, None);
        // The first one with a theme gives it to them, though it was dropped on them.
        change(&mut hub, |board| group(board, "a", "TERM"));
        let board = hub.hub.board().unwrap();
        assert_eq!(board.named("TERM").dark(), "nord");
        a.sync();
        assert_eq!(a.wears(), ["nord"; 2]);
        a.settings.choose("dracula");
        a.sync();
        assert_eq!(hub.hub.board().unwrap().named("EDIT").dark(), "dracula");

        // Its own theme again, on its own.
        change(&mut hub, |_| Change::Own("term".to_owned()));
        let board = hub.hub.board().unwrap();
        assert_eq!(board.named("TERM").group, None);
        assert_eq!(board.named("TERM").wears, None);
        change(&mut hub, |_| Change::Remove("term".to_owned()));
        assert_eq!(hub.hub.board().unwrap().apps.len(), 3);
        // Only the hub's can be taken off, or be given no theme.
        let program = |board: &Board| board.named("a").program.clone();
        let before = hub.hub.board().unwrap();
        change(&mut hub, |board| Change::Remove(program(board)));
        change(&mut hub, |board| Change::Own(program(board)));
        assert_eq!(hub.hub.board().unwrap(), before);

        change(&mut hub, |_| Change::Back(bare.clone()));
        assert_eq!(hub.hub.board().unwrap(), bare);
        a.sync();
        assert_eq!(a.wears(), ["nord"; 2]);
        change(&mut hub, |_| Change::Back(before.clone()));
        assert_eq!(hub.hub.board().unwrap(), before);
    }

    #[test]
    fn two_themes_as_one_keep_every_color() {
        let find = |id: &str| Theme::by_id(id).unwrap().clone();
        let mut light = find("gruvbox");
        light.style.contrast = 130.0;
        let pair = Pair {
            light,
            dark: find("argonaut"),
        };
        let one = pair.as_one("My hub");
        assert_eq!((&*one.id, &*one.name), ("my-hub", "My hub"));
        let of = |theme: &Theme, appearance| theme.colors(appearance).unwrap();
        assert_eq!(
            of(&one, Appearance::Light),
            of(&pair.light, Appearance::Light)
        );
        assert_eq!(of(&one, Appearance::Dark), of(&pair.dark, Appearance::Dark));
        // One without a light side wears its dark one there too.
        let dark = Pair {
            light: pair.dark.clone(),
            ..pair
        };
        let one = dark.as_one("My hub");
        assert_eq!(
            of(&one, Appearance::Light),
            of(&dark.dark, Appearance::Dark)
        );
    }

    #[test]
    fn an_app_can_join_one_that_has_no_theme_yet() {
        let desk = Desk::new("join-by-hub");
        let [mut hub, mut a] = ["hub", "a"].map(|name| desk.sharing(name));
        a.settings.choose("nord");
        a.sync();
        change(&mut hub, |_| Change::Add {
            app: "term".to_owned(),
            name: "Term".to_owned(),
        });
        a.sync();
        let places = a.hub.places().to_vec();
        let term = places.iter().find(|place| place.name == "Term").unwrap();
        let about = term.about(false);
        assert!(about.contains("this app's theme"), "{about}");
        a.hub.join(&mut a.settings, term).unwrap();
        assert_eq!(a.wears(), ["nord"; 2]);
        assert_eq!(hub.hub.board().unwrap().named("Term").dark(), "nord");
    }

    /// The pair an app or group would get, both halves the same.
    fn pairs<const N: usize>(all: [(&str, &str); N]) -> BTreeMap<String, Pair> {
        let pairs = all.map(|(id, theme)| {
            let theme = Theme::by_id(theme).unwrap().clone();
            let pair = Pair {
                light: theme.clone(),
                dark: theme,
            };
            (id.to_owned(), pair)
        });
        pairs.into()
    }

    #[test]
    fn a_change_that_waits_is_worn_and_never_saved() {
        let desk = Desk::new("waiting");
        let (mut hub, mut a, mut b) = (desk.sharing("hub"), desk.sharing("a"), desk.sharing("b"));
        let mut c = desk.sharing("c");
        change(&mut hub, |board| group(board, "a", "b"));
        a.sync();
        b.sync();
        let board = hub.hub.board().unwrap();
        let id = board.named("a").group.clone().unwrap();
        let (before, json) = (a.settings.clone(), desk.json());
        let wears = |app: &mut App| app.hub.waiting(&app.settings).map(|pair| pair.dark.id);

        assert_eq!(wears(&mut a), None);
        a.hub.glance();
        let waiting = hub.hub.wait().unwrap();
        waiting.show(&pairs([(&id, "nord")])).unwrap();
        assert!(a.hub.glance() && !a.hub.glance(), "it wakes the app once");
        assert_eq!(wears(&mut a).as_deref(), Some("nord"));
        assert_eq!(wears(&mut b).as_deref(), Some("nord"));
        assert_eq!(wears(&mut c), None);
        a.sync();
        assert_eq!((&a.settings, desk.json()), (&before, json));
        assert!(b.hub.wait().is_err(), "one at a time");

        waiting.show(&pairs([(c.hub.program(), "nord")])).unwrap();
        assert_eq!(wears(&mut a), None);
        assert_eq!(wears(&mut c).as_deref(), Some("nord"));
        c.hub.glance();
        drop(waiting);
        assert!(c.hub.glance());
        assert_eq!(wears(&mut c), None);
    }

    #[test]
    fn what_a_crashed_hub_left_is_not_worn() {
        let desk = Desk::new("crashed");
        let (hub, mut a) = (desk.sharing("hub"), desk.sharing("a"));
        let waiting = hub.hub.wait().unwrap();
        waiting.show(&pairs([(a.hub.program(), "nord")])).unwrap();
        assert!(a.hub.waiting(&a.settings).is_some());
        a.hub.glance();
        let left = fs::read(desk.folder().join("waiting.json")).unwrap();
        drop(waiting);
        fs::write(desk.folder().join("waiting.json"), left).unwrap();
        assert!(a.hub.glance());
        assert!(a.hub.waiting(&a.settings).is_none());
        // And a new hub doesn't bring it back.
        let _waiting = hub.hub.wait().unwrap();
        assert!(a.hub.waiting(&a.settings).is_none());
    }

    #[test]
    fn the_hub_gives_groups_and_apps_a_theme_and_takes_it_back() {
        let desk = Desk::new("give");
        let (mut hub, mut a, mut b) = (desk.sharing("hub"), desk.sharing("a"), desk.sharing("b"));
        let mut c = desk.sharing("c");
        change(&mut hub, |board| group(board, "a", "b"));
        a.sync();
        let before = hub.hub.board().unwrap();
        let wore = c.wears().map(str::to_owned);
        let id = before.named("a").group.clone().unwrap();
        let program = c.hub.program().to_owned();
        change(&mut hub, |_| {
            Change::Wear(pairs([
                (&id, "nord"),
                (&program, "dracula"),
                ("gone", "nord"),
            ]))
        });
        for app in [&mut a, &mut b, &mut c] {
            app.sync();
        }
        assert_eq!((a.wears(), b.wears()), (["nord"; 2], ["nord"; 2]));
        assert_eq!(c.wears(), ["dracula"; 2]);
        change(&mut hub, |_| Change::Back(before.clone()));
        for app in [&mut a, &mut b, &mut c] {
            app.sync();
        }
        assert_eq!(c.wears(), wore);
        assert_eq!(a.wears(), wore);
        assert_eq!(hub.hub.board().unwrap(), before);
    }

    /// Everything on the board, to put back later.
    fn pieces(board: &Board) -> Vec<Piece> {
        let alone = board.apps.iter().filter(|app| app.group.is_none());
        let groups = board.groups.iter().map(|group| &group.id);
        groups
            .chain(alone.map(|app| &app.program))
            .map(|id| board.piece(id).unwrap())
            .collect()
    }

    #[test]
    fn a_whole_board_is_put_back_on_the_apps_that_are_here() {
        let desk = Desk::new("arrange");
        let mut hub = desk.sharing("hub");
        let [mut a, mut b, mut c, mut d] = ["a", "b", "c", "d"].map(|name| desk.sharing(name));
        for (app, theme) in [(&mut b, "nord"), (&mut d, "dracula")] {
            app.settings.choose(theme);
            app.sync();
        }
        let term = |name: &str| Change::Add {
            app: name.to_owned(),
            name: name.to_owned(),
        };
        change(&mut hub, |_| term("term"));
        change(&mut hub, |board| group(board, "a", "b"));
        change(&mut hub, |board| Change::Name {
            group: board.groups[0].id.clone(),
            name: "Writing".to_owned(),
        });
        change(&mut hub, |board| group(board, "c", "d"));
        let look = hub.hub.board().unwrap();
        let pieces = pieces(&look);
        change(&mut hub, |_| Change::Arrange(pieces.clone()));
        assert_eq!(hub.hub.board().unwrap(), look, "it's like that already");

        // Another arrangement, with an app the look never saw in one of its groups.
        let mut new = desk.sharing("new");
        change(&mut hub, |board| group(board, "new", "a"));
        change(&mut hub, |board| group(board, "c", "a"));
        change(&mut hub, |_| Change::Remove("term".to_owned()));
        change(&mut hub, |_| term("other"));
        change(&mut hub, |board| Change::Name {
            group: board.groups[0].id.clone(),
            name: "Now".to_owned(),
        });
        for app in [&mut a, &mut b, &mut c, &mut d, &mut new] {
            app.sync();
        }
        let before = hub.hub.board().unwrap();
        change(&mut hub, |_| Change::Arrange(pieces.clone()));
        for app in [&mut a, &mut b, &mut c, &mut d, &mut new] {
            assert_eq!(app.sync(), Synced::default());
        }
        let board = hub.hub.board().unwrap();
        let dark = |app: &App| app.settings.dark.id.clone();
        assert_eq!(
            [&a, &b, &c, &d].map(dark),
            ["nord", "nord", "dracula", "dracula"]
        );
        assert_eq!(dark(&new), "nord", "it keeps what it wears");
        assert_eq!(board.named("new").group, None);
        let writing = board.named("a").group.clone().unwrap();
        assert_eq!(board.title(&writing), "Writing");
        assert_eq!(board.named("b").group, Some(writing));
        assert_eq!(board.named("c").group, board.named("d").group);
        assert_eq!(board.groups.len(), 2);
        assert!(board.app("term").is_none() && board.app("other").is_some());

        change(&mut hub, |_| Change::Back(before.clone()));
        assert_eq!(hub.hub.board().unwrap(), before);

        // With only one of a group left, it's just that app.
        a.hub.stop(&mut a.settings).unwrap();
        change(&mut hub, |_| Change::Arrange(pieces));
        let board = hub.hub.board().unwrap();
        assert_eq!(board.named("b").group, None);
        assert_eq!(board.groups.len(), 1);
    }

    #[test]
    fn a_group_with_an_app_the_look_lacks_keeps_its_name_and_theme() {
        let desk = Desk::new("strangers");
        let mut hub = desk.sharing("hub");
        let [_a, mut b, _c, _d] = ["a", "b", "c", "d"].map(|name| desk.sharing(name));
        b.settings.choose("nord");
        b.sync();
        change(&mut hub, |board| group(board, "a", "b"));
        // Only the group, as if the others came later.
        let mut look = pieces(&hub.hub.board().unwrap());
        look.truncate(1);
        change(&mut hub, |board| group(board, "c", "b"));
        change(&mut hub, |board| group(board, "d", "b"));
        let id = hub.hub.board().unwrap().groups[0].id.clone();
        change(&mut hub, |_| Change::Name {
            group: id.clone(),
            name: "Ours".to_owned(),
        });
        change(&mut hub, |_| Change::Wear(pairs([(&id, "dracula")])));
        change(&mut hub, |_| Change::Arrange(look));
        let board = hub.hub.board().unwrap();
        assert_eq!(board.title(&id), "Ours");
        assert_eq!(board.members(&id).count(), 2);
        assert_eq!(board.named("c").dark(), "dracula");
        assert_eq!(board.named("a").dark(), "nord");
        assert_ne!(board.named("a").group, Some(id));
    }

    #[test]
    fn the_hub_can_be_grouped_itself() {
        let desk = Desk::new("itself");
        let [mut hub, mut a] = ["hub", "a"].map(|name| desk.sharing(name));
        a.settings.choose("nord");
        a.sync();
        let before = hub.hub.board().unwrap();
        change(&mut hub, |board| group(board, "hub", "a"));
        assert_eq!(hub.wears(), ["nord"; 2]);
        change(&mut hub, |_| Change::Back(before));
        assert_ne!(hub.wears(), ["nord"; 2]);
    }

    #[test]
    fn the_hub_names_a_group() {
        let desk = Desk::new("called");
        let [mut hub, mut a, _b] = ["hub", "a", "b"].map(|name| desk.sharing(name));
        change(&mut hub, |board| group(board, "a", "b"));
        let before = hub.hub.board().unwrap();
        change(&mut hub, |board| Change::Name {
            group: board.groups[0].id.clone(),
            name: " Writing ".to_owned(),
        });
        assert_eq!(hub.hub.board().unwrap().groups[0].name, "Writing");
        a.sync();
        assert_eq!(a.hub.places()[0].name, "Writing");
        change(&mut hub, |_| Change::Back(before));
        assert_eq!(hub.hub.board().unwrap().groups[0].name, "");
    }

    #[test]
    fn an_app_alone_keeps_its_own_when_both_changed() {
        let desk = Desk::new("both");
        let [mut hub, mut a, _b] = ["hub", "a", "b"].map(|name| desk.sharing(name));
        let before = hub.hub.board().unwrap();
        change(&mut hub, |board| group(board, "a", "b"));
        change(&mut hub, |_| Change::Back(before));
        let mut json = desk.json();
        let program = desk.0.join("programs/a");
        let nord = write(Theme::by_id("nord").unwrap());
        json["apps"][program.to_str().unwrap()]["wears"] =
            serde_json::json!({ "light": nord, "dark": nord });
        fs::write(desk.folder().join("hub.json"), json.to_string()).unwrap();
        a.settings.choose("dracula");
        a.sync();
        assert_eq!(a.wears(), ["dracula"; 2]);
        assert_eq!(hub.hub.board().unwrap().named("a").dark(), "dracula");
    }

    #[test]
    fn a_group_is_called_by_its_name_or_its_apps() {
        let desk = Desk::new("names");
        let (mut a, mut b, mut c) = (
            desk.sharing("Notes"),
            desk.sharing("Paint"),
            desk.sharing("c"),
        );
        c.sync();
        assert_eq!(
            summary(&c.settings, c.hub.places(), &[]),
            "Sharing themes with Notes and Paint"
        );
        b.join("Notes");
        c.sync();
        assert_eq!(c.hub.places()[0].about(true), "Change theme together");
        let mut json = desk.json();
        let id = json["groups"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap()
            .clone();
        json["groups"][&id]["name"] = "Writing".into();
        json["groups"][&id]["later"] = true.into();
        fs::write(desk.folder().join("hub.json"), json.to_string()).unwrap();
        c.sync();
        let place = &c.hub.places()[0];
        assert_eq!(place.name, "Writing");
        assert_eq!(place.about(true), "Notes and Paint change theme together");
        // Both stay when an app changes what the group wears.
        a.sync();
        a.settings.choose("nord");
        a.sync();
        assert_eq!(desk.json()["groups"][&id]["name"], "Writing");
        assert_eq!(desk.json()["groups"][&id]["later"], true);
        assert_eq!(
            summary(&a.settings, a.hub.places(), &[]),
            "Grouped with Paint"
        );
    }

    #[test]
    fn what_a_newer_version_wrote_is_left_as_it_was() {
        let desk = Desk::new("newer");
        let mut a = desk.sharing("a");
        a.make("Rose");
        a.sync();
        let file = desk.folder().join("hub.json");
        let mut json = desk.json();
        json["themes"]["later"] = serde_json::json!({ "theme": { "schemaVersion": 2 } });
        json["themes"]["rose"]["note"] = "hello".into();
        json["later"] = true.into();
        fs::write(&file, json.to_string()).unwrap();
        a.make("Mint");
        a.sync();
        let now = desk.json();
        assert_eq!(a.names(), ["Mint", "Rose"]);
        assert_eq!(now["themes"]["later"], json["themes"]["later"]);
        assert_eq!(now["themes"]["rose"], json["themes"]["rose"]);
        assert_eq!(now["later"], true);

        json["version"] = 2.into();
        for text in [json.to_string(), "{ broken".to_owned(), String::new()] {
            fs::write(&file, &text).unwrap();
            let before = a.settings.clone();
            assert!(a.hub.sync(&mut a.settings).is_err());
            assert_eq!(a.settings, before);
            assert_eq!(fs::read_to_string(&file).unwrap(), text);
        }
    }

    #[test]
    fn apps_that_save_at_once_lose_nothing() {
        let desk = Desk::new("busy");
        let apps: Vec<_> = (0..6).map(|i| desk.sharing(&format!("app-{i}"))).collect();
        let apps: Vec<_> = apps
            .into_iter()
            .enumerate()
            .map(|(i, mut app)| {
                std::thread::spawn(move || {
                    for n in 0..8 {
                        app.make(&format!("Theme {i} {n}"));
                        while app.hub.sync(&mut app.settings).is_err() {
                            std::thread::yield_now();
                        }
                    }
                    app
                })
            })
            .collect();
        let apps: Vec<App> = apps.into_iter().map(|app| app.join().unwrap()).collect();
        for mut app in apps {
            app.sync();
            assert_eq!(app.names().len(), 48);
            assert!(!app.hub.has_news());
        }
    }

    #[cfg(unix)]
    #[test]
    fn only_this_person_can_read_it() {
        use std::os::unix::fs::PermissionsExt as _;
        let desk = Desk::new("private");
        desk.sharing("a");
        let mode = |path: PathBuf| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(desk.folder()), 0o700);
        assert_eq!(mode(desk.folder().join("hub.json")), 0o600);
    }
}
