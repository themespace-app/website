//! The History tab: what changed on the Board, and undoing it.
use std::{fs, path::PathBuf, sync::Arc, time::Duration};

use eframe::egui::{
    Galley, Pos2, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2,
    vec2,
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
const IN_APPS: &str = "Undo in Apps";
const SINCE: &str = "Changed again since";
/// How many changes have a pill. The rest are counted.
const PILLS: usize = 3;
const PILL: f32 = 32.0;
const KEY: Vec2 = vec2(38.0, 33.0);
const TILE: f32 = 32.0;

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
    /// What it was, when that isn't plain from what changed: a look's name, or going back.
    #[serde(default)]
    lead: String,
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
        let said = format!("{UNDID}{} changes", i + 1);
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

/// One thing that's different.
struct Did<'a> {
    /// To read by itself.
    text: String,
    /// The same on a pill, which shows any theme it now has too.
    short: String,
    app: &'a str,
    wears: Option<[Option<&'a Pair>; 2]>,
}

/// What's different. An app that came or went by itself isn't, and nor is a
/// theme that was only edited.
fn differences<'a>(before: &'a [Piece], after: &'a [Piece]) -> Vec<Did<'a>> {
    let mut all: Vec<Did> = Vec::new();
    let mut say = |app: &'a str, text: String, short: String, wears| {
        if !all.iter().any(|did| did.text == text) {
            all.push(Did {
                text,
                short,
                app,
                wears,
            });
        }
    };
    let apps = |pieces: &'a [Piece]| pieces.iter().flat_map(|piece| &piece.apps);
    for (app, name) in apps(after) {
        if with(before, app).is_none() && known(app).is_some() {
            let text = format!("{name} was added to the Board");
            say(app, text, format!("{name} added"), None);
        }
    }
    for (app, name) in apps(before) {
        if with(after, app).is_none() && known(app).is_some() {
            let text = format!("{name} was taken off the hub");
            say(app, text, format!("{name} taken off"), None);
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
                say(app, text.clone(), text, None);
            } else if !others.is_empty() {
                let title = was.title();
                let text = format!("{title} {} split up", verb(was, "was", "were"));
                say(app, text, format!("{title} split up"), None);
            }
            let both = [was.wears.as_ref(), piece.wears.as_ref()];
            if !is_same(both[0], both[1]) {
                say(app, wears(piece), piece.title(), Some(both));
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
                say(app, text, format!("{names} grouped"), None);
            }
            continue;
        };
        for (joined, name) in &piece.apps {
            if !was.apps.iter().any(|(before, _)| before == joined) {
                let text = format!("{name} joined {}", was.title());
                say(joined, text.clone(), text, None);
            }
        }
        if was.name != piece.name {
            let title = was.title();
            let [text, short] = match &*piece.name {
                "" => [0; 2].map(|_| format!("{title} lost its name")),
                name => [
                    format!("{title} {} renamed {name}", verb(was, "was", "were")),
                    format!("{title} renamed {name}"),
                ],
            };
            say(app, text, short, None);
        }
        let both = [was.wears.as_ref(), piece.wears.as_ref()];
        if !is_same(both[0], both[1]) {
            say(app, wears(piece), piece.title(), Some(both));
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
        Who::Closed => format!("Found {}, the hub was closed", lower(&ago)),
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
        let entry = Entry {
            at: Timestamp::now().as_second(),
            who,
            lead,
            said,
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
            if self.history.kept.entries.is_empty() {
                let about = "Nothing yet. Theme and group changes show up here.";
                let quiet = &Look {
                    ink: look.quiet,
                    ..*look
                };
                let about = wrapped(ui, about, quiet, ui.available_width() - SIDE * 2.0);
                let corner = ui.cursor().min + vec2(SIDE, 4.0);
                ui.painter().galley(corner, about, look.quiet);
            }
            ui.add_space(8.0);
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
            Some(IN_APPS)
        } else {
            Some(SINCE)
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
        let keys = KEY.x * if is_more { 2.0 } else { 1.0 } + 8.0;
        // The buttons are beside the pills, or beside when it was, under them.
        let narrow = ui.available_width() < 640.0;
        let inside = ui.available_width() - SIDE * 2.0 - 28.0;
        // With room for both, also when there's one, so rows wrap alike.
        let room = if narrow {
            inside
        } else {
            inside - KEY.x * 2.0 - 32.0
        };
        let mut did = differences(&entry.before, self.history.after(i));
        // Themes say the most, so they're the last to be only counted.
        did.sort_by_key(|did| did.wears.is_none());
        let (pills, tall) = pills(ui, entry, &did, room, look);
        let when = when(entry);
        let quiet = &Look {
            ink: look.quiet,
            ..*look
        };
        let below = wrapped(
            ui,
            &when,
            quiet,
            if narrow { room - keys - 8.0 } else { room },
        );
        let under = match narrow {
            true => below.size().y.max(KEY.y) + 4.0,
            false => below.size().y,
        };
        let size = vec2(room, tall + 6.0 + under);
        let high = size.y + 22.0;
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

        let words = Rect::from_min_size(face.min + vec2(14.0, 11.0), size);
        spoken(ui, words, "entry", format!("{text}. {when}"));
        write(
            ui.painter(),
            words.left_bottom() - vec2(0.0, under / 2.0),
            below,
        );
        let mut act = None;
        for pill in pills {
            act = self.pill(ui, words.min, pill, &did, look).or(act);
        }

        // Undoing just this one is always the last, so the same ones are in line.
        let middle = match narrow {
            true => words.bottom() - under / 2.0,
            false => face.center().y,
        };
        let right = pos2(face.right() - 14.0 - KEY.x / 2.0, middle);
        let first = Rect::from_center_size(right, KEY);
        let second = first.translate(vec2(-KEY.x - 8.0, 0.0));
        // On a plate, a button is the color of the board.
        let on_plate = &Look {
            plate: look.board,
            ..*look
        };
        let button = |at: Rect, what: &str, about: &str| {
            let name = format!("{what}: {text}");
            let key = look::key(ui, at, "", &name, Key::Plain, on_plate);
            let down = if key.is_pointer_button_down_on() {
                2.0
            } else {
                0.0
            };
            let middle = at.center() + vec2(0.0, down - 1.5);
            match what {
                IN_APPS => look::apps_icon(ui.painter(), middle, look.ink),
                _ => look::undo_icon(ui.painter(), middle, look.ink, what == TO),
            }
            key.on_hover_text(about).clicked()
        };
        match why {
            None => {
                if button(first, ONE, "Undo just this change") {
                    act = Some(Act::UndoOne(i));
                }
            }
            Some(IN_APPS) => {
                if button(first, IN_APPS, "Undo this in Apps") {
                    act = Some(Act::Apps);
                }
            }
            Some(why) => {
                let faint = look.quiet.gamma_multiply(0.45);
                look::undo_icon(ui.painter(), first.center() - vec2(0.0, 1.5), faint, false);
                let id = ui.scope_id().with("why");
                let response = ui.interact(first, id, Sense::hover());
                let name = format!("{why}: {text}");
                response.widget_info(|| WidgetInfo::labeled(Role::Button, false, &name));
                response.on_hover_text(format!("{why}, so it can't be undone by itself"));
            }
        }
        if is_more && button(second, TO, "Undo to here: this and everything above it") {
            act = Some(Act::UndoTo(i));
        }
        act
    }

    /// Clicking a change finds its app on the Board.
    fn pill(&self, ui: &Ui, from: Pos2, pill: Pill, did: &[Did], look: &Look) -> Option<Act> {
        let painter = ui.painter();
        let at = pill.at.translate(from.to_vec2());
        let middle = at.center().y;
        let Some(first) = pill.first else {
            write(painter, at.left_center(), pill.words);
            return None;
        };
        let is_more = first == PILLS;
        let shown = if is_more {
            &did[first..]
        } else {
            &did[first..=first]
        };
        let app = shown[0].app;
        let can_show = !is_more && self.board.app(app).is_some();
        let sense = if can_show {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(at, ui.scope_id().with(("pill", first)), sense);
        painter.rect_filled(at, 9, look.plate.lerp_to_gamma(look.ink, 0.07));
        if can_show && response.hovered() {
            painter.rect_filled(at, 9, look.ink.gamma_multiply(0.12));
        }
        if response.has_focus() {
            look::focus(painter, at.shrink(1.0), look);
        }
        let mut x = at.left() + 11.0;
        x += write(painter, pos2(x, middle), pill.words);
        if let (Some(theme), Some([_, now])) = (pill.theme, shown[0].wears) {
            let tile = Rect::from_min_size(pos2(x + 9.0, middle - 10.0), vec2(TILE, 20.0));
            look::worn(painter, tile, now, look);
            write(painter, pos2(tile.right() + 8.0, middle), theme);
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

/// Something in a row that wraps.
struct Pill {
    /// From where the row starts.
    at: Rect,
    /// Which change it's for, or the first it counts. None is plain words.
    first: Option<usize>,
    words: Arc<Galley>,
    theme: Option<Arc<Galley>>,
}

/// What an entry shows, and how high that is.
fn pills(ui: &Ui, entry: &Entry, did: &[Did], room: f32, look: &Look) -> (Vec<Pill>, f32) {
    let mut pills: Vec<Pill> = Vec::new();
    let mut next = Pos2::ZERO;
    let mut put = |first: Option<usize>, words: Arc<Galley>, theme: Option<Arc<Galley>>| {
        let around = if first.is_some() { 22.0 } else { 6.0 };
        let theme_wide = theme.as_ref().map_or(0.0, |t| TILE + 17.0 + t.size().x);
        let size = vec2(words.size().x + around + theme_wide, PILL);
        if next.x > 0.0 && next.x + size.x > room {
            next = pos2(0.0, next.y + PILL + 6.0);
        }
        let at = Rect::from_min_size(next, size);
        next.x += size.x + 6.0;
        pills.push(Pill {
            at,
            first,
            words,
            theme,
        });
    };
    if !entry.lead.is_empty() {
        put(
            None,
            line(ui, &entry.lead, 14.5, true, look.ink, room - 6.0),
            None,
        );
    }
    for (i, did) in did.iter().take(PILLS).enumerate() {
        let theme = did.wears.map(|[_, now]| {
            let most = (room - 22.0 - TILE - 17.0) / 2.0;
            line(ui, &look::pair_name(now), 13.5, false, look.quiet, most)
        });
        let theme_wide = theme.as_ref().map_or(0.0, |t| TILE + 17.0 + t.size().x);
        let words = line(
            ui,
            &did.short,
            13.5,
            true,
            look.ink,
            room - 22.0 - theme_wide,
        );
        put(Some(i), words, theme);
    }
    if did.len() > PILLS {
        let more = format!("+{}", did.len() - PILLS);
        put(
            Some(PILLS),
            line(ui, &more, 13.5, true, look.quiet, room),
            None,
        );
    }
    (pills, next.y + PILL)
}
