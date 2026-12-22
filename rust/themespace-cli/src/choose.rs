//! What `apply` may touch. It never widens beyond what the person named.

#[derive(Debug, PartialEq)]
pub enum Choice {
    Apps(Vec<String>),
    Ask,
    Refuse(String),
}

#[derive(Default)]
pub struct Asked<'a> {
    /// Supported apps installed here, in display order.
    pub found: &'a [&'a str],
    /// From --app, if given.
    pub named: Option<&'a [String]>,
    pub all: bool,
    pub yes: bool,
    /// Someone is at a terminal to pick.
    pub can_ask: bool,
}

pub fn choose_apps(asked: &Asked) -> Choice {
    let refuse = |why: &str| Choice::Refuse(why.to_owned());
    match asked.named {
        Some(_) if asked.all => refuse("Use --app or --all, not both."),
        Some(named) => match named.iter().find(|id| !asked.found.contains(&id.as_str())) {
            Some(missing) => Choice::Refuse(format!("{missing} isn't installed here.")),
            None => Choice::Apps(named.to_vec()),
        },
        None if asked.all => Choice::Apps(asked.found.iter().map(|&id| id.to_owned()).collect()),
        None if asked.yes => {
            refuse("--yes needs the apps named: --app ghostty,vscode, or --all for every app here.")
        }
        None if asked.can_ask => Choice::Ask,
        None => refuse("Say which apps: --app ghostty,vscode, or --all for every app here."),
    }
}

/// A picker answer: numbers like "1,3", or "all". Unknown parts make it nothing.
pub fn read_pick(answer: &str, found: &[&str]) -> Option<Vec<String>> {
    let text = answer.trim().to_lowercase();
    if text == "all" {
        return Some(found.iter().map(|&id| id.to_owned()).collect());
    }
    let mut picked: Vec<String> = Vec::new();
    let parts = text.split(|c: char| c.is_whitespace() || c == ',');
    for part in parts.filter(|part| !part.is_empty()) {
        let id = match part.parse::<usize>() {
            Ok(number) => found.get(number.checked_sub(1)?)?,
            Err(_) => found.iter().find(|&&id| id == part)?,
        };
        if !picked.iter().any(|p| p == id) {
            picked.push((*id).to_owned());
        }
    }
    Some(picked)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOUND: &[&str] = &["ghostty", "vscode", "bat"];

    fn strings(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|&id| id.to_owned()).collect()
    }

    #[test]
    fn apply_never_chooses_more_than_the_person_named() {
        let bat = strings(&["bat"]);
        let zed = strings(&["zed"]);
        let here = || Asked {
            found: FOUND,
            ..Asked::default()
        };
        let named = Some(&bat[..]);
        let choice = choose_apps(&Asked { named, ..here() });
        assert_eq!(choice, Choice::Apps(bat.clone()));
        let choice = choose_apps(&Asked {
            named,
            yes: true,
            ..here()
        });
        assert_eq!(choice, Choice::Apps(bat.clone()));
        let choice = choose_apps(&Asked {
            all: true,
            ..here()
        });
        assert_eq!(choice, Choice::Apps(strings(FOUND)));
        let choice = choose_apps(&Asked {
            can_ask: true,
            ..here()
        });
        assert_eq!(choice, Choice::Ask);
        for refused in [
            here(),
            Asked {
                yes: true,
                can_ask: true,
                ..here()
            },
            Asked {
                named: Some(&zed),
                can_ask: true,
                ..here()
            },
            Asked {
                named,
                all: true,
                can_ask: true,
                ..here()
            },
        ] {
            assert!(matches!(choose_apps(&refused), Choice::Refuse(_)));
        }
    }

    #[test]
    fn the_picker_takes_numbers_names_or_all() {
        let pick = |answer| read_pick(answer, FOUND);
        assert_eq!(pick("1, 3"), Some(strings(&["ghostty", "bat"])));
        assert_eq!(pick("3 3 1"), Some(strings(&["bat", "ghostty"])));
        assert_eq!(pick("vscode"), Some(strings(&["vscode"])));
        assert_eq!(pick("ALL"), Some(strings(FOUND)));
        assert_eq!(pick("  "), Some(Vec::new()));
        for wrong in ["0", "4", "1,x", "-1"] {
            assert_eq!(pick(wrong), None, "{wrong}");
        }
    }
}
