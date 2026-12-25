//! The History tab: what changed on the Board, and undoing it.
use std::{fs, path::PathBuf, time::Duration};

use eframe::egui::{
    FontSelection, Pos2, Rect, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, TextWrapMode,
    Ui, WidgetInfo, WidgetText, pos2, vec2,
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use themespace::{
    Appearance, Error,
    hub::{Pair, Piece},
};

use super::{
    Act, Look, Window,
    apps::{heading, spoken, wrapped},
    keeper::known,
    look::{self, Key, line, write},
};
use crate::system::{self, System};

const SIDE: f32 = 24.0;
const MOST: usize = 50;
const UNDID: &str = "Undid ";
const PUT_BACK: &str = "Put back ";
const ONE: &str = "Undo this change";
const TO: &str = "Undo to here";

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
    /// What changed, each to read by itself.
    said: Vec<String>,
    /// The whole Board, before it.
    before: Vec<Piece>,
}

impl Entry {
    pub fn text(&self) -> String {
        self.said.join(". ")
    }

    /// What to say about undoing it. Undoing an undo puts back what that undid.
    fn undone(&self) -> String {
        let text = self.text();
        if let Some(what) = text.strip_prefix(UNDID) {
            return format!("{PUT_BACK}{what}");
        }
        if let Some(what) = text.strip_prefix(PUT_BACK) {
            return format!("{UNDID}{what}");
        }
        match &self.said[..] {
            [first, _, ..] => format!("{UNDID}“{first}” and more"),
            _ => format!("{UNDID}“{text}”"),
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Kept {
    /// The Board when the hub last saw it.
    now: Option<Vec<Piece>>,
    /// The newest first.
    entries: Vec<Entry>,
}

pub struct History {
    file: PathBuf,
    kept: Kept,
    is_news: bool,
}

impl History {
    pub fn open(system: &System) -> Self {
        let file = system.state.join("themespace/hub-history.json");
        let kept = match system::read(&file) {
            Ok(None) => Some(Kept::default()),
            Ok(Some(text)) => serde_json::from_str(&text).ok(),
            Err(_) => None,
        };
        let kept = kept.unwrap_or_else(|| {
            // Someone may still want what's in it.
            let _ = fs::rename(&file, file.with_extension("damaged.json"));
            Kept::default()
        });
        Self {
            file,
            kept,
            is_news: false,
        }
    }

    pub fn keep(&mut self) -> Result<(), Error> {
        if !std::mem::take(&mut self.is_news) {
            return Ok(());
        }
        let text = serde_json::to_string(&self.kept).expect("plain JSON");
        system::write(&self.file, &text)
    }

    /// After an undo: how the Board is again, and without what was undone.
    pub fn take_back(&mut self, listed: bool, now: Vec<Piece>) {
        if listed && !self.kept.entries.is_empty() {
            self.kept.entries.remove(0);
        }
        self.kept.now = Some(now);
        self.is_news = true;
    }

    /// What to put back to undo one entry, and what to say about it.
    pub fn one(&self, i: usize) -> (Vec<Piece>, String) {
        let entry = &self.kept.entries[i];
        let mut pieces = without(&entry.before, self.after(i));
        // An app leaves a group before the rest are put back, so the group stays the same one.
        pieces.sort_by_key(|piece| piece.apps.len());
        (pieces, entry.undone())
    }

    /// The Board before an entry, and what to say about going there.
    pub fn to(&self, i: usize) -> (Vec<Piece>, String) {
        let entry = &self.kept.entries[i];
        let text = entry.text();
        let what = match text.starts_with(UNDID) || text.starts_with(PUT_BACK) {
            true => "an undo".to_owned(),
            false => format!("“{}”", entry.said[0]),
        };
        let said = format!("{UNDID}{what} and everything since");
        (entry.before.clone(), said)
    }

    /// The Board after an entry.
    fn after(&self, i: usize) -> &[Piece] {
        match i.checked_sub(1) {
            Some(later) => &self.kept.entries[later].before,
            None => self.kept.now.as_deref().unwrap_or_default(),
        }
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

/// What's different, to read. An app that came or went by itself isn't, and nor is a
/// theme that was only edited.
fn differences(before: &[Piece], after: &[Piece]) -> Vec<String> {
    let mut said: Vec<String> = Vec::new();
    let mut say = |text: String| {
        if !said.contains(&text) {
            said.push(text);
        }
    };
    let apps = |pieces: &[Piece]| -> Vec<(String, String)> {
        pieces.iter().flat_map(|p| p.apps.clone()).collect()
    };
    for (app, name) in apps(after) {
        if with(before, &app).is_none() && known(&app).is_some() {
            say(format!("{name} was added to the Board"));
        }
    }
    for (app, name) in apps(before) {
        if with(after, &app).is_none() && known(&app).is_some() {
            say(format!("{name} was taken off the hub"));
        }
    }
    for piece in after {
        let wears = |piece: &Piece| {
            let own = verb(piece, "got its own theme back", "got their own themes back");
            let to = |pair: &Pair| format!("changed to {}", pair.name());
            let how = piece.wears.as_ref().map_or(own.to_owned(), to);
            format!("{} {how}", piece.title())
        };
        if let [(app, name)] = &piece.apps[..] {
            let Some(was) = with(before, app) else {
                continue;
            };
            let others = was.apps.iter().filter(|(other, _)| other != app);
            let others: Vec<_> = others.filter_map(|(app, _)| with(after, app)).collect();
            if others.iter().any(|other| is_group(other)) {
                say(format!("{name} left {}", was.title()));
            } else if !others.is_empty() {
                say(format!(
                    "{} {} split up",
                    was.title(),
                    verb(was, "was", "were")
                ));
            }
            if !is_same(was.wears.as_ref(), piece.wears.as_ref()) {
                say(wears(piece));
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
                match &*piece.name {
                    "" => say(format!("{names} were grouped")),
                    name => say(format!("{names} were grouped, as {name}")),
                }
            }
            continue;
        };
        for (app, name) in &piece.apps {
            if !was.apps.iter().any(|(before, _)| before == app) {
                say(format!("{name} joined {}", was.title()));
            }
        }
        if was.name != piece.name {
            match &*piece.name {
                "" => say(format!("{} lost its name", was.name)),
                name => say(format!(
                    "{} {} renamed {name}",
                    was.title(),
                    verb(was, "was", "were")
                )),
            }
        }
        if !is_same(was.wears.as_ref(), piece.wears.as_ref()) {
            say(wears(piece));
        }
    }
    said
}

/// What each app that changed theme wore, and wears. Each is there once.
fn changed<'a>(before: &'a [Piece], after: &'a [Piece]) -> Vec<[Option<&'a Pair>; 2]> {
    let mut changed: Vec<[Option<&Pair>; 2]> = Vec::new();
    for piece in after {
        for (app, _) in &piece.apps {
            let Some(was) = with(before, app) else {
                continue;
            };
            let [was, now] = [was.wears.as_ref(), piece.wears.as_ref()];
            let is_there = |[a, b]: &[Option<&Pair>; 2]| is_same(*a, was) && is_same(*b, now);
            if !is_same(was, now) && !changed.iter().any(is_there) {
                changed.push([was, now]);
            }
        }
    }
    changed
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
        Who::Closed => format!("While the hub was closed, found {}", lower(&ago)),
    }
}

fn lower(text: &str) -> String {
    text.replacen('J', "j", 1)
}

impl Window {
    /// The whole Board, as it's saved.
    pub(super) fn pieces(&self) -> Vec<Piece> {
        let ids = self.items();
        let pieces = ids.iter().filter_map(|(id, _)| self.board.piece(id));
        pieces.collect()
    }

    /// Lists what changed on the Board since the last time, if anything did.
    pub(super) fn list(&mut self, who: Who, said: Option<String>) -> bool {
        let now = self.pieces();
        let kept = &mut self.history.kept;
        if kept.now.as_ref() == Some(&now) {
            return false;
        }
        self.history.is_news = true;
        let Some(before) = kept.now.replace(now.clone()) else {
            return false;
        };
        let mut what = differences(&before, &now);
        if what.is_empty() {
            return false;
        }
        if what.len() > 3 {
            let more = what.len() - 2;
            what.truncate(2);
            what.push(format!("{more} more changes"));
        }
        let entry = Entry {
            at: Timestamp::now().as_second(),
            who,
            said: said.map_or(what, |said| vec![said]),
            before,
        };
        kept.entries.insert(0, entry);
        kept.entries.truncate(MOST);
        true
    }

    pub(super) fn past(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        let mut act = None;
        // For how long ago each was.
        ui.ctx().request_repaint_after(Duration::from_secs(30));
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(18.0);
            heading(ui, "History", 22.0, look);
            let about = match self.history.kept.entries.is_empty() {
                true => {
                    "Nothing yet. When a theme or group changes, here or in an app, it's listed \
                     here, and you can undo it."
                }
                false => {
                    "“Undo this change” undoes just that one. “Undo to here” undoes it and \
                     everything above it."
                }
            };
            let quiet = &Look {
                ink: look.quiet,
                ..*look
            };
            let room = ui.available_width() - SIDE * 2.0;
            let about = wrapped(ui, about, quiet, room.min(640.0));
            let size = vec2(ui.available_width(), about.size().y + 20.0);
            let row = ui.allocate_exact_size(size, Sense::hover()).0;
            let corner = row.min + vec2(SIDE, 4.0);
            ui.painter().galley(corner, about, look.quiet);
            for i in 0..self.history.kept.entries.len() {
                let did = ui.push_id(i, |ui| self.entry(ui, i, look)).inner;
                act = act.take().or(did);
            }
            // So a note over the end can be scrolled clear of it.
            ui.add_space(70.0 + self.changes.height);
        });
        act
    }

    /// Why an entry can't be undone by itself, if it can't, and whether undoing to it
    /// would do something else.
    fn undoes(&self, i: usize) -> (Option<&'static str>, bool) {
        let before = &self.history.kept.entries[i].before;
        let after = self.history.after(i);
        let changed = without(before, after);
        let rest = without(before, &changed);
        let is_on = |pieces: &[Piece]| self.is_on(pieces, &self.board);
        // It never adds an app or takes one off.
        let moved = |a: &[Piece], b: &[Piece], is_here: bool| {
            let mut apps = a.iter().flat_map(|piece| &piece.apps);
            apps.any(|(app, _)| {
                known(app).is_some()
                    && with(b, app).is_none()
                    && self.board.app(app).is_some() == is_here
            })
        };
        let why = if !is_on(&changed) && is_on(&without(after, before)) {
            None
        } else if is_on(&changed) && (moved(after, before, true) || moved(before, after, false)) {
            Some("Undo it in Apps")
        } else {
            Some("Changed since")
        };
        let is_more = match why {
            None => !is_on(&rest),
            Some(_) => !is_on(before),
        };
        (why, is_more)
    }

    fn entry(&self, ui: &mut Ui, i: usize, look: &Look) -> Option<Act> {
        let entry = &self.history.kept.entries[i];
        let text = entry.text();
        let (why, is_more) = self.undoes(i);
        let [one, to] = [ONE, TO].map(|text| look::key_width(ui, text));
        let both = one + 8.0 + to;
        let narrow = ui.available_width() < 800.0;
        // The buttons and tiles are beside the words, or the buttons are under them, or
        // under each other too.
        let beside = if narrow { 0.0 } else { both + 210.0 };
        let stacked = is_more && ui.available_width() - SIDE * 2.0 - 32.0 < both;
        let room = ui.available_width() - SIDE * 2.0 - 32.0 - beside;
        // Words with no button beside them need less room than one.
        let is_low = narrow && why.is_some() && (stacked || !is_more);
        let tall = if is_low { 18.0 } else { 31.0 };
        let said = RichText::new(&text).size(14.5).color(look.ink);
        let said = WidgetText::from(said.variation(b"wght", 650.0)).into_galley(
            ui,
            Some(TextWrapMode::Wrap),
            room,
            FontSelection::Default,
        );
        let when = when(entry);
        let quiet = &Look {
            ink: look.quiet,
            ..*look
        };
        let below = wrapped(ui, &when, quiet, room);
        let size = vec2(room, said.size().y + 5.0 + below.size().y);
        let high = size.y
            + match (narrow, stacked) {
                (false, _) => 20.0,
                (true, false) => 29.0 + tall,
                (true, true) => 67.0 + tall,
            };
        let row = vec2(ui.available_width(), high + 11.0);
        let whole = ui.allocate_exact_size(row, Sense::hover()).0;
        if !ui.is_rect_visible(whole) {
            return None;
        }
        let corner = whole.min + vec2(SIDE, 0.0);
        let face = Rect::from_min_size(corner, vec2(whole.width() - SIDE * 2.0, high));
        look::raised(ui.painter(), face, 12.into(), look.plate, look.side);
        if look.appearance == Appearance::Light {
            let edge = Stroke::new(1.0, look.side);
            ui.painter().rect_stroke(face, 12, edge, StrokeKind::Inside);
        }

        let words = Rect::from_min_size(face.min + vec2(16.0, 10.0), size);
        spoken(ui, words, "entry", format!("{text}. {when}"));
        let under = words.left_bottom() - vec2(0.0, below.size().y);
        ui.painter().galley(words.min, said, look.ink);
        ui.painter().galley(under, below, look.quiet);

        // On the right, or under the words from the left.
        let middle = face.center().y;
        let (left, top) = match narrow {
            true => (words.left(), words.bottom() + 12.0),
            false => (face.right() - 14.0 - both, middle - 15.0),
        };
        if !narrow {
            self.entry_tiles(ui, pos2(left - 28.0, middle), i, look);
        }
        // With one of them, it's where the last would end.
        let shift = if narrow || is_more { 0.0 } else { to + 8.0 };
        let first = Rect::from_min_size(pos2(left + shift, top), vec2(one, tall));
        let second = match stacked {
            true => pos2(left, top + tall + 7.0),
            false => pos2(left + one + 8.0, top),
        };
        let second = Rect::from_min_size(second, vec2(to, 31.0));
        // On a plate, a button is the color of the board.
        let on_plate = &Look {
            plate: look.board,
            ..*look
        };
        let button = |at: Rect, what: &str, about: &str| {
            let name = format!("{what}: {text}");
            let key = look::key(ui, at, what, &name, Key::Plain, on_plate);
            key.on_hover_text(about).clicked()
        };
        let mut act = None;
        if let Some(why) = why {
            let shown = line(ui, why, 13.5, true, look.quiet, one);
            let x = match narrow {
                true => first.left(),
                false => first.right() - shown.size().x,
            };
            write(ui.painter(), pos2(x, first.center().y - 1.0), shown);
            spoken(ui, first, "why", format!("{why}: {text}"));
        } else if button(first, ONE, "Keeps everything above it") {
            act = Some(Act::UndoOne(i));
        }
        if is_more && button(second, TO, "Undoes this and everything above it") {
            act = Some(Act::UndoTo(i));
        }
        act
    }

    /// The first theme it changed, before and after, and how many more there are.
    fn entry_tiles(&self, ui: &Ui, right: Pos2, i: usize, look: &Look) {
        let entry = &self.history.kept.entries[i];
        let changed = changed(&entry.before, self.history.after(i));
        let Some([was, now]) = changed.first() else {
            return;
        };
        let painter = ui.painter();
        let tile = |x: f32, wears: Option<&Pair>| {
            let at = Rect::from_min_size(right + vec2(x, -16.0), vec2(52.0, 32.0));
            look::worn(painter, at, wears, look);
        };
        tile(-156.0, *was);
        look::arrow(painter, right - vec2(93.0, 0.0), look.quiet);
        tile(-82.0, *now);
        if changed.len() > 1 {
            let more = format!("+{}", changed.len() - 1);
            let more = line(ui, &more, 13.0, true, look.quiet, 24.0);
            write(painter, right - vec2(22.0, 0.0), more);
        }
        let all = changed.iter().map(|[was, now]| {
            let [was, now] = [was, now].map(|wears| look::pair_name(*wears));
            format!("{was} to {now}")
        });
        let all = all.collect::<Vec<_>>().join("\n");
        let area = Rect::from_min_max(right - vec2(156.0, 16.0), right + vec2(0.0, 16.0));
        let response = ui.interact(area, ui.scope_id().with("tiles"), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &all));
        response.on_hover_text(all);
    }
}
