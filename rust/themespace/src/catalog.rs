use std::{
    collections::{BTreeMap, HashMap},
    sync::{LazyLock, OnceLock},
};

use serde_json::Value;

use crate::{Added, Appearance, Error, Theme, read_code};

const OWN: &str = include_str!("../data/themes.json");
const TINTED: &str = include_str!("../data/catalog.json");

static CODES: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/codes.json")).expect("generated file")
});

static INSTALLED: OnceLock<Installed> = OnceLock::new();

struct Installed {
    catalog: Catalog,
    by_id: HashMap<String, usize>,
}

impl From<Catalog> for Installed {
    fn from(catalog: Catalog) -> Self {
        let ids = catalog.themes.iter().enumerate();
        let by_id = ids.map(|(i, t)| (t.id.clone(), i)).collect();
        Self { catalog, by_id }
    }
}

fn installed() -> &'static Installed {
    INSTALLED.get_or_init(|| Catalog::default().into())
}

/// The themes an app offers. Put one together from any of these, and install it
/// before anything reads a theme. An app that doesn't gets everything ThemeSpace
/// ships.
///
/// ```
/// use themespace::{Catalog, Settings};
///
/// Catalog::pick(&["nord", "RBQTT"])?
///     // .with(Catalog::from_json(include_str!("themes.json"))?)
///     .with(Catalog::themespace())
///     .main(3)
///     .install();
/// assert_eq!(Settings::default().theme(themespace::Appearance::Dark).name, "Nord");
/// # Ok::<(), themespace::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Catalog {
    themes: Vec<Theme>,
    /// The ID each code stands for.
    codes: BTreeMap<String, String>,
    /// How many of them came first. The person's own go after those.
    first: usize,
    main: usize,
}

impl Default for Catalog {
    /// Everything ThemeSpace ships, its own first.
    fn default() -> Self {
        Self::themespace().with(Self::tinted())
    }
}

impl From<Vec<Theme>> for Catalog {
    /// An app's own themes.
    fn from(themes: Vec<Theme>) -> Self {
        Self::new(themes.into_iter().map(|theme| (theme, Vec::new())))
    }
}

impl Catalog {
    /// Themes, each with the codes that stand for it.
    fn new(entries: impl Iterator<Item = (Theme, Vec<String>)>) -> Self {
        let mut catalog = Self {
            themes: Vec::new(),
            codes: BTreeMap::new(),
            first: 0,
            main: 6,
        };
        for (theme, codes) in entries {
            catalog.push(theme, codes);
        }
        catalog.first = catalog.themes.len();
        catalog
    }

    /// The same theme twice counts once. Another with its ID gets one of its own.
    fn push(&mut self, mut theme: Theme, codes: Vec<String>) {
        let wanted = theme.id.clone();
        for n in 2.. {
            match self.themes.iter().find(|t| t.id == theme.id) {
                Some(same) if *same == theme => break,
                Some(_) => theme.id = format!("{wanted}-{n}"),
                None => {
                    self.themes.push(theme.clone());
                    break;
                }
            }
        }
        for code in codes {
            self.codes.entry(code).or_insert_with(|| theme.id.clone());
        }
    }

    fn entries(self) -> impl Iterator<Item = (Theme, Vec<String>)> {
        let mut codes: HashMap<String, Vec<String>> = HashMap::new();
        for (code, id) in self.codes {
            codes.entry(id).or_default().push(code);
        }
        self.themes.into_iter().map(move |theme| {
            let own = codes.remove(&theme.id).unwrap_or_default();
            (theme, own)
        })
    }

    fn shipped(text: &str) -> Self {
        let themes: Vec<Theme> = serde_json::from_str(text).expect("generated file");
        let mut codes: HashMap<&str, Vec<String>> = HashMap::new();
        for (code, id) in CODES.iter() {
            codes.entry(id).or_default().push(code.clone());
        }
        Self::new(themes.into_iter().map(|theme| {
            let own = codes.remove(theme.id.as_str()).unwrap_or_default();
            (theme, own)
        }))
    }

    /// ThemeSpace's own themes and the well-known ones.
    pub fn themespace() -> Self {
        Self::shipped(OWN)
    }

    /// Hundreds of schemes from Tinted Theming.
    pub fn tinted() -> Self {
        Self::shipped(TINTED)
    }

    /// Themes ThemeSpace ships, by code or ID, in this order.
    pub fn pick(names: &[&str]) -> Result<Self, Error> {
        let all: Vec<_> = Self::default().entries().collect();
        let find = |name: &&str| {
            let code = read_code(name);
            let by_id = all.iter().find(|(theme, _)| theme.id == *name);
            let by_code = || {
                all.iter()
                    .find(|(_, codes)| codes.iter().any(|c| Some(c) == code.as_ref()))
            };
            by_id.or_else(by_code).cloned().ok_or_else(|| {
                Error(format!(
                    "ThemeSpace ships no theme with the code or ID {name}. Other themes go in a file: themespace catalog themes.json {name}"
                ))
            })
        };
        let found: Result<Vec<_>, _> = names.iter().map(find).collect();
        Ok(Self::new(found?.into_iter()))
    }

    /// A file made by `themespace catalog`, a list of themes, or one theme.
    pub fn from_json(json: &str) -> Result<Self, Error> {
        let file: Value =
            serde_json::from_str(json).map_err(|_| Error("This isn't valid JSON.".to_owned()))?;
        let entries = entries(file)?;
        Ok(Self::new(entries.into_iter().map(|added| {
            let Added { theme, code, .. } = added;
            (theme, code.into_iter().collect())
        })))
    }

    /// These themes, then another catalogue's.
    pub fn with(mut self, other: Self) -> Self {
        for (theme, codes) in other.entries() {
            self.push(theme, codes);
        }
        self
    }

    /// How many to show on the panel's first page, instead of six.
    pub fn main(mut self, count: usize) -> Self {
        self.main = count;
        self
    }

    pub fn themes(&self) -> &[Theme] {
        &self.themes
    }

    /// Makes this the app's catalogue. The first theme is what people start with.
    ///
    /// # Panics
    ///
    /// When it's empty, or a catalogue is already in use: install it once, before
    /// making `Settings` or a panel.
    pub fn install(self) {
        assert!(!self.themes.is_empty(), "a catalogue needs a theme");
        assert!(
            INSTALLED.set(self.into()).is_ok(),
            "install the catalogue once, before anything uses a theme"
        );
    }

    /// The first theme with this appearance, or the first of all.
    pub(crate) fn fallback(appearance: Appearance) -> &'static Theme {
        let themes = Theme::all();
        let has = |theme: &&Theme| theme.palette(appearance).is_some();
        themes.iter().find(has).unwrap_or(&themes[0])
    }

    /// Where the person's own themes go among these.
    pub(crate) fn split() -> (&'static [Theme], &'static [Theme]) {
        let catalog = &installed().catalog;
        catalog.themes.split_at(catalog.first)
    }

    /// The code that stands for one of these themes.
    pub fn code(&self, id: &str) -> Option<&str> {
        let (code, _) = self.codes.iter().find(|(_, theme)| *theme == id)?;
        Some(code)
    }

    pub(crate) fn code_of(id: &str) -> Option<&'static str> {
        installed().catalog.code(id)
    }
}

impl Theme {
    /// Every theme in the app's [`Catalog`].
    pub fn all() -> &'static [Theme] {
        &installed().catalog.themes
    }

    /// The few to show before someone asks for more.
    pub fn featured() -> &'static [Theme] {
        let catalog = &installed().catalog;
        &catalog.themes[..catalog.main.min(catalog.themes.len())]
    }

    pub(crate) fn by_id(id: &str) -> Option<&'static Theme> {
        let installed = installed();
        let at = *installed.by_id.get(id)?;
        Some(&installed.catalog.themes[at])
    }

    /// The theme in the catalogue with this code. Others need
    /// [`online`](crate::online).
    pub fn by_code(code: &str) -> Option<&'static Theme> {
        Self::by_id(installed().catalog.codes.get(&read_code(code)?)?)
    }
}

/// The themes in a catalogue file, a list of themes, or one theme.
pub(crate) fn entries(mut file: Value) -> Result<Vec<Added>, Error> {
    let list = match &mut file {
        Value::Array(list) => std::mem::take(list),
        _ => match file.get_mut("themes").and_then(Value::as_array_mut) {
            Some(list) => std::mem::take(list),
            None => vec![file],
        },
    };
    let read = |(i, mut entry): (usize, Value)| {
        let code = entry["code"].as_str().and_then(read_code);
        let private = entry["private"].as_bool().unwrap_or(false);
        let theme = match entry.get_mut("theme") {
            Some(theme) => theme.take(),
            None => entry,
        };
        let theme = serde_json::from_value(theme)
            .map_err(|error| Error(format!("Theme {}: {error}", i + 1)))?;
        Ok(Added {
            theme,
            code,
            private,
        })
    };
    list.into_iter().enumerate().map(read).collect()
}
