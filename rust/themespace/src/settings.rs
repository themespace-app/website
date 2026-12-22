use serde::{Deserialize, Serialize};

use crate::{Appearance, Catalog, Colors, Error, StyleChanges, Theme, hub::Seen};

/// Which appearance to use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Follow the computer.
    #[default]
    System,
    Light,
    Dark,
}

/// A theme someone made or added.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Added {
    pub theme: Theme,
    /// The code it came with. An edited theme has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// The code opens for nobody else, so there's no link to share.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
}

/// What a person chose in an app. Save it with serde, wherever the app keeps
/// its own settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub mode: Mode,
    /// What the sliders changed, over whichever theme is in use.
    #[serde(default)]
    pub changes: StyleChanges,
    // Read through `theme`, which makes sure each has its appearance.
    pub(crate) light: Theme,
    pub(crate) dark: Theme,
    #[serde(default)]
    pub(crate) added: Vec<Added>,
    /// There while this app shares its themes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) seen: Option<Seen>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::System,
            changes: StyleChanges::default(),
            light: Catalog::fallback(Appearance::Light).clone(),
            dark: Catalog::fallback(Appearance::Dark).clone(),
            added: Vec::new(),
            seen: None,
        }
    }
}

impl Settings {
    /// The appearance to show.
    pub fn appearance(&self, system_is_dark: bool) -> Appearance {
        match self.mode {
            Mode::Dark => Appearance::Dark,
            Mode::Light => Appearance::Light,
            Mode::System if system_is_dark => Appearance::Dark,
            Mode::System => Appearance::Light,
        }
    }

    /// The theme chosen for light or dark, as it was made. If every theme in the
    /// catalogue lacks this appearance, it's one without it.
    pub fn theme(&self, appearance: Appearance) -> &Theme {
        let theme = match appearance {
            Appearance::Light => &self.light,
            Appearance::Dark => &self.dark,
        };
        // Saved settings may have been edited by hand.
        match theme.palette(appearance) {
            Some(_) => theme,
            None => Catalog::fallback(appearance),
        }
    }

    /// The theme for light or dark with the sliders' changes: what to show.
    pub fn worn(&self, appearance: Appearance) -> Theme {
        let mut theme = self.theme(appearance).clone();
        self.changes.apply(&mut theme.style);
        theme
    }

    /// The colours to show.
    pub fn colors(&self, appearance: Appearance) -> Colors {
        let theme = self.worn(appearance);
        theme
            .colors(theme.nearest(appearance))
            .expect("a theme has the nearest")
    }

    /// The themes this person made or added.
    pub fn added(&self) -> &[Added] {
        &self.added
    }

    /// The themes to show before someone looks for more: the featured ones,
    /// the person's own, and whatever else is in use.
    pub fn main_list(&self) -> Vec<&Theme> {
        let mut list: Vec<&Theme> = Theme::featured()
            .iter()
            .chain(self.added.iter().map(|a| &a.theme))
            .collect();
        for appearance in [Appearance::Light, Appearance::Dark] {
            let theme = self.theme(appearance);
            if !list.iter().any(|t| t.id == theme.id) {
                list.push(theme);
            }
        }
        list
    }

    /// The theme with this ID, in the catalogue or added.
    pub fn find(&self, id: &str) -> Option<&Theme> {
        self.added
            .iter()
            .map(|a| &a.theme)
            .find(|t| t.id == id)
            .or_else(|| Theme::by_id(id))
    }

    /// Whether this theme is the one for light or dark.
    pub fn uses(&self, id: &str, appearance: Appearance) -> bool {
        self.theme(appearance).id == id
    }

    /// Uses a theme for every appearance it has.
    pub fn choose(&mut self, id: &str) {
        self.choose_for(id, Appearance::Light);
        self.choose_for(id, Appearance::Dark);
    }

    /// Uses these for light and dark, wherever they came from. They aren't added
    /// to the person's own.
    pub fn wear(&mut self, light: Theme, dark: Theme) {
        self.light = light;
        self.dark = dark;
    }

    /// Uses a theme for light or dark only. Does nothing if the theme doesn't
    /// have that appearance.
    pub fn choose_for(&mut self, id: &str, appearance: Appearance) {
        let found = self.find(id).filter(|t| t.palette(appearance).is_some());
        if let Some(theme) = found.cloned() {
            match appearance {
                Appearance::Light => self.light = theme,
                Appearance::Dark => self.dark = theme,
            }
        }
    }

    /// Keeps a theme and uses it. Returns the ID it has here.
    pub fn add(&mut self, theme: Theme, code: Option<String>) -> String {
        let id = self.insert(theme, code);
        self.choose(&id);
        id
    }

    /// Keeps a theme and uses it so that it shows: one without the half on screen
    /// brings its other half with it. To try a theme, do this to a copy of the
    /// settings. Returns the ID it has here.
    pub fn adopt(&mut self, added: Added, system_is_dark: bool) -> String {
        let shown = self.appearance(system_is_dark);
        let id = self.insert_all(vec![added]).remove(0);
        self.choose(&id);
        let has = |a| self.find(&id).is_some_and(|t| t.palette(a).is_some());
        if !has(shown) {
            self.mode = match shown {
                Appearance::Dark => Mode::Light,
                Appearance::Light => Mode::Dark,
            };
        }
        id
    }

    /// Keeps a theme without using it. A newer copy of one added before replaces
    /// it; any other with the same ID gets an ID of its own, so adding a theme
    /// never loses one. Returns the ID it has here.
    pub fn insert(&mut self, mut theme: Theme, code: Option<String>) -> String {
        let same = |a: &Theme, b: &Theme| a.name == b.name && a.author == b.author;
        let wanted = theme.id.clone();
        for n in 2.. {
            match self.find(&theme.id) {
                Some(old) if *old == theme => break,
                Some(old) if Theme::by_id(&theme.id).is_none() && same(old, &theme) => {
                    break;
                }
                Some(_) => theme.id = format!("{wanted}-{n}"),
                None => break,
            }
        }
        let id = theme.id.clone();
        if Theme::by_id(&id).is_none() {
            self.keep(Added {
                theme,
                code,
                private: false,
            });
        }
        id
    }

    /// Keeps a theme from ThemeSpace without using it. Returns the ID it has here.
    #[cfg(feature = "online")]
    pub fn insert_found(&mut self, found: crate::online::Found) -> String {
        let id = self.insert(found.theme, Some(found.code));
        if let Some(added) = self.added.iter_mut().find(|a| a.theme.id == id) {
            added.private = found.private;
        }
        id
    }

    /// Every theme made or added here, as one file in the catalogue format, so
    /// `Pasted::read` and `Catalog::from_json` both take it.
    pub fn export(&self) -> String {
        let lines: Vec<String> = self
            .added
            .iter()
            .map(|added| serde_json::to_string(added).expect("a theme is always valid JSON"))
            .collect();
        format!("{{\n\"themes\": [\n{}\n]\n}}\n", lines.join(",\n"))
    }

    /// Keeps themes without changing which are in use, as `insert` does each.
    /// Returns the IDs they have here.
    pub fn insert_all(&mut self, themes: Vec<Added>) -> Vec<String> {
        let mut ids = Vec::new();
        for added in themes {
            let id = self.insert(added.theme, added.code);
            if let Some(kept) = self.added.iter_mut().find(|a| a.theme.id == id) {
                kept.private = added.private;
            }
            ids.push(id);
        }
        ids
    }

    /// Reads a theme file, keeps the theme and uses it.
    pub fn import(&mut self, json: &str) -> Result<String, Error> {
        Ok(self.add(Theme::from_json(json)?, None))
    }

    /// Adds a theme or replaces the one with its ID, wherever it's in use.
    pub(crate) fn keep(&mut self, new: Added) {
        for slot in [&mut self.light, &mut self.dark] {
            if slot.id == new.theme.id {
                *slot = new.theme.clone();
            }
        }
        match self.added.iter_mut().find(|a| a.theme.id == new.theme.id) {
            Some(old) => *old = new,
            None => self.added.push(new),
        }
    }

    /// Gives an added theme another ID, wherever it's in use.
    pub(crate) fn rename(&mut self, id: &str, new: &str) {
        let own = self.added.iter_mut().map(|a| &mut a.theme);
        for theme in own.chain([&mut self.light, &mut self.dark]) {
            if theme.id == id {
                theme.id = new.to_owned();
            }
        }
    }

    /// Removes an added theme. Wherever it was in use, the catalogue's first
    /// takes its place.
    pub fn remove(&mut self, id: &str) {
        let before = self.added.len();
        self.added.retain(|a| a.theme.id != id);
        if self.added.len() == before {
            return;
        }
        for (slot, appearance) in [
            (&mut self.light, Appearance::Light),
            (&mut self.dark, Appearance::Dark),
        ] {
            if slot.id == id {
                *slot = Catalog::fallback(appearance).clone();
            }
        }
    }
}
