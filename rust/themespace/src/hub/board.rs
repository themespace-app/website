//! Everything in the folder at once, and moving any app: what the hub's window does.
use super::*;

/// Every app that shares its themes or that the hub themes, and their groups.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub apps: Vec<BoardApp>,
    pub groups: Vec<BoardGroup>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardApp {
    /// The path of its program, or a short name for one the hub themes. It tells it
    /// from the others.
    pub program: String,
    pub name: String,
    /// Whether the hub changes its settings for it.
    pub by_hub: bool,
    pub group: Option<String>,
    /// What it wears, or puts on when it next opens. Nothing is its own theme.
    pub wears: Option<Pair>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardGroup {
    pub id: String,
    /// What someone called it, or nothing.
    pub name: String,
    /// Nothing while every app in it has its own theme.
    pub wears: Option<Pair>,
}

#[cfg(test)]
impl BoardApp {
    pub(super) fn dark(&self) -> &str {
        self.wears.as_ref().map_or("", |pair| &pair.dark.id)
    }
}

/// Something to change on the [`Board`]. What's gone by then is skipped.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// Adds an app the hub themes. It keeps its own theme until it's given one.
    Add {
        app: String,
        name: String,
    },
    /// Takes off an app the hub themes.
    Remove(String),
    /// Gives an app the hub themes its own theme again, out of any group.
    Own(String),
    /// Puts one app in another's group, or starts one. It takes what they wear, or
    /// they take what it wears if they have no theme.
    Group {
        app: String,
        with: String,
    },
    /// Takes an app out of its group. It keeps what it wears.
    Out(String),
    /// Ends a group. Every app keeps what it wears.
    Split(String),
    Name {
        group: String,
        name: String,
    },
    /// Gives groups, and apps on their own, what to wear. It's by the group's ID or
    /// the app's program.
    Wear(BTreeMap<String, Pair>),
    /// Puts the groups, and what everyone wore, back as they were then.
    Back(Board),
}

impl Board {
    pub fn app(&self, program: &str) -> Option<&BoardApp> {
        self.apps.iter().find(|app| app.program == program)
    }

    pub fn group(&self, id: &str) -> Option<&BoardGroup> {
        self.groups.iter().find(|group| group.id == id)
    }

    /// The apps in a group, in order.
    pub fn members<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a BoardApp> {
        let within = move |app: &&BoardApp| app.group.as_deref() == Some(id);
        self.apps.iter().filter(within)
    }

    /// What to call a group: its name, or its apps.
    pub fn title(&self, id: &str) -> String {
        match self.group(id) {
            Some(group) if !group.name.is_empty() => group.name.clone(),
            _ => listed(
                &self
                    .members(id)
                    .map(|app| app.name.clone())
                    .collect::<Vec<_>>(),
            ),
        }
    }

    #[cfg(test)]
    pub(super) fn named(&self, name: &str) -> &BoardApp {
        self.apps.iter().find(|app| app.name == name).unwrap()
    }
}

impl Hub {
    /// Everything that's in the folder now.
    pub fn board(&self) -> Result<Board, Error> {
        Ok(self
            .open()?
            .map(|shared| shared.board())
            .unwrap_or_default())
    }

    /// Changes the board. The apps follow when they next look, or next open.
    pub fn change(&mut self, settings: &mut Settings, change: &Change) -> Result<Synced, Error> {
        let next = settings.clone();
        self.commit(settings, next, &Move::Change(change))
    }

    /// Which of the board's apps this is.
    pub fn program(&self) -> &str {
        &self.program
    }
}

impl Shared {
    fn board(&self) -> Board {
        let groups = self.groups.iter().filter_map(|(id, value)| {
            let Group { name, wears, .. } = read(value)?;
            Some(BoardGroup {
                id: id.clone(),
                name,
                wears,
            })
        });
        let groups: Vec<_> = groups.collect();
        let mut apps: Vec<_> = self
            .apps
            .iter()
            .filter_map(|(program, app)| {
                let group = groups.iter().find(|g| Some(&g.id) == app.group.as_ref());
                let wears = match group {
                    Some(group) => group.wears.clone(),
                    None => read(&app.wears)?,
                };
                Some(BoardApp {
                    program: program.clone(),
                    name: app.name.clone(),
                    by_hub: app.by_hub,
                    group: group.map(|group| group.id.clone()),
                    wears,
                })
            })
            .collect();
        apps.sort_by_key(|app: &BoardApp| (app.name.to_lowercase(), app.program.clone()));
        Board { apps, groups }
    }

    pub(super) fn change(&mut self, change: &Change) {
        match change {
            Change::Add { app, name } => self.add(app, name),
            Change::Remove(app) => {
                if self.is_by_hub(app) {
                    self.put(app, None, None);
                    self.apps.remove(app);
                }
            }
            Change::Own(app) => {
                if self.is_by_hub(app) {
                    self.put(app, None, Some(&None));
                }
            }
            Change::Group { app, with } => {
                if app == with || !self.apps.contains_key(app) {
                    return;
                }
                if let Some(group) = self.group_at(&At::App(with.clone())) {
                    self.put(app, Some(group.clone()), None);
                    let wears = self.apps[app].wears.clone();
                    if let Some(group) = self.groups.get_mut(&group)
                        && group["wears"].is_null()
                    {
                        group["wears"] = wears;
                    }
                }
            }
            Change::Out(app) => self.put(app, None, None),
            Change::Split(id) => {
                let within = |app: &&SharingApp| app.group.as_ref() == Some(id);
                let apps = self.apps.iter().filter(|(_, app)| within(app));
                for app in apps.map(|(program, _)| program.clone()).collect::<Vec<_>>() {
                    self.put(&app, None, None);
                }
            }
            Change::Name { group, name } => self.call(group, name.trim()),
            Change::Wear(pairs) => {
                for (id, pair) in pairs {
                    self.dress(id, &Some(pair.clone()));
                }
            }
            Change::Back(board) => {
                self.apps
                    .retain(|id, app| !app.by_hub || board.app(id).is_some());
                for app in board.apps.iter().filter(|app| app.by_hub) {
                    self.add(&app.program, &app.name);
                }
                for group in &board.groups {
                    if self.groups.contains_key(&group.id) {
                        self.call(&group.id, &group.name);
                        self.dress(&group.id, &group.wears);
                        continue;
                    }
                    let again = Group {
                        name: group.name.clone(),
                        wears: group.wears.clone(),
                        rest: Map::new(),
                    };
                    self.groups.insert(group.id.clone(), write(&again));
                }
                for app in &board.apps {
                    self.put(&app.program, app.group.clone(), Some(&app.wears));
                }
            }
        }
        self.tidy();
    }

    fn is_by_hub(&self, app: &str) -> bool {
        self.apps.get(app).is_some_and(|app| app.by_hub)
    }

    fn add(&mut self, app: &str, name: &str) {
        let new = || SharingApp {
            name: name.to_owned(),
            by_hub: true,
            group: None,
            wears: Value::Null,
            rest: Map::new(),
        };
        self.apps.entry(app.to_owned()).or_insert_with(new);
    }

    /// Moves an app. Without `wears`, it's what it wore in the group it leaves.
    fn put(&mut self, program: &str, group: Option<String>, wears: Option<&Option<Pair>>) {
        let Some(app) = self.apps.get_mut(program) else {
            return;
        };
        let left = std::mem::replace(&mut app.group, group);
        if let Some(wears) = wears {
            app.wears = write(wears);
        } else if let Some(left) = left.and_then(|id| self.groups.get(&id)) {
            app.wears = left["wears"].clone();
        }
    }

    /// Gives a group, or an app on its own, what to wear.
    fn dress(&mut self, id: &str, pair: &Option<Pair>) {
        if let Some(Value::Object(group)) = self.groups.get_mut(id) {
            group.insert("wears".to_owned(), write(pair));
        } else if let Some(app) = self.apps.get_mut(id).filter(|app| app.group.is_none()) {
            app.wears = write(pair);
        }
    }

    fn call(&mut self, group: &str, name: &str) {
        let Some(Value::Object(group)) = self.groups.get_mut(group) else {
            return;
        };
        match name {
            "" => group.remove("name"),
            _ => group.insert("name".to_owned(), name.into()),
        };
    }
}
