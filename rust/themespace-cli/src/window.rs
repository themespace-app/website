//! The hub's window. What it does is in
//! `specs/themespace-everywhere/slices/14-hub.md`.
mod account;
mod apps;
mod board;
mod history;
mod keeper;
mod logo;
mod look;
mod looks;
mod places;
mod theme_page;
mod themes;
mod waiting;

use std::{
    io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use eframe::egui::{
    self, Align2, Area, CentralPanel, Context, Frame, Key, Margin, Modifiers, Order, Panel, Pos2,
    Rect, Response, Role, Sense, Ui, WidgetInfo, pos2, vec2,
};
use serde::{Deserialize, Serialize};
use themespace::{
    Appearance, Error, Mode, Settings, Theme,
    hub::{Board, Change, Hub, Pair, Synced},
};
use themespace_egui::apply;

use crate::{
    apps::App,
    pick::{self, Note},
    system::{self, System},
};
use account::Account;
use board::Drag;
use history::{History, Step, Who};
use keeper::Keeper;
use look::Look;
use looks::SavedLook;
use places::{Items, Places};
use themes::Library;
use waiting::{Changes, Pairs};

/// How often to look whether an app changed something.
const LOOK: Duration = Duration::from_millis(500);
const TOAST: Duration = Duration::from_secs(8);

pub fn open(system: System, server: &str) -> Result<(), Error> {
    let Some(folder) = Hub::folder() else {
        return Err(Error("The hub only works on Linux for now.".to_owned()));
    };
    if ["DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET"]
        .iter()
        .all(|name| system::variable(name).is_none())
    {
        return Err(Error(
            "The hub is a window, and there's no desktop here to show it.".to_owned(),
        ));
    }
    let window = Window::new(Hub::new(&folder, "Hub"), system, server)?;
    let mut watcher = window.hub.clone();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ThemeSpace hub")
            .with_app_id("app.themespace.hub")
            .with_inner_size([1100.0, 750.0])
            .with_min_inner_size([360.0, 420.0]),
        ..Default::default()
    };
    let start = move |cc: &eframe::CreationContext<'_>| {
        fonts(&cc.egui_ctx);
        let ctx = cc.egui_ctx.clone();
        thread::spawn(move || {
            loop {
                if watcher.glance() {
                    ctx.request_repaint();
                }
                thread::sleep(LOOK);
            }
        });
        Ok(Box::new(window) as Box<dyn eframe::App>)
    };
    eframe::run_native("themespace-hub", options, Box::new(start))
        .map_err(|error| Error(format!("Couldn't open a window: {error}")))
}

fn fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    let inter = egui::FontData::from_static(include_bytes!("../fonts/Inter.ttf"));
    fonts.font_data.insert("Inter".to_owned(), inter.into());
    let first = fonts.families.entry(egui::FontFamily::Proportional);
    first.or_default().insert(0, "Inter".to_owned());
    ctx.set_fonts(fonts);
}

/// What the hub remembers.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
struct Saved {
    settings: Settings,
    #[serde(default)]
    places: Places,
    /// The newest first.
    #[serde(default)]
    looks: Vec<SavedLook>,
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Board,
    Themes,
    Apps,
    Looks,
    History,
    Settings,
    Account,
}

/// How things were, to go back to.
#[derive(Clone)]
struct Before {
    board: Board,
    places: Places,
    looks: Vec<SavedLook>,
    /// What waited, and was dropped by putting on a look or going back.
    dropped: Pairs,
    /// What it did in the history.
    step: Step,
}

struct Toast {
    text: String,
    undo: bool,
    since: Instant,
}

/// Something someone did.
enum Act {
    /// Both are apps.
    Group {
        app: String,
        with: String,
    },
    Out {
        app: String,
        at: Option<[i32; 2]>,
    },
    Split(String),
    Name(String, String),
    /// A group or an app on its own.
    Move(String, [i32; 2]),
    Tidy,
    Undo,
    OwnLook,
    /// Changes a theme, for one mode if it's given. It waits to be accepted.
    PutOn {
        id: String,
        theme: Box<Theme>,
        mode: Option<Appearance>,
    },
    /// For one mode, or both.
    Accept(Vec<String>, Option<Appearance>),
    Reject(Vec<String>, Option<Appearance>),
    /// The hub wears a theme, just to look.
    Preview(Option<Box<Theme>>),
    /// Opens the Apps tab.
    Apps,
    /// One the hub can theme.
    Add(&'static str),
    Remove(String),
    /// Gives one the hub themes its own theme again.
    Own(String),
    /// Lets an app keep what someone picked in it, and says so.
    LetGo(String, String),
    /// Takes in a theme picked in ThemeSpace's panel inside an app, for its whole group.
    Panel(String, Box<Pair>),
    /// Tries to change one that failed again.
    Again(String),
    /// Closes an app and opens it again.
    Restart(String),
    /// Finds an app on the Board.
    Show(String),
    /// Opens Themes to pick one for a group or app.
    SetFor(String),
    /// Starts an app.
    Open(String),
    /// Copies what an app or group wears.
    CopyTheme(String),
    /// Gives an app or group the theme that was copied. It waits to be accepted.
    Paste(String),
    /// Shows only what changed for this app.
    History(String),
    /// Copies the text, and says what it was.
    Copy(String, String),
    Account(account::Do),
    SaveLook,
    /// Looks go by where they are in the list.
    PutOnLook(usize),
    NameLook(usize, String),
    DeleteLook(usize),
    /// Undoes or redoes one thing in the history, by where it is in the list, and
    /// leaves the rest.
    Flip(usize),
    /// Undoes one and everything since.
    UndoTo(usize),
    /// Redoes one and everything before it.
    RedoTo(usize),
    /// Redoes what was undone last.
    Redo,
}

pub struct Window {
    file: PathBuf,
    system: System,
    hub: Hub,
    keeper: Keeper,
    /// Apps it could add.
    found: Vec<&'static App>,
    /// The app whose details are open.
    opened: Option<String>,
    /// The app to go to on the Board.
    finding: Option<String>,
    now: Saved,
    history: History,
    kept: Option<Saved>,
    /// What's saved.
    board: Board,
    /// The board as the apps show it, with what waits.
    shown: Board,
    changes: Changes,
    preview: Option<Theme>,
    library: Library,
    page: Page,
    undo: Vec<Before>,
    toast: Option<Toast>,
    problem: Option<String>,
    dressed: Option<Settings>,
    /// The colors it had, the ones it's getting, and how many times they changed.
    looks: Option<(Look, Look, u32)>,
    drag: Option<Drag>,
    /// The group whose name is being typed.
    naming: Option<(String, String)>,
    /// The look whose name is being typed.
    naming_look: Option<(usize, String)>,
    /// How wide the board was last drawn, in pegs.
    columns: i32,
    /// For the clipboard.
    copied: Option<String>,
    /// The theme to paste.
    pair: Option<Pair>,
    /// The piece whose menu lists what to group it with.
    joining: Option<String>,
    /// The app History is only about.
    past_of: Option<String>,
    start: fn(&Path) -> io::Result<()>,
    account: Account,
}

impl Window {
    fn new(hub: Hub, system: System, server: &str) -> Result<Self, Error> {
        let file = system.config.join("themespace/hub.json");
        let kept: Option<Saved> = match system::read(&file)? {
            Some(text) => Some(serde_json::from_str(&text).map_err(|_| {
                Error(format!(
                    "What the hub remembers is damaged. Move this file away to start over: {}",
                    file.display()
                ))
            })?),
            None => None,
        };
        let now = kept.clone().unwrap_or_else(|| {
            let mut new = Saved::default();
            new.settings.wear(look::own(), look::own());
            new
        });
        let mut window = Self {
            file,
            keeper: Keeper::new(system.clone()),
            account: Account::new(&system, server),
            history: History::open(&system),
            system,
            hub,
            found: Vec::new(),
            opened: None,
            finding: None,
            now,
            kept,
            board: Board::default(),
            shown: Board::default(),
            changes: Changes::default(),
            preview: None,
            library: Library::default(),
            page: Page::Board,
            undo: Vec::new(),
            toast: None,
            problem: None,
            dressed: None,
            looks: None,
            drag: None,
            naming: None,
            naming_look: None,
            columns: 44,
            copied: None,
            pair: None,
            joining: None,
            past_of: None,
            start: system::start,
        };
        // Opening the hub is what connects it.
        let done = window.hub.share(&mut window.now.settings);
        if window.took(done) {
            window.keeper.catch_up(&window.system, &window.board);
            window.list(Who::Closed, None);
        }
        // It's in the history as from while the hub was closed.
        pick::heard(&window.system);
        window.show_waiting();
        window.keep();
        window.account.heard(&window.now.settings);
        Ok(window)
    }

    /// After anything with the folder: shows it as it is now, or what went wrong.
    fn took(&mut self, done: Result<Synced, Error>) -> bool {
        let board = done.and_then(|_| self.hub.board());
        self.problem = board.as_ref().err().map(Error::to_string);
        let Ok(board) = board else {
            return false;
        };
        let before = std::mem::replace(&mut self.board, board);
        self.keeper.keep_up(&before, &self.board);
        self.find_apps();
        true
    }

    fn keep(&mut self) {
        if let Err(error) = self.history.keep() {
            self.problem = Some(error.to_string());
        }
        if self.kept.as_ref() == Some(&self.now) {
            return;
        }
        let text = serde_json::to_string(&self.now).expect("plain JSON");
        match system::write(&self.file, &text) {
            Ok(()) => self.kept = Some(self.now.clone()),
            Err(error) => self.problem = Some(error.to_string()),
        }
    }

    /// Takes in what apps changed.
    fn hear(&mut self) {
        if self.hub.has_news() {
            self.listen();
        }
    }

    fn listen(&mut self) {
        let before = self.board.clone();
        let places = self.now.places.clone();
        let done = self.hub.sync(&mut self.now.settings);
        let left = matches!(done, Ok(Synced { left_group: true }));
        self.took(done);
        // Asked each time, as an old one says nothing about the next change.
        let picked = pick::heard(&self.system);
        let waited = self.changes.pairs.clone();
        if self.board != before {
            // Going back now would undo what the app did.
            self.undo.clear();
            if let Some(toast) = &mut self.toast {
                toast.undo = false;
            }
            self.find_places(&before);
            self.give_way(&before);
        }
        let listed = self.list(Who::App, None);
        self.show_waiting();
        if let Some(picked) = picked.filter(|_| listed) {
            self.say_picked(&picked, before, places, &waited);
        }
        self.account.heard(&self.now.settings);
        if left {
            self.say(
                "The hub and its group both changed theme, so it left the group.",
                false,
            );
        }
    }

    /// Says what was picked in ThemeSpace's plugin inside an app, which changed its whole
    /// group already, and how to go back.
    fn say_picked(&mut self, picked: &Note, before: Board, places: Places, waited: &Pairs) {
        let Some(app) = self.board.app(&picked.app) else {
            return;
        };
        if app.wears.as_ref() != Some(&picked.pair) {
            return;
        }
        let gone = waited.get(&picked.item).filter(|_| {
            let is_pick = self.changes.picks.contains_key(&picked.item);
            !is_pick && !self.changes.pairs.contains_key(&picked.item)
        });
        let text = self.picked_said(
            &picked.item,
            &picked.pair,
            &app.name.clone(),
            gone.is_some(),
        );
        let gone = gone.map(|pair| (picked.item.clone(), pair.clone()));
        self.undo.push(Before {
            board: before,
            places,
            looks: self.now.looks.clone(),
            dropped: gone.into_iter().collect(),
            step: Step::Rows(1),
        });
        self.say(text, true);
    }

    fn picked_said(&self, item: &str, pair: &Pair, app: &str, waited: bool) -> String {
        let wears = if self.is_one(item) { "wears" } else { "wear" };
        let gone = match waited {
            true => " What waited for it is gone.",
            false => "",
        };
        format!(
            "{} now {wears} {}, picked in {app}.{gone}",
            self.title(item),
            pair.name(),
        )
    }

    fn say(&mut self, text: impl Into<String>, undo: bool) {
        self.toast = Some(Toast {
            text: text.into(),
            undo,
            since: Instant::now(),
        });
    }

    fn items(&self) -> Items {
        let groups = self.board.groups.iter();
        let groups = groups.map(|g| (g.id.clone(), self.board.members(&g.id).count()));
        let alone = self.board.apps.iter().filter(|app| app.group.is_none());
        groups
            .chain(alone.map(|app| (app.program.clone(), 1)))
            .collect()
    }

    /// The group an app is in, or the app.
    fn item_of(&self, program: &str) -> String {
        let group = self.board.app(program).and_then(|app| app.group.clone());
        group.unwrap_or_else(|| program.to_owned())
    }

    /// Gives the last app of a group that ended the group's place, and forgets
    /// the places of what's gone.
    fn find_places(&mut self, before: &Board) {
        for app in self.board.apps.iter().filter(|app| app.group.is_none()) {
            let was = before.app(&app.program).and_then(|app| app.group.as_ref());
            let Some(was) = was.filter(|id| self.board.group(id).is_none()) else {
                continue;
            };
            if !self.now.places.contains_key(&app.program)
                && let Some(place) = self.now.places.remove(was)
            {
                self.now.places.insert(app.program.clone(), place);
            }
        }
        let items = self.items();
        self.now
            .places
            .retain(|id, _| items.iter().any(|(item, _)| item == id));
    }

    /// Keeps things where they're drawn. `first` stays put if it's over another.
    fn settle(&mut self, first: Option<&str>) {
        let columns = self.columns.max(board::WIDE);
        let areas = places::settle(&self.items(), &self.now.places, first, columns);
        self.now.places = areas.into_iter().map(|(id, a)| (id, [a.x, a.y])).collect();
    }

    fn change(&mut self, change: &Change) -> bool {
        let done = self.hub.change(&mut self.now.settings, change);
        self.took(done)
    }

    fn act(&mut self, ctx: &Context, act: Act) {
        let mut before = Before {
            board: self.board.clone(),
            places: self.now.places.clone(),
            looks: self.now.looks.clone(),
            dropped: Pairs::new(),
            step: Step::None,
        };
        let name =
            |board: &Board, app: &str| board.app(app).map_or(String::new(), |a| a.name.clone());
        let mut first = None;
        let mut said = None;
        // What the history says, when that isn't plain from the change.
        let mut listed_as = None;
        match act {
            Act::PutOn { id, theme, mode } => {
                if id == self.item_of(self.hub.program()) {
                    self.preview = None;
                }
                self.put_on(&id, &theme, mode);
                return;
            }
            Act::Reject(mut ids, mode) => {
                let picks = self.only_there(&ids);
                ids.retain(|id| !self.changes.picks.contains_key(id));
                if !ids.is_empty() {
                    self.reject(&ids, mode);
                }
                for pick in picks {
                    self.act(ctx, pick);
                }
                return;
            }
            Act::Preview(theme) => {
                self.preview = theme.map(|theme| *theme);
                self.toast = None;
                return;
            }
            Act::Apps => {
                logo::again(ctx);
                self.find_apps();
                self.page = Page::Apps;
                return;
            }
            Act::Account(what) => {
                self.do_account(ctx, what);
                return;
            }
            Act::Restart(app) => {
                self.keeper.restart(&app, self.start);
                self.say(format!("Restarting {}…", name(&self.board, &app)), false);
                return;
            }
            Act::Again(app) => {
                self.keeper.again(&app);
                return;
            }
            Act::Show(app) => {
                self.page = Page::Board;
                self.finding = Some(app);
                return;
            }
            Act::SetFor(id) => {
                self.page = Page::Themes;
                self.library.set_for(id);
                return;
            }
            Act::Open(app) => {
                let name = name(&self.board, &app);
                let started = self.starter(&app).map(|program| (self.start)(&program));
                self.say(
                    match started {
                        Some(Ok(())) => format!("Opening {name}…"),
                        _ => format!("Couldn't open {name}. It may have been moved or removed."),
                    },
                    false,
                );
                return;
            }
            Act::CopyTheme(id) => {
                let Some(pair) = self.wears(&id) else {
                    return;
                };
                let name = pair.name();
                self.copied = Some(match pair.light.id == pair.dark.id {
                    true => self.copies(&pair.light).0.1,
                    false => name.clone(),
                });
                self.pair = Some(pair);
                self.say(format!("Copied {name}. Paste it on another app."), false);
                return;
            }
            Act::Paste(id) => {
                if let Some(pair) = self.pair.clone() {
                    if id == self.item_of(self.hub.program()) {
                        self.preview = None;
                    }
                    self.wear(&id, pair);
                }
                return;
            }
            Act::History(app) => {
                self.page = Page::History;
                self.past_of = Some(app);
                return;
            }
            Act::Copy(text, what) => {
                self.copied = Some(text);
                self.say(what, false);
                return;
            }
            Act::Accept(ids, mode) => {
                let Some((change, text)) = self.accepting(&ids, mode) else {
                    return;
                };
                if !self.change(&change) {
                    return;
                }
                said = Some(text);
            }
            Act::Undo if self.unstage() => return,
            Act::Undo => {
                let Some(step) = self.undo.pop() else {
                    return;
                };
                if self.change(&Change::Back(step.board.clone())) {
                    self.now.places = step.places;
                    self.now.looks = step.looks;
                    self.history.take_back(step.step, self.pieces());
                    self.naming_look = None;
                    self.follow(&before.board);
                    for (id, pair) in step.dropped {
                        self.changes.pairs.entry(id).or_insert(pair);
                    }
                    self.find_places(&before.board);
                    self.settle(None);
                    self.toast = None;
                    self.show_waiting();
                } else {
                    self.undo.push(step);
                }
                return;
            }
            Act::OwnLook => {
                self.now.settings.wear(look::own(), look::own());
                let done = self.hub.sync(&mut self.now.settings);
                if !self.took(done) {
                    return;
                }
                let itself = self.hub.program().to_owned();
                self.changes.pairs.remove(&itself);
                said = Some("The hub is back in its own colors.".to_owned());
            }
            Act::Add(id) => {
                let Some(app) = keeper::known(id) else {
                    return;
                };
                let (app, name) = (id.to_owned(), app.name.to_owned());
                said = Some(format!(
                    "{name} is on the Board. It keeps its own theme until you give it one."
                ));
                if !self.change(&Change::Add { app, name }) {
                    return;
                }
            }
            Act::Remove(app) => {
                said = Some(match before.board.app(&app).map(|app| &app.wears) {
                    Some(Some(_)) => {
                        format!(
                            "{} is off the hub, in its own theme.",
                            name(&self.board, &app)
                        )
                    }
                    _ => format!("{} is off the hub.", name(&self.board, &app)),
                });
                if !self.change(&Change::Remove(app)) {
                    return;
                }
            }
            Act::Own(app) => {
                said = Some(format!(
                    "{} is back in its own theme.",
                    name(&self.board, &app)
                ));
                if !self.change(&Change::Own(app.clone())) {
                    return;
                }
                self.changes.pairs.remove(&app);
            }
            Act::LetGo(app, text) => {
                let item = self.item_of(&app);
                if !self.change(&Change::Own(app)) {
                    return;
                }
                if self.changes.picks.remove(&item).is_some() {
                    self.changes.pairs.remove(&item);
                }
                said = Some(text);
            }
            Act::Panel(app, pair) => {
                let item = self.item_of(&app);
                let is_it = |item: &str| item == self.item_of(self.hub.program());
                if is_it(&item) {
                    self.preview = None;
                }
                let news = Change::Wear(Pairs::from([(item.clone(), (*pair).clone())]));
                let done = self.change(&news);
                // Its group may have it on already, and then nobody told it.
                if self.keeper.panels.contains_key(&*app) {
                    self.keeper.again(&app);
                }
                self.keeper.panels.remove(&*app);
                if !done {
                    return;
                }
                let is_pick = self.changes.picks.remove(&item).is_some();
                let waited = self.changes.pairs.remove(&item).filter(|_| !is_pick);
                let app = name(&self.board, &app);
                said = Some(self.picked_said(&item, &pair, &app, waited.is_some()));
                if let Some(waited) = waited {
                    before.dropped = Pairs::from([(item, waited)]);
                }
            }
            Act::Move(item, at) => {
                self.now.places.insert(item.clone(), at);
                first = Some(item);
            }
            Act::Tidy => {
                let columns = self.columns.max(board::WIDE);
                let areas = places::rows(&self.items(), &self.now.places, columns);
                self.now.places = areas.into_iter().map(|(id, a)| (id, [a.x, a.y])).collect();
                said = Some("Tidied up.".to_owned());
            }
            Act::Name(group, name) => {
                if !self.change(&Change::Name { group, name }) {
                    return;
                }
            }
            Act::Group { app, with } => {
                let onto = self.item_of(&with);
                let what = Change::Group {
                    app: app.clone(),
                    with: with.clone(),
                };
                if !self.change(&what) {
                    return;
                }
                let group = self.item_of(&with);
                if let Some(place) = self.now.places.remove(&onto) {
                    self.now.places.insert(group.clone(), place);
                }
                if let Some(pair) = self.changes.pairs.remove(&onto) {
                    self.changes.pairs.insert(group.clone(), pair);
                }
                let app = name(&self.board, &app);
                said = Some(match before.board.group(&group) {
                    Some(_) => {
                        let joined = before.board.title(&group);
                        format!("{app} joined {joined}, and wears the same theme.")
                    }
                    None => format!("{} change theme together now.", self.board.title(&group)),
                });
                // Its name is there to type over.
                if before.board.group(&group).is_none() && before.board.group(&onto).is_none() {
                    self.naming = Some((group.clone(), self.board.title(&group)));
                }
                first = Some(group);
            }
            Act::Out { app, at } => {
                if !self.change(&Change::Out(app.clone())) {
                    return;
                }
                self.find_places(&before.board);
                if let Some(at) = at {
                    self.now.places.insert(app.clone(), at);
                }
                said = Some(format!(
                    "{} is on its own, and keeps its theme.",
                    name(&self.board, &app)
                ));
                first = Some(app);
            }
            Act::Split(group) => {
                let title = self.board.title(&group);
                if !self.change(&Change::Split(group)) {
                    return;
                }
                said = Some(format!("{title} is split up. Every app keeps its theme."));
            }
            Act::SaveLook => {
                self.save_look();
                said = Some("Saved this look.".to_owned());
            }
            Act::PutOnLook(i) => {
                let Some(dropped) = self.put_on_look(i) else {
                    return;
                };
                before.dropped = dropped;
                said = Some(self.put_on_said(i));
                let name = self.now.looks[i].name.clone();
                listed_as = Some((format!("Put on {name}"), format!("{name} was put on")));
            }
            Act::Flip(i) => {
                let Some(id) = self.flip(i) else {
                    return;
                };
                before.step = Step::Flip(id);
            }
            Act::UndoTo(i) => {
                let Some(count) = self.go(i + 1) else {
                    return;
                };
                self.forget(count);
                self.find_places(&before.board);
                self.settle(None);
                self.follow(&before.board);
                self.show_waiting();
                self.changes.steps.clear();
                self.toast = None;
                return;
            }
            Act::RedoTo(i) => {
                let Some(count) = self.go(i) else {
                    return;
                };
                before.step = Step::Rows(count);
            }
            Act::Redo => {
                if let Some(i) = self.history.next() {
                    self.act(ctx, Act::RedoTo(i));
                }
                return;
            }
            Act::NameLook(i, name) => {
                let name = name.trim();
                if let Some(look) = self.now.looks.get_mut(i).filter(|_| !name.is_empty()) {
                    name.clone_into(&mut look.name);
                }
            }
            Act::DeleteLook(i) => {
                if i < self.now.looks.len() {
                    let gone = self.now.looks.remove(i);
                    said = Some(format!("Deleted {}.", gone.name));
                }
            }
        }
        self.find_places(&before.board);
        self.settle(first.as_deref());
        self.follow(&before.board);
        self.show_waiting();
        if self.list(Who::Hub, listed_as) {
            before.step = Step::Rows(1);
        }
        let as_it_was = before.board == self.board
            && before.places == self.now.places
            && before.looks == self.now.looks
            && before.dropped.is_empty();
        if as_it_was {
            return;
        }
        self.undo.push(before);
        self.changes.steps.clear();
        // An older note's Undo would now undo this instead.
        self.toast = None;
        if let Some(text) = said {
            self.say(text, true);
        }
    }

    fn sidebar(&mut self, ui: &mut Ui, look: &Look) {
        let width = ui.available_width();
        let tab = |ui: &mut Ui, at: Rect, page: Page, name: &str, now: Page| {
            let response = ui.interact(at, ui.scope_id().with(name), Sense::click());
            let label = || WidgetInfo::selected(Role::Tab, true, now == page, name);
            response.widget_info(label);
            let painter = ui.painter();
            if now == page || response.hovered() {
                let fill = if now == page { look.plate } else { look.board };
                painter.rect_filled(at, 10, fill);
            }
            let (icon, behind) = (
                at.center() - vec2(0.0, 9.0),
                if now == page { look.plate } else { look.rail },
            );
            let color = if now == page { look.ink } else { look.quiet };
            match page {
                Page::Board => look::board_icon(painter, icon, color),
                Page::Themes => look::themes_icon(painter, icon, color),
                Page::Apps => look::apps_icon(painter, icon, color),
                Page::Looks => look::looks_icon(painter, icon, color),
                Page::History => look::history_icon(painter, icon, color),
                Page::Settings => look::settings_icon(painter, icon, color, behind),
                Page::Account => {}
            }
            let text = look::line(ui, name, 12.0, true, color, width);
            look::write_middle(painter, at.center() + vec2(0.0, 14.0), text);
            if response.has_focus() {
                look::focus(painter, at.shrink(4.0), look);
            }
            response.clicked()
        };
        let whole = ui.max_rect();
        let place = |y: f32| Rect::from_min_size(pos2(whole.left(), y), vec2(width, 54.0));
        // Closer together in a low window, above the switch.
        let step = ((whole.height() - 162.0) / 5.0).min(58.0);
        let nth = |n: f32| {
            let at = place(whole.top() + n * step);
            at.with_max_y(at.top() + step.min(54.0))
        };
        if tab(ui, nth(0.0), Page::Board, "Board", self.page) {
            self.page = Page::Board;
        }
        if tab(ui, nth(1.0), Page::Themes, "Themes", self.page) {
            if self.page == Page::Themes {
                self.library.open = None;
            }
            self.page = Page::Themes;
            self.library.settled();
        }
        if tab(ui, nth(2.0), Page::Apps, "Apps", self.page) {
            logo::again(ui.ctx());
            self.find_apps();
            self.page = Page::Apps;
        }
        if tab(ui, nth(3.0), Page::Looks, "Looks", self.page) {
            self.page = Page::Looks;
        }
        if tab(ui, nth(4.0), Page::History, "History", self.page) {
            self.page = Page::History;
            self.past_of = None;
        }
        if tab(
            ui,
            place(whole.bottom() - 106.0),
            Page::Settings,
            "Settings",
            self.page,
        ) {
            self.page = Page::Settings;
        }
        self.picture(ui, look, pos2(whole.center().x, whole.bottom() - 22.0));
        let middle = pos2(whole.center().x, whole.bottom() - 136.0);
        if self.switch(ui, look, middle).clicked() {
            self.now.settings.mode = match look.appearance {
                Appearance::Dark => Mode::Light,
                Appearance::Light => Mode::Dark,
            };
        }
    }

    /// Light or dark, for the hub only.
    fn switch(&self, ui: &Ui, look: &Look, middle: Pos2) -> Response {
        let at = Rect::from_center_size(middle, vec2(52.0, 28.0));
        // A theme with one mode is previewed in that.
        let stuck = self.preview.as_ref().filter(|t| waiting::only(t).is_some());
        let sense = match stuck {
            Some(_) => Sense::hover(),
            None => Sense::click(),
        };
        let response = ui.interact(at, ui.scope_id().with("switch"), sense);
        let dark = look.appearance == Appearance::Dark;
        response
            .widget_info(|| WidgetInfo::selected(Role::Switch, stuck.is_none(), dark, "Dark hub"));
        let mut painter = ui.painter().clone();
        if stuck.is_some() {
            painter.multiply_opacity(0.5);
        }
        let painter = &painter;
        let line = egui::Stroke::new(2.0, look.line);
        painter.rect(at, 14, look.rail, line, egui::StrokeKind::Inside);
        let way = ui.ctx().animate_bool_responsive(response.id, dark);
        let knob = pos2(
            egui::lerp(at.left() + 14.0..=at.right() - 14.0, way),
            middle.y,
        );
        painter.circle_filled(knob, 10.0, look.plate);
        if dark {
            look::moon(painter, knob, look.ink, look.plate);
        } else {
            look::sun(painter, knob, look.ink);
        }
        if response.has_focus() {
            look::focus(painter, at, look);
        }
        response.on_hover_text(match (stuck, dark) {
            (Some(theme), true) => format!("{} is dark only", theme.name),
            (Some(theme), false) => format!("{} is light only", theme.name),
            (None, true) => "Make the hub light".to_owned(),
            (None, false) => "Make the hub dark".to_owned(),
        })
    }

    fn settings(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        let mut act = None;
        let words = |ui: &mut Ui, text: &str, size: f32, bold: bool, color| {
            let text = egui::RichText::new(text).size(size).color(color);
            ui.label(text.variation(b"wght", if bold { 650.0 } else { 450.0 }));
        };
        Frame::new().inner_margin(Margin::symmetric(24, 18)).show(ui, |ui| {
            ui.set_max_width(620.0);
            words(ui, "Settings", 22.0, true, look.ink);
            ui.add_space(14.0);
            let card = Frame::new().fill(look.plate).corner_radius(12).inner_margin(16.0);
            card.show(ui, |ui| {
                ui.set_width(ui.available_width());
                words(ui, "Light or dark", 15.0, true, look.ink);
                words(ui, "Only for the hub. Each app chooses for itself.", 13.0, false, look.quiet);
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
 ui.spacing_mut().item_spacing.x = 18.0;
 let widgets = &mut ui.visuals_mut().widgets;
 widgets.inactive.bg_stroke.color = look.line;
 // The ring stays while the mouse is on it.
 for on in [&mut widgets.hovered, &mut widgets.active] {
     on.bg_stroke = egui::Stroke::new(1.0, look.quiet);
 }
                    for (mode, name) in [
                        (Mode::System, "Same as this computer"),
                        (Mode::Light, "Light"),
                        (Mode::Dark, "Dark"),
                    ] {
                        ui.radio_value(&mut self.now.settings.mode, mode, name);
                    }
                });
            });
            let itself = self.board.app(self.hub.program());
            let own = look::own().id;
            let changed = itself.and_then(|app| Some((app, app.wears.as_ref()?)));
            let changed = changed.filter(|(_, w)| w.light.id != own || w.dark.id != own);
            if let Some((app, wears)) = changed {
                ui.add_space(12.0);
                card.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    words(ui, "The hub's theme", 15.0, true, look.ink);
                    if app.group.is_some() {
                        let group = self.board.title(&self.item_of(self.hub.program()));
                        let text = &format!(
                            "The same as its group, {group}. To give it its own colors, take it out on the Board first."
                        );
                        words(ui, text, 13.0, false, look.quiet);
                        return;
                    }
                    words(ui, &wears.name(), 13.0, false, look.quiet);
                    ui.add_space(6.0);
                    if ui.button("Use the hub's own colors").clicked() {
                        act = Some(Act::OwnLook);
                    }
                });
            }
        });
        act
    }

    fn toast(&mut self, ctx: &Context, look: &Look) -> Option<Act> {
        if self
            .toast
            .as_ref()
            .is_some_and(|toast| toast.since.elapsed() > TOAST)
        {
            self.toast = None;
        }
        let (text, undo) = match (&self.problem, &self.toast) {
            (Some(problem), _) => (problem, false),
            (None, Some(toast)) => {
                ctx.request_repaint_after(TOAST);
                (&toast.text, toast.undo)
            }
            _ => return None,
        };
        let mut act = None;
        // Under menus, which can reach down here.
        let area = Area::new(egui::Id::unique("toast")).order(Order::Middle);
        area.anchor(
            Align2::CENTER_BOTTOM,
            vec2(42.0, -18.0 - self.changes.height),
        )
        .show(ctx, |ui| {
            let frame = Frame::new().fill(look.ink).corner_radius(11);
            frame.inner_margin(Margin::symmetric(15, 9)).show(ui, |ui| {
                ui.set_max_width((ctx.content_rect().width() - 130.0).min(520.0));
                ui.horizontal(|ui| {
                    let words = |text: &str| egui::RichText::new(text).color(look.board).size(14.0);
                    // Room for Undo beside it.
                    let most = ui.max_rect().width() - if undo { 50.0 } else { 0.0 };
                    let whole = look::line(ui, text, 14.0, false, look.board, f32::INFINITY);
                    let width = whole.size().x.min(most).ceil() + 2.0;
                    ui.scope(|ui| {
                        ui.set_max_width(width);
                        ui.add(egui::Label::new(words(text)).wrap());
                    });
                    let button = egui::Button::new(words("Undo").underline().strong()).frame(false);
                    if undo && ui.add(button).clicked() {
                        act = Some(Act::Undo);
                    }
                });
            });
        });
        act
    }

    /// New colors come over a moment.
    fn fade(&mut self, ctx: &Context, new: Look) -> Look {
        let id = egui::Id::unique("colors");
        let (mut from, mut to, mut count) = self.looks.unwrap_or((new, new, 0));
        let mut left = count as f32 - look::glide(ctx, id, count as f32);
        if to != new {
            (from, to, count) = (to.toward(from, left), new, count + 1);
            left = count as f32 - look::glide(ctx, id, count as f32);
        }
        self.looks = Some((from, to, count));
        to.toward(from, left.clamp(0.0, 1.0))
    }

    /// Takes in what happened elsewhere, also while the window can't be seen.
    fn notice(&mut self, ctx: &Context) {
        self.hear();
        self.keep_in_step(ctx);
        for (id, error) in self.keeper.hear() {
            let name = keeper::known(id).map_or(id, |app| app.name);
            self.say(format!("Couldn't change {name}. {error}"), false);
        }
        if let Some(soon) = self.keeper.look() {
            ctx.request_repaint_after(soon);
        }
        self.keeper.watch(ctx);
        while let Some(act) = self.hear_panels() {
            self.act(ctx, act);
        }
        if let Some(act) = self.hear_picks() {
            self.act(ctx, act);
        }
        if self.keeper.is_busy() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        self.keep();
    }

    fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let apps = self.shown.apps.iter();
        let apps = apps.map(|app| (&*app.program, &*app.name));
        logo::know(&ctx, &self.system, self.hub.program(), apps);
        let outfit = self.outfit();
        if self.dressed.as_ref() != Some(&outfit) {
            apply(&ctx, &outfit);
            self.dressed = Some(outfit.clone());
        }
        let system_is_dark = ctx.system_theme() != Some(egui::Theme::Light);
        let look = self.fade(&ctx, Look::new(&outfit, system_is_dark));
        let mut act = None;
        self.naming
            .take_if(|(id, _)| self.board.group(id).is_none());
        // A name nobody typed in yet is no reason not to undo.
        let is_typing = self.naming.as_ref();
        let is_typing = is_typing.is_some_and(|(id, text)| *text != self.board.title(id));
        if !is_typing && self.naming_look.is_none() {
            let back = Modifiers::COMMAND | Modifiers::SHIFT;
            // The one with fewer keys would take both.
            if ctx.input_mut(|i| i.consume_key(back, Key::Z)) {
                act = Some(Act::Redo);
            } else if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
                act = Some(Act::Undo);
            }
        }
        Panel::left("sidebar")
            .resizable(false)
            .show_separator_line(false)
            .exact_size(84.0)
            .frame(
                Frame::new()
                    .fill(look.rail)
                    .inner_margin(Margin::symmetric(8, 12)),
            )
            .show(ui, |ui| self.sidebar(ui, &look));
        CentralPanel::default()
            .frame(Frame::new().fill(look.board))
            .show(ui, |ui| {
                let did = match self.page {
                    Page::Board => self.pinboard(ui, &look),
                    Page::Themes => self.themes(ui, &look),
                    Page::Apps => self.apps(ui, &look),
                    Page::Looks => self.looks(ui, &look),
                    Page::History => self.past(ui, &look),
                    Page::Settings => self.settings(ui, &look),
                    Page::Account => self.account(ui, &look),
                };
                act = act.take().or(did);
            });
        let did = self.dock(&ctx, &look);
        let act = act.or(did).or(self.toast(&ctx, &look));
        if let Some(act) = act {
            self.act(&ctx, act);
            if let Some(text) = self.copied.take() {
                ctx.copy_text(text);
            }
            ctx.request_repaint();
        }
        self.keep();
    }
}

impl eframe::App for Window {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.notice(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.show(ui);
    }
}

#[cfg(test)]
mod tests;
