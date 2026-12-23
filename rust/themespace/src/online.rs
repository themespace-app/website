//! Themes from [ThemeSpace](https://themespace.app). These calls wait for an
//! answer, so make them away from the thread that draws. They send only what
//! was typed, a code or a search, and the person's sign-in if an app passes it.

use std::time::Duration;

use serde_json::Value;
use ureq::{Body, http::Response};

pub mod account;
mod sign_in;
pub use crate::app_name;
pub use sign_in::{Asked, Login, SignIn, Stopped};

use crate::{Error, Theme, read_code, show_code};

/// Where themes come from unless an app says otherwise.
pub const SERVER: &str = "https://themespace.app";

/// A theme and the code that stands for it.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub theme: Theme,
    pub code: String,
    /// Only its owner can open the code.
    pub private: bool,
}

/// What a code opened.
#[derive(Clone, Debug, PartialEq)]
pub enum Opened {
    Theme(Box<Found>),
    /// No theme has this code, or it's private and not this person's.
    Nothing,
    /// The same, but the sign-in sent with it has ended.
    SignInEnded,
}

impl Opened {
    /// What to tell someone whose code opened nothing.
    pub fn problem(&self, code: &str) -> Option<String> {
        match self {
            Self::Theme(_) => None,
            Self::Nothing => Some(format!("No shared theme has the code {}.", show_code(code))),
            Self::SignInEnded => Some("Your ThemeSpace sign-in ended.".to_owned()),
        }
    }
}

/// The theme a code stands for. A private one opens for its owner, so pass their
/// sign-in if there is one. It's sent only to the server it came from.
pub fn by_code(server: &str, code: &str, login: Option<&Login>) -> Result<Opened, Error> {
    let code = read_code(code).ok_or_else(|| Error("That isn't a theme code.".to_owned()))?;
    let login = login.filter(|login| login.is_for(server));
    let path = format!("/api/codes/{code}");
    if let Some(answer) = get(server, &path, &[], login)? {
        let found = found(&answer).ok_or_else(unreadable)?;
        return Ok(Opened::Theme(Box::new(found)));
    }
    // The answer is the same for an ended sign-in, so ask about that.
    Ok(match login {
        Some(login) if !login.works()? => Opened::SignInEnded,
        _ => Opened::Nothing,
    })
}

/// The published theme a link names by its ID, or nothing if it isn't public.
pub fn by_id(server: &str, id: &str) -> Result<Option<Found>, Error> {
    let answer = get(server, &format!("/api/themes/{id}"), &[], None)?;
    answer.map(|a| found(&a).ok_or_else(unreadable)).transpose()
}

/// The themes saved to someone's account, newest first, or nothing if their
/// sign-in has ended.
pub fn saved(login: &Login) -> Result<Option<Vec<Found>>, Error> {
    let Some(answer) = login.library()? else {
        return Ok(None);
    };
    let list = answer["items"].as_array().ok_or_else(unreadable)?;
    let themes = list.iter().filter(|item| item["kind"] == "theme");
    let found = themes.filter_map(|item| {
        Some(Found {
            theme: serde_json::from_value(item["item"].clone()).ok()?,
            code: read_code(item["sharing"]["code"].as_str()?)?,
            private: item["sharing"]["access"] == "private",
        })
    });
    Ok(Some(found.collect()))
}

/// The newest published themes that match a search, or the newest of all.
pub fn explore(server: &str, query: &str) -> Result<Vec<Found>, Error> {
    let query = query.trim();
    let wanted = [("q", query)];
    let wanted = if query.is_empty() { &[][..] } else { &wanted };
    let answer = get(server, "/api/themes", wanted, None)?.ok_or_else(unreadable)?;
    let list = answer["themes"].as_array().ok_or_else(unreadable)?;
    // One this version can't read doesn't hide the rest.
    Ok(list.iter().filter_map(found).collect())
}

fn found(entry: &Value) -> Option<Found> {
    Some(Found {
        theme: serde_json::from_value(entry["theme"].clone()).ok()?,
        code: read_code(entry["code"].as_str()?)?,
        private: entry["access"] == "private",
    })
}

fn unreadable() -> Error {
    Error("ThemeSpace sent something this app can't read. Try updating it.".to_owned())
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .max_redirects(0)
        .user_agent(concat!("themespace-rust/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn address(server: &str, path: &str) -> String {
    format!("{}{path}", server.trim_end_matches('/'))
}

/// What the server sent, or nothing for "not found".
fn get(
    server: &str,
    path: &str,
    query: &[(&str, &str)],
    login: Option<&Login>,
) -> Result<Option<Value>, Error> {
    let mut request = agent()
        .get(address(server, path))
        .query_pairs(query.iter().copied());
    if let Some(login) = login {
        request = request.header("Authorization", login.header());
    }
    match request.call() {
        Err(ureq::Error::StatusCode(404)) => Ok(None),
        answer => read(answer).map(Some),
    }
}

fn read(answer: Result<Response<Body>, ureq::Error>) -> Result<Value, Error> {
    match answer {
        Ok(mut response) if response.status().is_success() => {
            let text = response.body_mut().read_to_string().map_err(|_| {
                Error("The connection to ThemeSpace was lost. Try again.".to_owned())
            })?;
            serde_json::from_str(&text).map_err(|_| unreadable())
        }
        Err(ureq::Error::StatusCode(_)) | Ok(_) => Err(Error(
            "ThemeSpace couldn't answer just now. Try again in a minute.".to_owned(),
        )),
        Err(_) => Err(Error(
            "Couldn't reach ThemeSpace. Check your connection and try again.".to_owned(),
        )),
    }
}
