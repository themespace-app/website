//! The theme someone means by a code, a name, a file or a link.
use std::{fs, path::Path};

use themespace::{
    Catalog, Error, Theme,
    online::{self, Login, Opened},
    read_code, slugify,
};

pub struct Found {
    pub theme: Theme,
    /// There when others can open it too.
    pub code: Option<String>,
}

pub fn is_file(name: &str) -> bool {
    name.to_lowercase().ends_with(".json")
}

/// A catalogue's themes with their codes.
pub fn all(catalog: &Catalog) -> Vec<Found> {
    let found = |theme: &Theme| Found {
        code: catalog.code(&theme.id).map(str::to_owned),
        theme: theme.clone(),
    };
    catalog.themes().iter().map(found).collect()
}

pub fn shipped(id: &str) -> Option<Found> {
    let named = |found: &Found| named(&found.theme, id);
    let code = read_code(id);
    let mut own = all(&Catalog::themespace());
    if let Some(at) = own.iter().position(named) {
        return Some(own.swap_remove(at));
    }
    own.extend(all(&Catalog::tinted()));
    let by_code = |found: &Found| code.is_some() && found.code == code;
    let at = own.iter().position(by_code);
    let at = at.or_else(|| own.iter().position(named))?;
    Some(own.swap_remove(at))
}

fn named(theme: &Theme, id: &str) -> bool {
    let id = slugify(id);
    theme.id == id || slugify(&theme.name) == id
}

pub fn find(name: &str, server: &str, login: &Path) -> Result<Found, Error> {
    if is_file(name) {
        let text = fs::read_to_string(name).map_err(|_| Error(format!("Couldn't read {name}.")))?;
        let theme = Theme::from_json(&text)
            .map_err(|error| Error(format!("{name} isn't a theme: {error}")))?;
        return Ok(Found { theme, code: None });
    }
    let id = match name.split_once("://") {
        Some((_, rest)) => {
            let path = rest.split(['?', '#']).next().unwrap_or_default();
            path.trim_end_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or_default()
        }
        None => name,
    };
    let id = id.strip_prefix("preset-").unwrap_or(id);
    if let Some(found) = shipped(id) {
        return Ok(found);
    }
    if id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        let found = online::by_id(server, id)?
            .ok_or_else(|| Error("There's no published theme at that link.".to_owned()))?;
        return Ok(public(found));
    }
    let code = read_code(id);
    if let Some(code) = &code {
        // Your private themes open with your sign-in, sent only to its own server.
        match online::by_code(server, code, Login::open(login).as_ref())? {
            Opened::Theme(found) => return Ok(public(*found)),
            Opened::SignInEnded | Opened::Nothing => {}
        }
    }
    let published = online::explore(server, "")?;
    match published.into_iter().find(|found| named(&found.theme, id)) {
        Some(found) => Ok(public(found)),
        None if code.is_some() => Err(Error(format!(
            "There's no theme called \"{name}\", and no code you can open. If it's your private theme, sign in: themespace login"
        ))),
        None => Err(Error(format!(
            "There's no theme called \"{name}\". Try: themespace list"
        ))),
    }
}

fn public(found: online::Found) -> Found {
    Found {
        theme: found.theme,
        code: (!found.private).then_some(found.code),
    }
}
