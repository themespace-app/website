//! The History tab: what changed on the Board, and undoing it.
use std::{fs, path::PathBuf, sync::Arc, time::Duration};

use eframe::egui::{
    self, Color32, Galley, Id, Pos2, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use themespace::{
    Appearance, Error,
    hub::{Change, Pair, Piece},
};

use super::{
    Act, Look, Window,
    apps::{heading, spoken, wrapped},
    board::draw_badge,
    keeper::known,
    look::{self, Key, Sign, line, write},
};
use crate::system::{self, System};

const SIDE: f32 = 24.0;
const MOST: usize = 50;
const ONE: &str = "Undo this change";
const TO: &str = "Undo to here";
const REDO_ONE: &str = "Redo this change";
const REDO_TO: &str = "Redo to here";
const NONE_ABOVE: &str = "Nothing above it to undo";
const NONE_BELOW: &str = "Nothing below it to redo";
const BELOW: &str = "Redo the one below it first";
const ALREADY: &str = "It's undone already";
const SINCE: &str = "Changed again since";
/// How many changes are shown. The rest are counted.
const SHOWN: usize = 3;
const LINE: f32 = 32.0;
/// The icon that says what kind of change it is, and where the text after it starts.
const MARK: f32 = 26.0;
const TEXT: f32 = MARK + 11.0;
/// An app's letter, and how far the next one is. There are three at most.
const BADGE: f32 = 20.0;
const STEP: f32 = 18.0;
const FACES: usize = 3;
const KEY: Vec2 = vec2(38.0, 33.0);
const TILE: Vec2 = vec2(30.0, 19.0);
/// The theme before, and an arrow to the one after.
const TILES: f32 = TILE.x * 2.0 + 26.0;

/// Where something was changed.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Who {
    Hub,
    App,
    /// Nobody knows where: the hub was closed.
    Closed,
}

#[derive(Serialize, Deserialize)]
pub struct Entry {
    /// In seconds since 1970.
    pub at: i64,
    who: Who,
    /// What it was, when that isn't plain from what changed: a look.
    #[serde(default)]
    lead: String,
    /// What changed, each to read by itself.
    said: Vec<String>,
    /// The whole Board, before it.
    before: Vec<Piece>,
    /// What it changed, and what that became, if it was undone by itself. The Boards
    /// since are then as if it never happened.
    #[serde(default)]
    off: Option<[Vec<Piece>; 2]>,
    /// Which one it is, for as long as the hub is open.
    #[serde(skip)]
    id: u64,
}

/// What something did in the history.
#[derive(Clone, Copy)]
pub enum Step {
    None,
    /// It went up this many.
    Rows(usize),
    /// It undid or redid one by itself.
    Flip(u64),
}

impl Entry {
    pub fn text(&self) -> String {
        self.said.join(". ")
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Kept {
    /// The Board when the hub last saw it.
    now: Option<Vec<Piece>>,
    /// The newest first.
    entries: Vec<Entry>,
    /// How many of the newest are undone. The Board is at the one after those.
    #[serde(default)]
    undone: usize,
    /// The Board after the newest, while that's undone.
    #[serde(default)]
    newest: Option<Vec<Piece>>,
}

pub struct History {
    file: PathBuf,
    kept: Kept,
    is_news: bool,
    /// Where the ring was last drawn.
    ring: usize,
}

impl History {
    pub fn open(system: &System) -> Self {
        let file = system.state.join("themespace/hub-history.json");
        let kept = match system::read(&file) {
            Ok(None) => Some(Kept::default()),
            Ok(Some(text)) => serde_json::from_str(&text).ok(),
            Err(_) => None,
        };
        let mut kept = kept.unwrap_or_else(|| {
            // Someone may still want what's in it.
            let _ = fs::rename(&file, file.with_extension("damaged.json"));
            Kept::default()
        });
        for (i, entry) in kept.entries.iter_mut().rev().enumerate() {
            entry.id = i as u64;
        }
        kept.undone = match kept.newest {
            Some(_) => kept.undone.min(kept.entries.len()),
            None => 0,
        };
        Self {
            file,
            kept,
            is_news: false,
            ring: usize::MAX,
        }
    }

    pub fn keep(&mut self) -> Result<(), Error> {
        if !std::mem::take(&mut self.is_news) {
            return Ok(());
        }
        let text = serde_json::to_string(&self.kept).expect("plain JSON");
        system::write(&self.file, &text)
    }

    /// After an undo of a step: how the Board is again.
    pub fn take_back(&mut self, step: Step, now: Vec<Piece>) {
        match step {
            Step::None => {
                self.kept.now = Some(now);
                self.is_news = true;
            }
            Step::Rows(count) => self.at(self.kept.undone + count, now),
            Step::Flip(id) => {
                if let Some(i) = self.kept.entries.iter().position(|entry| entry.id == id) {
                    self.flip(i);
                }
                self.kept.now = Some(now);
                self.is_news = true;
            }
        }
    }

    /// The Board is now as it was after an entry.
    fn at(&mut self, i: usize, now: Vec<Piece>) {
        let kept = &mut self.kept;
        let was = kept.now.replace(now);
        if kept.undone == 0 {
            kept.newest = was;
        }
        kept.undone = i.min(kept.entries.len());
        // One that's undone by itself changed nothing.
        while kept
            .entries
            .get(kept.undone)
            .is_some_and(|e| e.off.is_some())
        {
            kept.undone += 1;
        }
        if kept.undone == 0 {
            kept.newest = None;
        }
        self.is_news = true;
    }

    /// The one that was undone last.
    pub fn next(&self) -> Option<usize> {
        let undone = &self.kept.entries[..self.kept.undone];
        undone.iter().rposition(|entry| entry.off.is_none())
    }

    /// The Board after an entry, or at the start.
    fn after(&self, i: usize) -> &[Piece] {
        let board = match i.checked_sub(1) {
            Some(later) => Some(&self.kept.entries[later].before),
            None if self.kept.undone == 0 => self.kept.now.as_ref(),
            None => self.kept.newest.as_ref(),
        };
        board.map_or(&[], |board| board)
    }

    /// Whether an entry changed what this app wears, or who it's with.
    fn touches(&self, i: usize, app: &str) -> bool {
        self.changed(i)
            .iter()
            .any(|pieces| with(pieces, app).is_some())
    }

    /// What an app is called, also when it's gone.
    fn name_of(&self, app: &str) -> String {
        let boards = self.kept.entries.iter().map(|entry| &entry.before);
        let mut pieces = self.kept.now.iter().chain(boards).flatten();
        let found = pieces.find_map(|piece| piece.apps.iter().find(|(id, _)| id == app));
        found.map_or("This app".to_owned(), |(_, name)| name.clone())
    }

    /// What an entry changed, and what that became.
    fn changed(&self, i: usize) -> [Vec<Piece>; 2] {
        let entry = &self.kept.entries[i];
        entry.off.clone().unwrap_or_else(|| {
            let after = self.after(i);
            [without(&entry.before, after), without(after, &entry.before)]
        })
    }

    /// What to take off the Boards since an entry to undo or redo only that, and what
    /// to put there.
    fn swap(&self, i: usize) -> [Vec<Piece>; 2] {
        let [was, became] = self.changed(i);
        match self.kept.entries[i].off {
            None => [became, was],
            Some(_) => [was, became],
        }
    }

    /// Whether nothing since changed the same apps, also if that's undone.
    fn can_flip(&self, i: usize) -> bool {
        let [from, to] = self.swap(i);
        let later = self.kept.entries[..i].iter().map(|entry| &entry.before);
        let now = self.kept.now.iter().filter(|_| i >= self.kept.undone);
        let mut boards = later.chain(&self.kept.newest).chain(now);
        boards.all(|board| swapped(board, &from, &to).is_some())
    }

    /// Undoes or redoes an entry by itself, in every Board since.
    fn flip(&mut self, i: usize) {
        let [from, to] = self.swap(i);
        let changed = self.changed(i);
        let later = self.kept.entries[..i].iter_mut().map(|e| &mut e.before);
        for board in later.chain(&mut self.kept.newest) {
            if let Some(other) = swapped(board, &from, &to) {
                *board = other;
            }
        }
        let off = &mut self.kept.entries[i].off;
        *off = off.is_none().then_some(changed);
        self.is_news = true;
    }

    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.kept.entries.len()
    }

    /// How it says the Board is, and how it was after the entry it's at.
    #[cfg(test)]
    pub fn boards(&self) -> (&[Piece], &[Piece]) {
        let now = self.kept.now.as_deref().unwrap_or_default();
        (now, self.after(self.kept.undone))
    }

    #[cfg(test)]
    pub fn undone(&self) -> usize {
        self.kept.undone
    }

    /// The icons of each entry's changes.
    #[cfg(test)]
    pub fn signs(&self) -> Vec<Vec<Sign>> {
        let entries = self.kept.entries.iter().enumerate();
        let did = entries.map(|(i, entry)| differences(&entry.before, self.after(i)));
        did.map(|did| did.iter().map(|did| did.sign).collect())
            .collect()
    }

    #[cfg(test)]
    pub fn entries(&mut self) -> &mut Vec<Entry> {
        &mut self.kept.entries
    }
}

fn is_same(a: Option<&Pair>, b: Option<&Pair>) -> bool {
    let ids = |pair: &Pair| (pair.light.id.clone(), pair.dark.id.clone());
    a.map(ids) == b.map(ids)
}

fn with<'a>(pieces: &'a [Piece], program: &str) -> Option<&'a Piece> {
    let has = |piece: &&Piece| piece.apps.iter().any(|(app, _)| app == program);
    pieces.iter().find(has)
}

fn is_same_piece(a: &Piece, b: &Piece) -> bool {
    a.name == b.name && a.apps == b.apps && is_same(a.wears.as_ref(), b.wears.as_ref())
}

/// The pieces that aren't in the others just as they are.
fn without(pieces: &[Piece], others: &[Piece]) -> Vec<Piece> {
    let is_there = |piece: &&Piece| others.iter().any(|other| is_same_piece(piece, other));
    pieces.iter().filter(|p| !is_there(p)).cloned().collect()
}

/// A Board with some pieces in place of others, if those are on it.
fn swapped(board: &[Piece], from: &[Piece], to: &[Piece]) -> Option<Vec<Piece>> {
    let mut rest = without(board, from);
    let are_there = without(from, board).is_empty();
    let is_free = |(app, _): &(String, String)| with(&rest, app).is_none();
    if !are_there || !to.iter().flat_map(|piece| &piece.apps).all(is_free) {
        return None;
    }
    rest.extend_from_slice(to);
    Some(rest)
}

#[cfg(test)]
pub fn same_board(a: &[Piece], b: &[Piece]) -> bool {
    a.len() == b.len() && without(a, b).is_empty()
}

fn is_group(piece: &Piece) -> bool {
    piece.apps.len() > 1
}

/// `one` for a name, `many` for a list of apps.
fn verb<'a>(piece: &Piece, one: &'a str, many: &'a str) -> &'a str {
    match is_group(piece) && piece.name.is_empty() {
        true => many,
        false => one,
    }
}

/// One thing that's different.
struct Did<'a> {
    /// To read by itself.
    text: String,
    sign: Sign,
    who: Crowd<'a>,
    /// What happened to them. It's empty when that's only a theme.
    what: &'static str,
    /// What they joined, left or became.
    with: Option<Crowd<'a>>,
    app: &'a str,
    wears: Option<[Option<&'a Pair>; 2]>,
}

/// An app or a group, as it was then.
struct Crowd<'a> {
    title: String,
    apps: Vec<&'a str>,
    wears: Option<&'a Pair>,
}

impl<'a> Crowd<'a> {
    fn one(name: &'a str, piece: &'a Piece) -> Self {
        Self {
            title: name.to_owned(),
            apps: vec![name],
            wears: piece.wears.as_ref(),
        }
    }

    fn of(piece: &'a Piece) -> Self {
        Self {
            title: piece.title(),
            apps: piece.apps.iter().map(|(_, name)| &**name).collect(),
            wears: piece.wears.as_ref(),
        }
    }

    /// Only what it's called.
    fn named(title: &str) -> Self {
        Self {
            title: title.to_owned(),
            apps: Vec::new(),
            wears: None,
        }
    }
}

/// What's different. An app that came or went by itself isn't, and nor is a
/// theme that was only edited.
fn differences<'a>(before: &'a [Piece], after: &'a [Piece]) -> Vec<Did<'a>> {
    let mut all: Vec<Did> = Vec::new();
    let mut say = |app: &'a str, text: String, sign, who, what, with, wears| {
        if !all.iter().any(|did| did.text == text) {
            all.push(Did {
                text,
                sign,
                who,
                what,
                with,
                app,
                wears,
            });
        }
    };
    let apps = |pieces: &'a [Piece]| {
        let within =
            |piece: &'a Piece| piece.apps.iter().map(move |(app, name)| (app, name, piece));
        pieces.iter().flat_map(within)
    };
    for (app, name, piece) in apps(after) {
        if with(before, app).is_none() && known(app).is_some() {
            let text = format!("{name} was added to the Board");
            say(
                app,
                text,
                Sign::Add,
                Crowd::one(name, piece),
                "added",
                None,
                None,
            );
        }
    }
    for (app, name, piece) in apps(before) {
        if with(after, app).is_none() && known(app).is_some() {
            let text = format!("{name} was taken off the hub");
            say(
                app,
                text,
                Sign::Remove,
                Crowd::one(name, piece),
                "taken off",
                None,
                None,
            );
        }
    }
    for piece in after {
        let app = &*piece.apps[0].0;
        let wears = |piece: &Piece| {
            let own = verb(piece, "got its own theme back", "got their own themes back");
            let to = |pair: &Pair| format!("changed to {}", pair.name());
            let how = piece.wears.as_ref().map_or(own.to_owned(), to);
            format!("{} {how}", piece.title())
        };
        if let [(_, name)] = &piece.apps[..] {
            let Some(was) = with(before, app) else {
                continue;
            };
            let others = was.apps.iter().filter(|(other, _)| other != app);
            let others: Vec<_> = others.filter_map(|(app, _)| with(after, app)).collect();
            if others.iter().any(|other| is_group(other)) {
                let text = format!("{name} left {}", was.title());
                let with = Some(Crowd::of(was));
                say(
                    app,
                    text,
                    Sign::Out,
                    Crowd::one(name, piece),
                    "left",
                    with,
                    None,
                );
            } else if !others.is_empty() {
                let text = format!("{} {} split up", was.title(), verb(was, "was", "were"));
                say(
                    app,
                    text,
                    Sign::Split,
                    Crowd::of(was),
                    "split up",
                    None,
                    None,
                );
            }
            let both = [was.wears.as_ref(), piece.wears.as_ref()];
            if !is_same(both[0], both[1]) {
                let sign = if both[1].is_some() {
                    Sign::Theme
                } else {
                    Sign::Back
                };
                say(
                    app,
                    wears(piece),
                    sign,
                    Crowd::of(piece),
                    "",
                    None,
                    Some(both),
                );
            }
            continue;
        }
        // The group it was, if it was one: the one most of its apps were in.
        let shared = |was: &&Piece| {
            let within = |(app, _): &&(String, String)| with(after, app) == Some(piece);
            was.apps.iter().filter(within).count()
        };
        let was = before.iter().filter(|was| is_group(was) && shared(was) > 0);
        let Some(was) = was.max_by_key(shared) else {
            if piece
                .apps
                .iter()
                .any(|(app, _)| with(before, app).is_some())
            {
                let unnamed = Piece {
                    name: String::new(),
                    ..piece.clone()
                };
                let names = unnamed.title();
                let text = match &*piece.name {
                    "" => format!("{names} were grouped"),
                    name => format!("{names} were grouped, as {name}"),
                };
                let who = Crowd {
                    title: names,
                    ..Crowd::of(piece)
                };
                say(app, text, Sign::Group, who, "grouped", None, None);
            }
            continue;
        };
        for (joined, name) in &piece.apps {
            if !was.apps.iter().any(|(before, _)| before == joined) {
                let text = format!("{name} joined {}", was.title());
                let with = Some(Crowd::of(was));
                say(
                    joined,
                    text,
                    Sign::In,
                    Crowd::one(name, piece),
                    "joined",
                    with,
                    None,
                );
            }
        }
        if was.name != piece.name {
            let title = was.title();
            let (text, what, with) = match &*piece.name {
                "" => (format!("{title} lost its name"), "lost its name", None),
                name => (
                    format!("{title} {} renamed {name}", verb(was, "was", "were")),
                    "renamed to",
                    Some(Crowd::named(name)),
                ),
            };
            say(app, text, Sign::Rename, Crowd::of(was), what, with, None);
        }
        let both = [was.wears.as_ref(), piece.wears.as_ref()];
        if !is_same(both[0], both[1]) {
            let sign = if both[1].is_some() {
                Sign::Theme
            } else {
                Sign::Back
            };
            say(
                app,
                wears(piece),
                sign,
                Crowd::of(piece),
                "",
                None,
                Some(both),
            );
        }
    }
    all
}

fn ago(seconds: i64) -> String {
    let many = |n: i64, what: &str| match n {
        1 => format!("1 {what} ago"),
        n => format!("{n} {what}s ago"),
    };
    match seconds {
        ..60 => "Just now".to_owned(),
        60..3600 => many(seconds / 60, "minute"),
        3600..86_400 => many(seconds / 3600, "hour"),
        _ => many(seconds / 86_400, "day"),
    }
}

fn when(entry: &Entry) -> String {
    let ago = ago(Timestamp::now().as_second() - entry.at);
    match entry.who {
        Who::Hub => ago,
        Who::App => format!("{ago}, in an app"),
        Who::Closed => "While the hub was closed".to_owned(),
    }
}

impl Window {
    /// The whole Board, as it's saved.
    pub(super) fn pieces(&self) -> Vec<Piece> {
        let ids = self.items();
        let pieces = ids.iter().filter_map(|(id, _)| self.board.piece(id));
        pieces.collect()
    }

    /// Lists what changed on the Board since the last time, if anything did.
    pub(super) fn list(&mut self, who: Who, said: Option<(String, String)>) -> bool {
        let now = self.pieces();
        let kept = &mut self.history.kept;
        if kept.now.as_ref() == Some(&now) {
            return false;
        }
        self.history.is_news = true;
        let Some(before) = kept.now.replace(now.clone()) else {
            return false;
        };
        let what = differences(&before, &now);
        let mut what: Vec<_> = what.into_iter().map(|did| did.text).collect();
        if what.is_empty() {
            return false;
        }
        if what.len() > 3 {
            let more = what.len() - 2;
            what.truncate(2);
            what.push(format!("{more} more changes"));
        }
        let (lead, said) = match said {
            Some((lead, said)) => (lead, vec![said]),
            None => (String::new(), what),
        };
        // It takes the place of what was undone.
        kept.entries.drain(..std::mem::take(&mut kept.undone));
        kept.newest = None;
        let id = kept.entries.iter().map(|entry| entry.id + 1).max();
        let entry = Entry {
            at: Timestamp::now().as_second(),
            who,
            lead,
            said,
            before,
            off: None,
            id: id.unwrap_or_default(),
        };
        kept.entries.insert(0, entry);
        kept.entries.truncate(MOST);
        true
    }

    /// Makes the Board as it was after an entry, or at the start. How many entries that
    /// went over, unless it couldn't.
    pub(super) fn go(&mut self, i: usize) -> Option<usize> {
        let kept = &self.history.kept;
        let was = kept.undone;
        if i < was && kept.entries[i].off.is_some() {
            if !self.history.can_flip(i) {
                return None;
            }
            self.history.flip(i);
        }
        let board = match i {
            0 => self.history.after(0).to_vec(),
            i => self.history.kept.entries[i - 1].before.clone(),
        };
        self.become_as(&board)?;
        self.history.at(i, self.pieces());
        Some(self.history.kept.undone.abs_diff(was))
    }

    /// Undoes or redoes one entry by itself. Which it was, unless it couldn't.
    pub(super) fn flip(&mut self, i: usize) -> Option<u64> {
        if !self.history.can_flip(i) {
            return None;
        }
        let [from, to] = self.history.swap(i);
        let board = swapped(self.history.kept.now.as_ref()?, &from, &to)?;
        self.become_as(&board)?;
        self.history.flip(i);
        self.history.kept.now = Some(self.pieces());
        Some(self.history.kept.entries[i].id)
    }

    /// Changes what's different on the Board. Only what the hub added comes or goes.
    fn become_as(&mut self, board: &[Piece]) -> Option<()> {
        let now = self.pieces();
        let apps = |pieces: &[Piece]| -> Vec<_> {
            let apps = pieces.iter().flat_map(|piece| piece.apps.clone());
            apps.filter(|(app, _)| known(app).is_some()).collect()
        };
        for (app, name) in apps(board) {
            if with(&now, &app).is_none() && !self.change(&Change::Add { app, name }) {
                return None;
            }
        }
        for (app, _) in apps(&now) {
            if with(board, &app).is_none() && !self.change(&Change::Remove(app)) {
                return None;
            }
        }
        let mut pieces = without(board, &self.pieces());
        // An app leaves a group before the rest are put back, so the group stays the same one.
        pieces.sort_by_key(|piece| piece.apps.len());
        for (id, pair) in self.put_on_pieces(&pieces)? {
            if self.is_item(&id) {
                self.changes.pairs.insert(id, pair);
            }
        }
        Some(())
    }

    /// Takes what the history undid out of what Undo would.
    pub(super) fn forget(&mut self, mut count: usize) {
        while count > 0 {
            match self.undo.last_mut().map(|before| &mut before.step) {
                Some(Step::None) => {}
                Some(Step::Rows(rows)) if *rows > count => {
                    *rows -= count;
                    return;
                }
                Some(Step::Rows(rows)) => count -= *rows,
                // The Boards from before it aren't in the history now.
                Some(Step::Flip(_)) => {
                    self.undo.clear();
                    return;
                }
                None => return,
            }
            self.undo.pop();
        }
    }

    pub(super) fn past(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        let mut act = None;
        // For how long ago each was.
        ui.ctx().request_repaint_after(Duration::from_secs(30));
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(18.0);
            let of = self.past_of.clone();
            match &of {
                None => heading(ui, "History", 22.0, look),
                Some(app) => {
                    let name = self.history.name_of(app);
                    let title = format!("{name}'s history");
                    let at = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 36.0));
                    heading(ui, &title, 22.0, look);
                    spoken(ui, at, "of", title);
                }
            }
            let count = self.history.kept.entries.len();
            let is_shown = |i: &usize| of.as_ref().is_none_or(|app| self.history.touches(*i, app));
            let rows: Vec<_> = (0..count).filter(is_shown).collect();
            if rows.is_empty() {
                let about = "Nothing yet. Theme and group changes show up here.";
                let quiet = &Look {
                    ink: look.quiet,
                    ..*look
                };
                let about = wrapped(ui, about, quiet, ui.available_width() - SIDE * 2.0);
                let corner = ui.cursor().min + vec2(SIDE, 4.0);
                let at = Rect::from_min_size(corner, about.size());
                spoken(ui, at, "none", about.text().to_owned());
                ui.painter().galley(corner, about, look.quiet);
            }
            ui.add_space(8.0);
            let mut faces = Vec::new();
            for i in rows {
                let (face, did) = ui.push_id(i, |ui| self.entry(ui, i, look)).inner;
                faces.push(face);
                act = act.take().or(did);
            }
            if count > 0 && of.is_none() {
                faces.push(self.start(ui, look));
                self.ring(ui, &faces, look);
            }
            // So a note over the end can be scrolled clear of it.
            ui.add_space(70.0 + self.changes.height);
        });
        act
    }

    /// Before all of it.
    fn start(&self, ui: &mut Ui, look: &Look) -> Rect {
        let size = vec2(ui.available_width(), 42.0);
        let row = ui.allocate_exact_size(size, Sense::hover()).0;
        let row = row.shrink2(vec2(SIDE, 0.0)).with_max_y(row.bottom() - 6.0);
        let is_here = self.history.kept.undone == self.history.kept.entries.len();
        let (color, text) = match is_here {
            true => (look.ink, "You are here: Start"),
            false => (look.quiet, "Start"),
        };
        spoken(ui, row, "start", text.to_owned());
        let text = line(ui, "Start", 14.0, true, color, row.width());
        write(ui.painter(), row.left_center() + vec2(14.0, 0.0), text);
        row
    }

    /// Around where the Board is. It goes from one to the next, over those between.
    fn ring(&mut self, ui: &mut Ui, faces: &[Rect], look: &Look) {
        let here = self.history.kept.undone;
        let id = Id::unique("history ring");
        let at = look::glide(ui.ctx(), id, here as f32).clamp(0.0, faces.len() as f32 - 1.0);
        let (above, below) = (faces[at.floor() as usize], faces[at.ceil() as usize]);
        let stroke = Stroke::new(2.5, look.accent);
        let around = above.lerp_towards(&below, at.fract());
        ui.painter()
            .rect_stroke(around, 12, stroke, StrokeKind::Inside);
        if std::mem::replace(&mut self.history.ring, here) != here {
            // Clear of a note over the end.
            let mut seen = faces[here].expand(24.0);
            seen.max.y += self.changes.height;
            ui.scroll_to_rect(seen, None);
        }
    }

    fn entry(&self, ui: &mut Ui, i: usize, look: &Look) -> (Rect, Option<Act>) {
        let entry = &self.history.kept.entries[i];
        let text = entry.text();
        let here = self.history.kept.undone;
        let is_undone = i < here || entry.off.is_some();
        // Below where the Board is, one can be undone or redone by itself.
        let is_below = i > here;
        let ctx = ui.ctx().clone();
        let glide = |what: &str, on: bool| {
            let id = Id::unique(("history", what, entry.id));
            look::glide(&ctx, id, f32::from(u8::from(on)))
        };
        let faded = glide("faded", is_undone);
        // Undoing down to here would also undo what isn't shown.
        let count = if self.past_of.is_some() { 1 } else { 2 };
        let keys = (KEY.x + 8.0) * count as f32;
        // The buttons are beside what changed, or beside when, under that.
        let narrow = ui.available_width() < 640.0;
        let inside = ui.available_width() - SIDE * 2.0 - 28.0;
        let when = when(entry);
        let quiet = &Look {
            ink: look.quiet,
            ..*look
        };
        let most = if narrow { inside - keys - 8.0 } else { 170.0 };
        let below = wrapped(ui, &when, quiet, most);
        let room = if narrow {
            inside
        } else {
            inside - keys - 16.0 - below.size().x
        };
        let (was, became) = match &entry.off {
            Some([was, became]) => (&was[..], &became[..]),
            None => (&entry.before[..], self.history.after(i)),
        };
        let mut did = differences(was, became);
        // Themes say the most, so they're the last to be only counted.
        did.sort_by_key(|did| did.wears.is_none());
        let (lines, tall) = lines(ui, entry, &did, room, look);
        let under = if narrow { KEY.y + 4.0 } else { 0.0 };
        let size = vec2(room, tall + under);
        let high = size.y + 20.0;
        let row = vec2(ui.available_width(), high + 9.0);
        let whole = ui.allocate_exact_size(row, Sense::hover()).0;
        let corner = whole.min + vec2(SIDE, 0.0);
        let face = Rect::from_min_size(corner, vec2(whole.width() - SIDE * 2.0, high));
        if !ui.is_rect_visible(whole) {
            return (face, None);
        }
        // What each button does, or why it can't.
        let is_stuck = (is_below || entry.off.is_some()) && !self.history.can_flip(i);
        let one = match () {
            () if is_stuck => Err((
                SINCE,
                if is_undone {
                    "Changed again since, so it can't be redone by itself"
                } else {
                    "Changed again since, so it can't be undone by itself"
                },
            )),
            () if i + 1 < here => Err((BELOW, BELOW)),
            () if i < here => Ok((REDO_ONE, REDO_ONE, Act::RedoTo(i))),
            () if i == here => Ok((ONE, ONE, Act::UndoTo(i))),
            () if is_undone => Ok((REDO_ONE, REDO_ONE, Act::Flip(i))),
            () => Ok((ONE, "Undo just this change", Act::Flip(i))),
        };
        let to = match () {
            () if i == here => Err((NONE_ABOVE, NONE_ABOVE)),
            () if i + 1 == here => Err((NONE_BELOW, NONE_BELOW)),
            () if is_below && is_undone => Err((ALREADY, ALREADY)),
            () if is_below => {
                let about = "Undo to here: this and everything above it";
                Ok((TO, about, Act::UndoTo(i)))
            }
            () if is_stuck => Err((SINCE, SINCE)),
            () => {
                let about = "Redo to here: this and everything below it";
                Ok((REDO_TO, about, Act::RedoTo(i)))
            }
        };
        let [can_one, can_to] = [glide("one", one.is_ok()), glide("to", to.is_ok())];
        look::raised(ui.painter(), face, 12.into(), look.plate, look.side);
        if look.appearance == Appearance::Light {
            let edge = Stroke::new(1.0, look.side);
            ui.painter().rect_stroke(face, 12, edge, StrokeKind::Inside);
        }

        let words = Rect::from_min_size(face.min + vec2(14.0, 8.5), size);
        let state = match () {
            () if i == here => "You are here: ",
            () if is_undone => "Undone: ",
            () => "",
        };
        spoken(ui, words, "entry", format!("{state}{text}. {when}"));
        let full = ui.opacity();
        ui.set_opacity(full * egui::lerp(1.0..=0.55, faded));
        let at = match narrow {
            true => words.left_bottom() - vec2(0.0, under / 2.0),
            false => {
                let left = face.right() - 14.0 - keys - below.size().x;
                pos2(left, face.center().y - 1.5)
            }
        };
        write(ui.painter(), at, below);
        let mut act = None;
        let is_look = !entry.lead.is_empty();
        for line in lines {
            act = self.line(ui, words.min, line, &did, is_look, look).or(act);
        }
        ui.set_opacity(full);

        // Both are always there, so nothing comes or goes. Just this one is the last.
        let middle = match narrow {
            true => words.bottom() - under / 2.0,
            false => face.center().y - 1.5,
        };
        let right = pos2(face.right() - 14.0 - KEY.x / 2.0, middle);
        let first = Rect::from_center_size(right, KEY);
        let second = first.translate(vec2(-KEY.x - 8.0, 0.0));
        // On a plate, a button is the color of the board.
        let on_plate = &Look {
            plate: look.board,
            ..*look
        };
        let gray = look.quiet.gamma_multiply(0.45);
        let both = [(first, one, can_one, 0.0), (second, to, can_to, 1.0)];
        for (at, does, can, more) in both.into_iter().take(count).rev() {
            let middle = at.center() - vec2(0.0, 1.5);
            let (what, about, does) = match does {
                Ok((what, about, does)) => (what, about, does),
                Err((what, why)) => {
                    let mut painter = ui.painter().clone();
                    painter.multiply_opacity(egui::lerp(0.4..=1.0, can));
                    painter.rect_filled(at, 9, look.side);
                    painter.rect_filled(at.with_max_y(at.bottom() - 3.0), 9, look.board);
                    let color = gray.lerp_to_gamma(look.ink, can);
                    look::undo_icon(ui.painter(), middle, color, faded, more);
                    let id = ui.scope_id().with(("why", at.left() as i32));
                    let response = ui.interact(at, id, Sense::hover());
                    let name = format!("{what}: {text}");
                    response.widget_info(|| WidgetInfo::labeled(Role::Button, false, &name));
                    response.on_hover_text(why);
                    continue;
                }
            };
            let full = ui.opacity();
            ui.set_opacity(full * egui::lerp(0.4..=1.0, can));
            let key = look::key(ui, at, "", &format!("{what}: {text}"), Key::Plain, on_plate);
            ui.set_opacity(full);
            let down = if key.is_pointer_button_down_on() {
                2.0
            } else {
                0.0
            };
            let color = gray.lerp_to_gamma(look.ink, can);
            look::undo_icon(ui.painter(), middle + vec2(0.0, down), color, faded, more);
            if key.on_hover_text(about).clicked() {
                act = Some(does);
            }
        }
        (face, act)
    }

    /// Clicking a change finds its app on the Board.
    fn line(
        &self,
        ui: &Ui,
        from: Pos2,
        line: Line,
        did: &[Did],
        is_look: bool,
        look: &Look,
    ) -> Option<Act> {
        let painter = ui.painter();
        let at = line.at.translate(from.to_vec2());
        let middle = at.top() + LINE / 2.0;
        let mark = |sign: Sign| {
            let color = match sign {
                Sign::Theme | Sign::Look | Sign::Back => look.accent,
                Sign::Group | Sign::In | Sign::Add => look.join,
                Sign::Out | Sign::Split | Sign::Remove => look.part,
                _ => look.quiet,
            };
            let at =
                Rect::from_center_size(pos2(at.left() + MARK / 2.0, middle), Vec2::splat(MARK));
            painter.rect_filled(at, 8, color.gamma_multiply(0.24));
            // Nearer the text, so it's clear in every theme.
            let color = color.lerp_to_gamma(look.ink, 0.2);
            look::sign(painter, at.center(), color, sign);
        };
        let start = at.left() + TEXT;
        let Some(first) = line.first else {
            mark(Sign::Look);
            write(painter, pos2(start, middle), line.who.text);
            return None;
        };
        let is_more = first == SHOWN;
        let shown = match is_more {
            true => &did[first..],
            false => &did[first..=first],
        };
        let app = shown[0].app;
        let can_show = !is_more && self.board.app(app).is_some();
        let sense = match can_show {
            true => Sense::click(),
            false => Sense::hover(),
        };
        let response = ui.interact(at, ui.scope_id().with(("line", first)), sense);
        let around = at.expand2(vec2(6.0, 0.0));
        if can_show && response.hovered() {
            painter.rect_filled(around, 7, look.ink.gamma_multiply(0.08));
        }
        if response.has_focus() {
            look::focus(painter, around, look);
        }
        // One icon is enough for the same kind again, and for all of a look.
        let is_same = first > 0 && did[first - 1].sign == shown[0].sign;
        if !is_more && !is_look && !is_same {
            mark(shown[0].sign);
        }
        line.who.show(ui, pos2(start, middle), look);
        if let Some((from, what)) = line.what {
            let mut from = at.min + from;
            let tile = |x: f32, wears| {
                let at = pos2(x, from.y - TILE.y / 2.0);
                look::worn(painter, Rect::from_min_size(at, TILE), wears, look);
            };
            if let Some([was, now]) = shown[0].wears {
                tile(from.x, was);
                look::arrow(painter, from + vec2(TILE.x + 13.0, 0.0), look.quiet);
                tile(from.x + TILE.x + 26.0, now);
                from.x += TILES + 8.0;
            }
            if let Some(verb) = what.verb {
                from.x += write(painter, from, verb) + 7.0;
            }
            what.who.show(ui, from, look);
        }
        let about = shown.iter().map(|did| match did.wears {
            Some([was, _]) => format!("{}, was {}", did.text, look::pair_name(was)),
            None => did.text.clone(),
        });
        let about = about.collect::<Vec<_>>().join("\n");
        response.widget_info(|| match can_show {
            true => WidgetInfo::labeled(Role::Button, true, format!("Show on the Board: {about}")),
            false => WidgetInfo::labeled(Role::Label, true, &about),
        });
        let clicked = response.clicked();
        response.on_hover_text(about);
        clicked.then(|| Act::Show(app.to_owned()))
    }
}

/// Someone in a line: their badges, and what they're called.
struct Named<'a> {
    faces: &'a [&'a str],
    wears: Option<&'a Pair>,
    text: Arc<Galley>,
}

impl<'a> Named<'a> {
    fn new(ui: &Ui, who: &'a Crowd<'a>, bold: bool, color: Color32, room: f32) -> Self {
        let faces = &who.apps[..who.apps.len().min(FACES)];
        let room = room - Self::badges(faces.len());
        Self {
            faces,
            wears: who.wears,
            text: line(ui, &who.title, 13.5, bold, color, room),
        }
    }

    fn text(text: Arc<Galley>) -> Self {
        Self {
            faces: &[],
            wears: None,
            text,
        }
    }

    /// How wide badges are, with what's between them and the text.
    fn badges(count: usize) -> f32 {
        match count {
            0 => 0.0,
            count => BADGE + (count - 1) as f32 * STEP + 7.0,
        }
    }

    fn wide(&self) -> f32 {
        Self::badges(self.faces.len()) + self.text.size().x
    }

    /// Where it ends.
    fn show(self, ui: &Ui, from: Pos2, look: &Look) -> f32 {
        let painter = ui.painter();
        let end = from.x + self.wide();
        // The first is on top.
        for (i, name) in self.faces.iter().enumerate().rev() {
            let corner = from + vec2(i as f32 * STEP, -BADGE / 2.0);
            let badge = Rect::from_min_size(corner, Vec2::splat(BADGE));
            painter.rect_filled(badge.expand(1.5), 7, look.plate);
            draw_badge(ui, painter, badge, name, self.wears, look);
        }
        let left = from.x + Self::badges(self.faces.len());
        write(painter, pos2(left, from.y), self.text);
        end
    }
}

/// What happened to someone.
struct What<'a> {
    verb: Option<Arc<Galley>>,
    /// Who with, or the theme they have now.
    who: Named<'a>,
}

impl What<'_> {
    fn wide(&self) -> f32 {
        let verb = self.verb.as_ref().map_or(0.0, |verb| verb.size().x + 7.0);
        verb + self.who.wide()
    }
}

/// One line of an entry, or two where there's little room.
struct Line<'a> {
    /// From where the entry starts.
    at: Rect,
    /// Which change it's for, or the first it counts. The title has none.
    first: Option<usize>,
    who: Named<'a>,
    /// What happened to them, and where that goes.
    what: Option<(Vec2, What<'a>)>,
}

/// What an entry shows, and how high that is.
fn lines<'a>(
    ui: &Ui,
    entry: &Entry,
    did: &'a [Did<'a>],
    room: f32,
    look: &Look,
) -> (Vec<Line<'a>>, f32) {
    let mut lines: Vec<Line> = Vec::new();
    let mut y = 0.0;
    let mut put = |first, who: Named<'a>, what: Option<(Vec2, What<'a>)>, wide: f32| {
        let is_two = what.as_ref().is_some_and(|(from, _)| from.y > LINE);
        let size = vec2(wide, if is_two { LINE * 2.0 - 4.0 } else { LINE });
        lines.push(Line {
            at: Rect::from_min_size(pos2(0.0, y), size),
            first,
            who,
            what,
        });
        y += size.y;
    };
    // The icon is before all of it.
    let room = room - TEXT;
    if !entry.lead.is_empty() {
        let lead = line(ui, &entry.lead, 14.5, true, look.ink, room);
        put(None, Named::text(lead), None, room + TEXT);
    }
    let shown = did.iter().take(SHOWN).map(|did| {
        let is_theme = did.wears.is_some();
        let before = if is_theme { TILES + 8.0 } else { 0.0 };
        let small = |text: &str, color, room| line(ui, text, 13.5, false, color, room);
        let what = match (did.wears, &did.with) {
            (Some([_, now]), _) => What {
                verb: None,
                who: Named::text(small(&look::pair_name(now), look.ink, room - before)),
            },
            (None, Some(with)) => {
                let verb = small(did.what, look.quiet, room);
                let left = room - verb.size().x - 7.0;
                What {
                    verb: Some(verb),
                    who: Named::new(ui, with, false, look.ink, left),
                }
            }
            (None, None) => What {
                verb: None,
                who: Named::text(small(did.what, look.quiet, room)),
            },
        };
        let who = Named::new(ui, &did.who, true, look.ink, room);
        (is_theme, before, who, what)
    });
    let shown: Vec<_> = shown.collect();
    let fits = |(_, before, who, what): &(bool, f32, Named, What)| {
        who.wide() + 14.0 + before + what.wide() <= room
    };
    // Themes are in line with each other, all beside the names or all under them.
    let all_fit = shown.iter().all(|line| !line.0 || fits(line));
    let names = shown.iter().filter(|line| line.0 && fits(line));
    let wide = names.map(|(_, _, who, _)| who.wide()).fold(0.0, f32::max);
    for (i, shown) in shown.into_iter().enumerate() {
        let is_beside = fits(&shown) && (all_fit || !shown.0);
        let (is_theme, before, who, what) = shown;
        let most = room - before - what.wide();
        let from = match (is_beside, is_theme) {
            (true, true) => vec2((wide + 14.0).min(most), LINE / 2.0),
            (true, false) => vec2(who.wide() + 7.0, LINE / 2.0),
            (false, _) => vec2(0.0, LINE * 1.5 - 4.0),
        };
        let end = TEXT + (from.x + before + what.wide()).max(who.wide());
        put(Some(i), who, Some((from + vec2(TEXT, 0.0), what)), end);
    }
    if did.len() > SHOWN {
        let more = format!("and {} more", did.len() - SHOWN);
        let more = line(ui, &more, 13.5, false, look.quiet, room);
        let wide = TEXT + more.size().x;
        put(Some(SHOWN), Named::text(more), None, wide);
    }
    (lines, y)
}
