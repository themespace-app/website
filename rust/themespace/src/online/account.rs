//! Keeps the themes here and in someone's account the same. Nothing is ever deleted
//! by it, on either side.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Error, Found, Login, address, agent, read, unreadable};
use crate::{
    Added, Settings, Theme,
    hub::{Keep, mark},
    read_code,
};

/// The themes in someone's account.
#[derive(Clone, Debug)]
pub struct Account {
    owner: String,
    themes: Vec<Online>,
}

#[derive(Clone, Debug)]
struct Online {
    revision: u64,
    found: Found,
}

/// What was last the same here and in an account. Keep it with serde.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Known {
    owner: String,
    /// By the ID each has online.
    themes: BTreeMap<String, Same>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Same {
    revision: u64,
    /// Of the copy here.
    mark: String,
    /// Its ID here, where another theme may have had the one it has online.
    here: String,
}

/// A theme to save to the account, with [`save`].
#[derive(Clone, Debug, PartialEq)]
pub struct Unsaved {
    /// With the ID it has online.
    pub theme: Theme,
    same: Same,
    /// Whether it's online already.
    changes: bool,
}

/// What's left after [`Known::meet`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Met {
    pub unsaved: Vec<Unsaved>,
    /// Changed here and online. Each stays as it is until someone chooses.
    pub clashes: Vec<Apart>,
    /// How many are only here because they were deleted from the account.
    pub only_here: usize,
}

/// One theme, different here and online.
#[derive(Clone, Debug, PartialEq)]
pub struct Apart {
    pub here: Theme,
    /// Its ID is the one to [settle](Known::settle).
    pub online: Theme,
}

/// What came of saving a theme.
#[derive(Clone, Debug, PartialEq)]
pub enum Saved {
    /// With what to tell [`Known::saved`].
    Yes(u64),
    /// Someone changed it online since. Look again.
    ChangedOnline,
    /// The account doesn't take it, and why.
    Refused(Error),
    SignInEnded,
}

/// The themes in the account, or nothing if this sign-in has ended.
pub fn account(login: &Login) -> Result<Option<Account>, Error> {
    let Some(answer) = login.library()? else {
        return Ok(None);
    };
    let list = answer["items"].as_array().ok_or_else(unreadable)?;
    let owner = answer["owner"].as_str().ok_or_else(unreadable)?.to_owned();
    let themes = list.iter().filter(|item| item["kind"] == "theme");
    let read = |item: &Value| {
        Some(Online {
            revision: item["revision"].as_u64()?,
            found: Found {
                theme: serde_json::from_value(item["item"].clone()).ok()?,
                code: read_code(item["sharing"]["code"].as_str()?)?,
                private: item["sharing"]["access"] == "private",
            },
        })
    };
    // Leaving out one this version can't read would look as if it were deleted.
    let themes = themes.map(read).collect::<Option<_>>();
    let themes = themes.ok_or_else(unreadable)?;
    Ok(Some(Account { owner, themes }))
}

/// Saves a theme to the account, privately if it's new. Only a sign-in from
/// [`SignIn::for_hub`](super::SignIn::for_hub) may.
pub fn save(login: &Login, unsaved: &Unsaved) -> Result<Saved, Error> {
    let path = format!("/api/library/theme/{}", unsaved.theme.id);
    let revision = unsaved.changes.then_some(unsaved.same.revision);
    let answer = agent()
        .put(address(login.server(), &path))
        .config()
        .http_status_as_error(false)
        .build()
        .header("Authorization", login.header())
        .send_json(json!({ "item": unsaved.theme, "revision": revision }));
    let status = answer.as_ref().map_or(0, |a| a.status().as_u16());
    match status {
        400 | 403 | 404 | 409 | 413 => {
            let text = answer.ok().map(|mut a| a.body_mut().read_to_string());
            let text = text.and_then(Result::ok).unwrap_or_default();
            let body: Value = serde_json::from_str(&text).unwrap_or_default();
            let why = body["error"].as_str().unwrap_or("ThemeSpace refused it.");
            // The other 409 is a full account.
            Ok(match why.contains("changed somewhere else") {
                true => Saved::ChangedOnline,
                false => Saved::Refused(Error(why.to_owned())),
            })
        }
        401 => Ok(Saved::SignInEnded),
        _ => {
            let revision = read(answer)?["revision"].as_u64();
            revision.map(Saved::Yes).ok_or_else(unreadable)
        }
    }
}

impl Account {
    /// How many themes it has.
    pub fn count(&self) -> usize {
        self.themes.len()
    }

    fn find(&self, id: &str) -> Option<&Online> {
        self.themes.iter().find(|t| t.found.theme.id == id)
    }
}

impl Known {
    /// Brings what's new or changed online into `settings`, and says what to save.
    pub fn meet(&mut self, settings: &mut Settings, account: &Account) -> Met {
        if self.owner != account.owner {
            *self = Self {
                owner: account.owner.clone(),
                ..Self::default()
            };
        }
        let mut met = Met::default();
        for online in &account.themes {
            let id = &online.found.theme.id;
            let Some(same) = self.themes.get(id).cloned() else {
                let taken = self.themes.values().any(|same| same.here == *id);
                match added(settings, id).filter(|_| !taken) {
                    None => self.bring(settings, online, None),
                    Some(here) if here.theme == online.found.theme => {
                        self.note(settings, online, id);
                    }
                    Some(here) => met.clashes.push(apart(here, online)),
                }
                continue;
            };
            // One that was deleted here stays so.
            let Some(here) = added(settings, &same.here) else {
                continue;
            };
            let changed = same.mark != mark(&here.theme);
            match (changed, same.revision != online.revision) {
                (false, true) => self.bring(settings, online, Some(&same.here)),
                (false, false) => self.note(settings, online, &same.here),
                (true, false) => met.unsaved.push(unsaved(here, id, Some(online))),
                (true, true) if as_online(here, id) == online.found.theme => {
                    self.note(settings, online, &same.here);
                }
                (true, true) => met.clashes.push(apart(here, online)),
            }
        }
        self.themes
            .retain(|id, same| account.find(id).is_some() || added(settings, &same.here).is_some());
        for here in settings.added() {
            let id = &here.theme.id;
            match self.themes.iter().find(|(_, same)| same.here == *id) {
                Some((online, _)) if account.find(online).is_none() => met.only_here += 1,
                Some(_) => {}
                // It has met one online already.
                None if account.find(id).is_some() => {}
                None => met.unsaved.push(unsaved(here, id, None)),
            }
        }
        met
    }

    /// Settles one that's [`Apart`]. What it returns is still to be saved.
    pub fn settle(
        &mut self,
        settings: &mut Settings,
        account: &Account,
        id: &str,
        keep: Keep,
    ) -> Option<Unsaved> {
        let online = account.find(id)?;
        let here = self.themes.get(id).map_or(id, |same| &same.here).to_owned();
        match keep {
            Keep::Mine => Some(unsaved(added(settings, &here)?, id, Some(online))),
            Keep::Theirs => {
                self.bring(settings, online, Some(&here));
                None
            }
        }
    }

    /// After [`save`] said yes.
    pub fn saved(&mut self, unsaved: &Unsaved, revision: u64) {
        let same = Same {
            revision,
            ..unsaved.same.clone()
        };
        self.themes.insert(unsaved.theme.id.clone(), same);
    }

    /// Lets those that were deleted from the account be saved to it again.
    pub fn save_again(&mut self, account: &Account) {
        self.themes.retain(|id, _| account.find(id).is_some());
    }

    /// `here` is the one it replaces.
    fn bring(&mut self, settings: &mut Settings, online: &Online, here: Option<&str>) {
        let here = match here {
            Some(here) => {
                let mut theme = online.found.theme.clone();
                here.clone_into(&mut theme.id);
                settings.keep(Added {
                    theme,
                    code: Some(online.found.code.clone()),
                    private: online.found.private,
                });
                here.to_owned()
            }
            None => settings.insert_found(online.found.clone()),
        };
        self.note(settings, online, &here);
    }

    /// The two are the same now.
    fn note(&mut self, settings: &mut Settings, online: &Online, here: &str) {
        let found = &online.found;
        if let Some(kept) = settings.added.iter_mut().find(|a| a.theme.id == here)
            // One added by someone else's code keeps it.
            && (kept.code.is_none() || kept.private || kept.code.as_ref() == Some(&found.code))
        {
            kept.code = Some(found.code.clone());
            kept.private = found.private;
        }
        let same = Same {
            revision: online.revision,
            mark: added(settings, here).map_or(String::new(), |a| mark(&a.theme)),
            here: here.to_owned(),
        };
        self.themes.insert(found.theme.id.clone(), same);
    }
}

fn added<'a>(settings: &'a Settings, id: &str) -> Option<&'a Added> {
    settings.added().iter().find(|a| a.theme.id == id)
}

fn as_online(here: &Added, id: &str) -> Theme {
    let mut theme = here.theme.clone();
    id.clone_into(&mut theme.id);
    theme
}

fn unsaved(here: &Added, id: &str, online: Option<&Online>) -> Unsaved {
    Unsaved {
        theme: as_online(here, id),
        same: Same {
            revision: online.map_or(0, |online| online.revision),
            mark: mark(&here.theme),
            here: here.theme.id.clone(),
        },
        changes: online.is_some(),
    }
}

fn apart(here: &Added, online: &Online) -> Apart {
    Apart {
        here: here.theme.clone(),
        online: online.found.theme.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(id: &str, name: &str) -> Theme {
        let mut theme = Theme::all()[0].clone();
        theme.id = id.to_owned();
        theme.name = name.to_owned();
        theme
    }

    fn account(owner: &str, themes: &[(&str, &str, u64)]) -> Account {
        let themes = themes.iter().map(|(id, name, revision)| Online {
            revision: *revision,
            found: Found {
                theme: theme(id, name),
                code: "KQMXHTZR".to_owned(),
                private: true,
            },
        });
        Account {
            owner: owner.to_owned(),
            themes: themes.collect(),
        }
    }

    fn change(settings: &mut Settings, id: &str, name: &str) {
        let theme = theme(id, name);
        settings.keep(Added {
            theme,
            code: None,
            private: false,
        });
    }

    fn names(settings: &Settings) -> Vec<&str> {
        settings.added().iter().map(|a| &*a.theme.name).collect()
    }

    fn to_save(met: &Met) -> Vec<(&str, Option<u64>)> {
        let of = |u: &Unsaved| u.changes.then_some(u.same.revision);
        met.unsaved
            .iter()
            .map(|u| (&*u.theme.name, of(u)))
            .collect()
    }

    /// One theme that's the same on both sides, at revision 5.
    fn same() -> (Known, Settings) {
        let (mut known, mut settings) = (Known::default(), Settings::default());
        known.meet(&mut settings, &account("ada", &[("a", "One", 5)]));
        (known, settings)
    }

    #[test]
    fn new_themes_go_both_ways_and_then_nothing_is_left_to_do() {
        let (mut known, mut settings) = (Known::default(), Settings::default());
        change(&mut settings, "here", "Here");
        let online = account("ada", &[("there", "There", 5)]);
        let met = known.meet(&mut settings, &online);
        assert_eq!(names(&settings), ["Here", "There"]);
        assert_eq!(settings.code("there"), Some("KQMXHTZR"));
        assert_eq!(to_save(&met), [("Here", None)]);
        known.saved(&met.unsaved[0], 9);
        let online = account("ada", &[("there", "There", 5), ("here", "Here", 9)]);
        assert_eq!(known.meet(&mut settings, &online), Met::default());
        assert_eq!(settings.code("here"), Some("KQMXHTZR"), "it has one now");
        // A saved theme that had changed again meanwhile is saved again.
        change(&mut settings, "here", "Here 2");
        assert_eq!(
            to_save(&known.meet(&mut settings, &online)),
            [("Here 2", Some(9))]
        );
    }

    #[test]
    fn what_changed_on_one_side_changes_on_the_other() {
        let (mut known, mut settings) = same();
        settings.choose("a");
        let met = known.meet(&mut settings, &account("ada", &[("a", "Two", 6)]));
        assert_eq!((names(&settings), met), (vec!["Two"], Met::default()));
        assert_eq!(
            settings.theme(crate::Appearance::Dark).name,
            "Two",
            "in use too"
        );
        change(&mut settings, "a", "Three");
        let met = known.meet(&mut settings, &account("ada", &[("a", "Two", 6)]));
        assert_eq!(to_save(&met), [("Three", Some(6))]);
    }

    #[test]
    fn what_changed_on_both_waits_for_someone_to_choose() {
        for (keep, name, saves) in [
            (Keep::Mine, "Mine", Some(("Mine", Some(6)))),
            (Keep::Theirs, "Theirs", None),
        ] {
            let (mut known, mut settings) = same();
            change(&mut settings, "a", "Mine");
            let online = account("ada", &[("a", "Theirs", 6)]);
            let met = known.meet(&mut settings, &online);
            assert_eq!(met.clashes.len(), 1);
            assert!(met.unsaved.is_empty());
            assert_eq!(names(&settings), ["Mine"]);
            let unsaved = known.settle(&mut settings, &online, "a", keep);
            assert_eq!(names(&settings), [name]);
            let unsaved = Met {
                unsaved: unsaved.into_iter().collect(),
                ..Met::default()
            };
            assert_eq!(to_save(&unsaved), Vec::from_iter(saves));
            if keep == Keep::Theirs {
                assert_eq!(known.meet(&mut settings, &online), Met::default());
            }
        }
        // Changed to the same thing on both, it's settled already.
        let (mut known, mut settings) = same();
        change(&mut settings, "a", "Both");
        let online = account("ada", &[("a", "Both", 6)]);
        assert_eq!(known.meet(&mut settings, &online), Met::default());
    }

    #[test]
    fn a_different_theme_with_the_same_id_asks_too() {
        let (mut known, mut settings) = (Known::default(), Settings::default());
        change(&mut settings, "a", "Mine");
        let online = account("ada", &[("a", "Theirs", 5)]);
        let met = known.meet(&mut settings, &online);
        assert_eq!((met.clashes.len(), met.unsaved.len()), (1, 0));
        assert_eq!(names(&settings), ["Mine"]);
    }

    #[test]
    fn nothing_is_deleted_and_nothing_deleted_comes_back() {
        let online = account("ada", &[("a", "One", 5)]);
        let (mut known, mut settings) = same();
        settings.remove("a");
        assert_eq!(known.meet(&mut settings, &online), Met::default());
        assert!(settings.added().is_empty());
        let edited = account("ada", &[("a", "Two", 6)]);
        assert_eq!(known.meet(&mut settings, &edited), Met::default());
        assert!(settings.added().is_empty());

        let (mut known, mut settings) = same();
        let empty = account("ada", &[]);
        let met = known.meet(&mut settings, &empty);
        assert_eq!((met.only_here, met.unsaved.len()), (1, 0));
        assert_eq!(names(&settings), ["One"]);
        known.save_again(&empty);
        assert_eq!(to_save(&known.meet(&mut settings, &empty)), [("One", None)]);
    }

    #[test]
    fn another_account_starts_over() {
        let (mut known, mut settings) = same();
        let met = known.meet(&mut settings, &account("bob", &[]));
        assert_eq!(to_save(&met), [("One", None)]);
    }

    #[test]
    fn one_with_a_shipped_themes_id_has_its_own_here_and_is_one_theme() {
        let shipped = Theme::all()[0].clone();
        let (mut known, mut settings) = (Known::default(), Settings::default());
        let online = account("ada", &[(&shipped.id, "Changed", 5)]);
        known.meet(&mut settings, &online);
        assert_ne!(settings.added()[0].theme.id, shipped.id);
        assert_eq!(known.meet(&mut settings, &online), Met::default());
        let here = settings.added()[0].theme.id.clone();
        change(&mut settings, &here, "Again");
        let met = known.meet(&mut settings, &online);
        assert_eq!(met.unsaved[0].theme.id, shipped.id);
        // An unchanged one is here already.
        let mut settings = Settings::default();
        let online = account("bob", &[(&shipped.id, &shipped.name, 5)]);
        for _ in 0..2 {
            assert_eq!(known.meet(&mut settings, &online), Met::default());
            assert!(settings.added().is_empty());
        }
    }
}
