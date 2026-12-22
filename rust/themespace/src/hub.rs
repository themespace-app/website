//! The folder that apps on one computer share themes through. The rules are in
//! `specs/themespace-everywhere/slices/14-hub.md`.
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    hash::{BuildHasher as _, Hasher as _, RandomState},
    io::ErrorKind,
    path::{Path, PathBuf},
    thread,
    time::{Duration, SystemTime},
};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Added, Error, Settings, Theme, app_name, private_file};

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
    /// While linked, the mark of what the linked apps wore.
    #[serde(skip_serializing_if = "Option::is_none")]
    linked: Option<String>,
}

impl Settings {
    /// Whether this app shares its themes with others on this computer.
    pub fn is_shared(&self) -> bool {
        self.seen.is_some()
    }

    /// Whether this app changes theme together with the other linked ones.
    pub fn is_linked(&self) -> bool {
        self.seen.as_ref().is_some_and(|s| s.linked.is_some())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Shared {
    version: u32,
    id: String,
    /// By the path of each one's program.
    #[serde(default)]
    apps: BTreeMap<String, SharingApp>,
    /// Kept as they came, so what a newer version adds to one isn't lost.
    #[serde(default)]
    themes: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    linked: Option<Value>,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// An app that shares its themes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharingApp {
    pub name: String,
    pub linked: bool,
}

impl SharingApp {
    /// What it does with the app that shows this, which is `linked` or not.
    pub fn about(&self, linked: bool) -> &'static str {
        match (self.linked, linked) {
            (false, _) => "Shares themes",
            (true, false) => "Shares themes, and can be linked with this app",
            (true, true) => "Changes theme together with this app",
        }
    }
}

/// What linked apps wear.
#[derive(PartialEq, Serialize, Deserialize)]
struct Worn {
    light: Theme,
    dark: Theme,
}

/// What someone should know after [`Hub::sync`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Synced {
    /// This app and the linked ones both changed theme while apart, so it kept its
    /// own and is no longer linked.
    pub unlinked: bool,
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
    others: Vec<SharingApp>,
    clashes: Vec<Clash>,
}

/// Which of two changed copies of a theme to keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    Mine,
    Theirs,
}

/// One line on how things stand, for the row that opens these settings.
pub fn summary(settings: &Settings, others: &[SharingApp], clashes: &[Clash]) -> String {
    if let [clash, ..] = clashes {
        return format!(
            "{} was changed in two apps. Choose which to keep.",
            clash.name
        );
    }
    if !settings.is_shared() {
        return "Share your themes, or change theme together".to_owned();
    }
    let linked: Vec<_> = others.iter().filter(|app| app.linked).collect();
    let (what, apps) = match settings.is_linked() && !linked.is_empty() {
        true => ("Linked with", linked),
        false => ("Sharing themes with", others.iter().collect()),
    };
    match apps[..] {
        [] => "On. Now turn it on in another app too.".to_owned(),
        [one] => format!("{what} {}", one.name),
        [one, two] => format!("{what} {} and {}", one.name, two.name),
        [one, two, ref more @ ..] => {
            format!("{what} {}, {} and {} more", one.name, two.name, more.len())
        }
    }
}

/// A short mark of something, the same for the same JSON.
fn mark(value: &impl Serialize) -> String {
    let text = serde_json::to_string(value).expect("a theme is plain JSON");
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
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
            others: Vec::new(),
            clashes: Vec::new(),
        }
    }

    /// The other apps that share, as of the last sync.
    pub fn others(&self) -> &[SharingApp] {
        &self.others
    }

    /// Themes to ask someone about.
    pub fn clashes(&self) -> &[Clash] {
        &self.clashes
    }

    fn file(&self) -> PathBuf {
        self.folder.join("hub.json")
    }

    fn look(&self) -> Option<Stamp> {
        let about = fs::metadata(self.file()).ok()?;
        Some(Stamp(about.modified().ok()?, about.len()))
    }

    /// Whether another app changed something since the last sync. It only looks at
    /// the file's date, so ask as often as you like.
    pub fn has_news(&self) -> bool {
        Some(self.look()) != self.stamp
    }

    /// The same since the last glance, for a thread that only wakes the app.
    pub fn glance(&mut self) -> bool {
        let news = self.has_news();
        self.stamp = Some(self.look());
        news
    }

    /// Starts sharing this app's themes.
    pub fn share(&mut self, settings: &mut Settings) -> Result<Synced, Error> {
        let mut next = settings.clone();
        next.seen.get_or_insert_default();
        self.commit(settings, next)
    }

    /// Stops sharing. Every theme stays where it is.
    pub fn stop(&mut self, settings: &mut Settings) -> Result<(), Error> {
        let mut next = settings.clone();
        next.seen = None;
        self.commit(settings, next).map(drop)
    }

    /// Changes theme together with the linked apps from now on, starting with
    /// theirs if there are any.
    pub fn link(&mut self, settings: &mut Settings) -> Result<Synced, Error> {
        let mut next = settings.clone();
        // As if this were the last thing they agreed on, so theirs is the news.
        let own = mark(&worn(&next));
        next.seen.get_or_insert_default().linked = Some(own);
        self.commit(settings, next)
    }

    pub fn unlink(&mut self, settings: &mut Settings) -> Result<Synced, Error> {
        let mut next = settings.clone();
        if let Some(seen) = &mut next.seen {
            seen.linked = None;
        }
        self.commit(settings, next)
    }

    /// Brings `settings` and the folder in step, if this app shares. Save the
    /// settings when they changed. When it fails, neither did.
    pub fn sync(&mut self, settings: &mut Settings) -> Result<Synced, Error> {
        if !settings.is_shared() {
            return Ok(Synced::default());
        }
        let next = settings.clone();
        self.commit(settings, next)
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
        self.commit(settings, next)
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

    /// Merges `next` with the folder and, if that worked, makes it `settings`.
    fn commit(&mut self, settings: &mut Settings, next: Settings) -> Result<Synced, Error> {
        // Before reading, so a change during it is news.
        self.stamp = Some(self.look());
        let before = self.open()?;
        let mut merged = next.clone();
        let mut done = self.merge(before.as_ref(), &mut merged);
        if done.shared != before {
            let failed = |_| Error("Couldn't save the shared themes.".to_owned());
            private_file::folder(&self.folder).map_err(failed)?;
            let lock = private_file::open(&self.folder.join("hub.lock")).map_err(failed)?;
            // It's held for a moment. An app that draws can't wait for one that's stuck.
            let taken = (0..20).any(|_| {
                let taken = lock.try_lock().is_ok();
                if !taken {
                    thread::sleep(Duration::from_millis(5));
                }
                taken
            });
            if !taken {
                self.stamp = None;
                return Err(Error(
                    "Another app is saving the shared themes. Try again.".to_owned(),
                ));
            }
            // Someone else may have been first.
            let before = self.open()?;
            merged = next;
            done = self.merge(before.as_ref(), &mut merged);
            if let Some(shared) = done.shared.as_ref().filter(|s| Some(*s) != before.as_ref()) {
                let text = serde_json::to_string(shared).expect("plain JSON");
                private_file::write(&self.file(), &text).map_err(failed)?;
            }
            self.stamp = Some(self.look());
        }
        self.others = done.others;
        self.clashes = done.clashes;
        *settings = merged;
        Ok(done.synced)
    }

    fn merge(&self, before: Option<&Shared>, settings: &mut Settings) -> Merged {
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
            id: format!("{:016x}", RandomState::new().build_hasher().finish()),
            apps: BTreeMap::new(),
            themes: BTreeMap::new(),
            linked: None,
            rest: Map::new(),
        });
        if seen.folder != file.id {
            // Nothing in it was removed: this app has never seen it.
            seen.themes.clear();
            seen.folder = file.id.clone();
        }
        let wore = mark(&worn(settings));
        let clashes = file.merge_themes(&mut seen, settings);
        let unlinked = file.merge_worn(&mut seen, settings, &wore);
        let this = SharingApp {
            name: self.name.clone(),
            linked: seen.linked.is_some(),
        };
        file.apps.insert(self.program.clone(), this);
        file.tidy();
        let mut others: Vec<_> = file
            .apps
            .iter()
            .filter(|(program, _)| **program != self.program)
            .map(|(_, app)| app.clone())
            .collect();
        others.sort_by_key(|app| app.name.to_lowercase());
        settings.seen = Some(seen);
        Merged {
            shared: Some(file),
            others,
            clashes,
            synced: Synced { unlinked },
        }
    }
}

#[derive(Default)]
struct Merged {
    shared: Option<Shared>,
    others: Vec<SharingApp>,
    clashes: Vec<Clash>,
    synced: Synced,
}

/// What an app's settings have chosen for light and dark.
fn worn(settings: &Settings) -> Worn {
    Worn {
        light: settings.light.clone(),
        dark: settings.dark.clone(),
    }
}

impl Shared {
    /// Forgets apps that are gone, and what linked apps wear once none are.
    fn tidy(&mut self) {
        self.apps.retain(|program, _| Path::new(program).exists());
        if !self.apps.values().any(|app| app.linked) {
            self.linked = None;
        }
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

    /// `wore` is the mark of what the app chose, before its themes were merged.
    /// Whether it had to unlink the app.
    fn merge_worn(&mut self, seen: &mut Seen, settings: &mut Settings, wore: &str) -> bool {
        let Some(last) = seen.linked.clone() else {
            return false;
        };
        let mine = worn(settings);
        let theirs = match &self.linked {
            None => None,
            Some(value) => match read::<Worn>(value) {
                Some(worn) => Some(worn),
                // From a newer app.
                None => return false,
            },
        };
        match theirs {
            Some(theirs) if theirs == mine => {}
            Some(theirs) if mark(&theirs) != last => {
                if wore != last {
                    seen.linked = None;
                    return true;
                }
                seen.linked = Some(mark(&theirs));
                settings.light = theirs.light;
                settings.dark = theirs.dark;
                return false;
            }
            _ => self.linked = Some(write(&mine)),
        }
        seen.linked = Some(mark(&mine));
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Appearance, Color, Draft};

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

    #[test]
    fn nothing_is_made_or_read_until_someone_shares() {
        let desk = Desk::new("off");
        let mut app = desk.app("notes");
        app.make("Rose");
        let before = app.settings.clone();
        assert_eq!(app.sync(), Synced::default());
        app.hub.stop(&mut app.settings).unwrap();
        app.hub.unlink(&mut app.settings).unwrap();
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
        assert_eq!(
            a.hub.others(),
            [SharingApp {
                name: "b".into(),
                linked: false
            }]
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
    fn linked_apps_change_theme_together() {
        let desk = Desk::new("linked");
        let (mut a, mut b, mut c) = (desk.sharing("a"), desk.sharing("b"), desk.sharing("c"));
        a.settings.choose("nord");
        b.settings.choose("dracula");
        b.settings.mode = crate::Mode::Dark;
        let c_wears = c.wears().map(str::to_owned);
        a.hub.link(&mut a.settings).unwrap();
        a.make("Rose");
        a.sync();
        b.hub.link(&mut b.settings).unwrap();
        assert_eq!(b.wears(), ["rose"; 2], "one that joins takes theirs");
        assert_eq!(b.settings.mode, crate::Mode::Dark, "but keeps its own mode");
        assert!(b.settings.is_linked());

        b.settings.choose("dracula");
        b.sync();
        assert_eq!(a.sync(), Synced::default());
        c.sync();
        assert_eq!(a.settings.dark.id, "dracula");
        assert_eq!(c.wears(), c_wears, "it isn't linked");
        assert_eq!(a.sync(), Synced::default(), "and it stays");
        assert!(a.settings.is_linked() && b.settings.is_linked());

        // One that isn't linked changes a theme they wear.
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
        }

        // Once none are linked, the next to link starts over with its own.
        a.hub.unlink(&mut a.settings).unwrap();
        b.hub.stop(&mut b.settings).unwrap();
        assert_eq!(b.names(), ["Rose"], "its themes stay");
        c.settings.choose("nord");
        c.hub.link(&mut c.settings).unwrap();
        assert_eq!(c.settings.dark.id, "nord");
    }

    #[test]
    fn an_app_that_changed_while_apart_is_unlinked() {
        let desk = Desk::new("apart");
        let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
        a.hub.link(&mut a.settings).unwrap();
        b.hub.link(&mut b.settings).unwrap();
        a.settings.choose("nord");
        b.settings.choose("dracula");
        a.sync();
        assert_eq!(b.sync(), Synced { unlinked: true });
        assert_eq!(b.settings.dark.id, "dracula");
        assert!(!b.settings.is_linked() && b.settings.is_shared());
        assert_eq!(b.sync(), Synced::default());
        a.sync();
        assert_eq!(a.settings.dark.id, "nord");
        b.hub.link(&mut b.settings).unwrap();
        assert_eq!(b.settings.dark.id, "nord");
    }

    #[test]
    fn linking_with_news_waiting_still_links() {
        let desk = Desk::new("news");
        let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
        let id = b.make("Rose");
        b.sync();
        a.sync();
        a.hub.link(&mut a.settings).unwrap();
        a.edit(&id, 0x010203);
        a.sync();
        // Its own theme changed under it, and it hasn't looked yet.
        assert_eq!(b.hub.link(&mut b.settings).unwrap(), Synced::default());
        assert!(b.settings.is_linked());
        assert_eq!(b.wears(), a.wears());
    }

    #[test]
    fn apps_that_are_gone_are_forgotten() {
        let desk = Desk::new("gone");
        let (mut a, mut b) = (desk.sharing("a"), desk.sharing("b"));
        b.hub.link(&mut b.settings).unwrap();
        fs::remove_file(&b.hub.program).unwrap();
        a.sync();
        assert!(a.hub.others().is_empty());
        assert_eq!(desk.json()["linked"], Value::Null);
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
