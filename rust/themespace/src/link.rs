use std::sync::LazyLock;

use crate::{Added, Catalog, Error, Theme, read_code};

/// What someone pasted to bring in a theme.
#[derive(Clone, Debug, PartialEq)]
pub enum Pasted {
    /// The theme itself, as JSON or in a link that carries it.
    Theme(Box<Theme>),
    /// Several themes, as in a file from `Settings::export` or `themespace catalog`.
    Themes(Vec<Added>),
    /// A theme code, or a link with one.
    Code(String),
    /// The ID in a link to one version of a published theme.
    Published(String),
}

impl Pasted {
    /// Reads a code, a theme's JSON or a ThemeSpace link. It never asks the
    /// network, and an app should ask its own server, not the link's.
    pub fn read(text: &str) -> Result<Self, Error> {
        let text = text.trim();
        if text.starts_with('[') || text.starts_with('{') {
            let value: serde_json::Value = serde_json::from_str(text)
                .map_err(|_| Error("That file isn't valid JSON.".to_owned()))?;
            if value.is_array() || value.get("themes").is_some_and(|t| t.is_array()) {
                return crate::catalog::entries(value).map(Self::Themes);
            }
            return Theme::from_json(text).map(|t| Self::Theme(Box::new(t)));
        }
        if let Some((_, theme)) = text.split_once("#share=") {
            let broken = || Error("This link is incomplete. Copy all of it.".to_owned());
            let json = decode(theme).and_then(|bytes| String::from_utf8(bytes).ok());
            return Theme::from_json(&json.ok_or_else(broken)?)
                .map_err(|_| broken())
                .map(|t| Self::Theme(Box::new(t)));
        }
        if let Some((_, rest)) = text.split_once("/themes/") {
            let id = rest.split(['/', '?', '#']).next().unwrap_or_default();
            if let Some(code) = id.strip_prefix("preset-").and_then(shipped_code) {
                return Ok(Self::Code(code));
            }
            let hex = |c: char| c.is_ascii_hexdigit() || c == '-';
            if id.len() == 36 && id.chars().all(hex) {
                return Ok(Self::Published(id.to_owned()));
            }
            if let Some(code) = read_code(id) {
                return Ok(Self::Code(code));
            }
        }
        read_code(text).map(Self::Code).ok_or_else(|| {
            Error(
                "That isn't a theme code, link or JSON. Codes are 5 or 8 letters without vowels, like SHJLK or KQMX-HTZR."
                    .to_owned(),
            )
        })
    }
}

/// The code of a theme ThemeSpace ships, whether or not this app offers it.
fn shipped_code(id: &str) -> Option<String> {
    static SHIPPED: LazyLock<Catalog> = LazyLock::new(Catalog::default);
    SHIPPED.code(id).map(str::to_owned)
}

/// The page of a theme on ThemeSpace.
pub fn theme_link(server: &str, code: &str) -> String {
    format!("{}/themes/{code}", server.trim_end_matches('/'))
}

/// Opens the website's Studio with this theme, to save or publish there. The theme
/// is after the `#`, which browsers keep to themselves.
pub fn upload_link(server: &str, theme: &Theme) -> String {
    let json = serde_json::to_string(theme).expect("a theme is plain JSON");
    let theme = encode(json.as_bytes());
    format!("{}/#share={theme}", server.trim_end_matches('/'))
}

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Base64 for links, without padding.
fn encode(bytes: &[u8]) -> String {
    let mut text = String::new();
    for three in bytes.chunks(3) {
        let all = (0..3).fold(0, |all, i| {
            all << 8 | u32::from(three.get(i).copied().unwrap_or(0))
        });
        for i in 0..=three.len() {
            text.push(DIGITS[(all >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    text
}

fn decode(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    for four in text.trim_end_matches('=').as_bytes().chunks(4) {
        if four.len() == 1 {
            return None;
        }
        let mut all = 0;
        for i in 0..4 {
            let digit = match four.get(i) {
                Some(digit) => DIGITS.iter().position(|d| d == digit)?,
                None => 0,
            };
            all = all << 6 | digit as u32;
        }
        bytes.extend(&all.to_be_bytes()[1..four.len()]);
    }
    Some(bytes)
}
