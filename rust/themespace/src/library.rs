use crate::{Catalog, Settings, Theme};
use unicode_normalization::{UnicodeNormalization as _, char::is_combining_mark};

/// The letters of a theme code: no digits and no vowels, so nothing looks
/// alike and no words appear.
const LETTERS: &str = "BCDFGHJKLMNPQRSTVWXYZ";

/// A theme code as someone typed it, such as `shj-lk`, or `None` when it can't
/// be one. It also takes a link to a theme that ends in its code;
/// [`Pasted`](crate::Pasted) reads every kind of link.
pub fn read_code(text: &str) -> Option<String> {
    let text = text.trim();
    let last = match text.split_once("://") {
        Some((_, rest)) => {
            let path = rest.split(['?', '#']).next()?;
            path.trim_end_matches('/').rsplit('/').next()?
        }
        None => text,
    };
    let code: String = last
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    ((5..=8).contains(&code.len()) && code.chars().all(|c| LETTERS.contains(c))).then_some(code)
}

/// A code as people see and copy it: `KQMX-HTZR`. Shipped themes' shorter codes
/// have no dash.
pub fn show_code(code: &str) -> String {
    match code.split_at_checked(4) {
        Some((start, end)) if code.len() == 8 => format!("{start}-{end}"),
        _ => code.to_owned(),
    }
}

impl Theme {
    /// Whether its name or author holds every word of a search.
    pub fn matches(&self, query: &str) -> bool {
        let text = plain(&format!("{} {}", self.name, self.author));
        plain(query)
            .split_whitespace()
            .all(|word| text.contains(word))
    }
}

/// Without capitals or accents, so "rose" finds "Rosé".
fn plain(text: &str) -> String {
    let parts = text.nfkd().filter(|c| !is_combining_mark(*c));
    parts.collect::<String>().to_lowercase()
}

/// The lists of a theme browser.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tab {
    /// Every theme in the app.
    #[default]
    All,
    /// The ones this person made or added.
    Mine,
    /// Published on ThemeSpace.
    Explore,
}

impl Tab {
    pub const EVERY: [Tab; 3] = [Tab::All, Tab::Mine, Tab::Explore];

    pub fn label(self) -> &'static str {
        match self {
            Tab::All => "All",
            Tab::Mine => "Mine",
            Tab::Explore => "Explore",
        }
    }
}

impl Settings {
    /// The themes in this app that match a search: the first of its
    /// catalogue, the person's own, then the rest. `Explore` has none, because those are online.
    pub fn search(&self, tab: Tab, query: &str) -> Vec<&Theme> {
        let mine = self.added().iter().map(|a| &a.theme);
        let (first, rest) = Catalog::split();
        let list: Vec<&Theme> = match tab {
            Tab::All => first.iter().chain(mine).chain(rest).collect(),
            Tab::Mine => mine.collect(),
            Tab::Explore => Vec::new(),
        };
        list.into_iter().filter(|t| t.matches(query)).collect()
    }

    /// The code that stands for a theme, if it's known.
    pub fn code(&self, id: &str) -> Option<&str> {
        if let Some(added) = self.added().iter().find(|a| a.theme.id == id) {
            return added.code.as_deref();
        }
        Catalog::code_of(id)
    }
}
