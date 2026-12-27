//! The Apps tab: what's on the Board, and what can be added to it.
use std::sync::Arc;

use eframe::egui::{
    FontSelection, Galley, Rect, Response, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind,
    TextWrapMode, Ui, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};
use themespace::{Appearance, hub::BoardApp};

use super::{
    Act, Look, Window,
    keeper::known,
    look::{self, Key, line, write},
    themes::letter,
};
use crate::{
    apps::{APPS, App},
    dconf,
    system::System,
};

const SIDE: f32 = 24.0;
const ROW: f32 = 62.0;
/// Where a row's words begin.
const INSET: f32 = 60.0;

/// A path as people write it.
fn short(system: &System, app: &App) -> String {
    let path = (app.file)(system);
    if dconf::is_one(system, &path) {
        return "GNOME's settings".to_owned();
    }
    match path.strip_prefix(&system.home) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

/// As much of a path as there's room for, from its end: that's what tells it apart.
fn ending(ui: &Ui, path: &str, room: f32, look: &Look) -> String {
    let fits = |text: &str| {
        let whole = line(ui, text, 13.0, false, look.quiet, f32::INFINITY);
        whole.size().x <= room
    };
    let mut shown = path.to_owned();
    let mut rest = path;
    while !fits(&shown)
        && let Some((_, end)) = rest.split_once('/')
    {
        rest = end;
        shown = format!("…/{rest}");
    }
    shown
}

impl Window {
    /// Looks for apps it could add.
    pub(super) fn find_apps(&mut self) {
        let here = |app: &&App| self.board.app(app.id).is_none() && (app.found)(&self.system);
        self.found = APPS
            .iter()
            .filter(here)
            .filter_map(|a| known(a.id))
            .collect();
    }

    pub(super) fn apps(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        let mut act = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(18.0);
            heading(ui, "Apps", 22.0, look);
            if !self.found.is_empty() {
                ui.add_space(10.0);
                heading(ui, "Found on this computer", 15.0, look);
                ui.add_space(4.0);
                // Two beside each other, when there's room.
                let columns = if ui.available_width() < 640.0 { 1 } else { 2 };
                for apps in self.found.chunks(columns) {
                    let size = vec2(ui.available_width(), ROW + 2.0);
                    let row = ui.allocate_exact_size(size, Sense::hover()).0;
                    let row = row.shrink2(vec2(SIDE, 0.0)).with_max_y(row.bottom() - 6.0);
                    let wide = (row.width() - 10.0 * (columns - 1) as f32) / columns as f32;
                    for (i, app) in apps.iter().enumerate() {
                        let corner = row.min + vec2((wide + 10.0) * i as f32, 0.0);
                        let at = Rect::from_min_size(corner, vec2(wide, row.height()));
                        act = act.take().or(self.to_add(ui, at, app, look));
                    }
                }
            }
            ui.add_space(10.0);
            let text = format!("On the Board, {}", self.shown.apps.len());
            heading(ui, &text, 15.0, look);
            ui.add_space(4.0);
            for app in self.shown.apps.clone() {
                act = act.take().or(self.on_board(ui, &app, look));
            }
            ui.add_space(6.0);
            let how = "An app with ThemeSpace built in appears here once you turn on Share themes \
                       under Other apps, in that app's own settings.";
            let how = wrapped(
                ui,
                how,
                look,
                (ui.available_width() - SIDE * 2.0).min(480.0),
            );
            let size = vec2(ui.available_width(), how.size().y);
            let row = ui.allocate_exact_size(size, Sense::hover()).0;
            ui.painter()
                .galley(row.min + vec2(SIDE, 0.0), how, look.ink);
            // So a note over the end can be scrolled clear of it.
            ui.add_space(70.0 + self.changes.height);
        });
        act
    }

    fn to_add(&self, ui: &mut Ui, row: Rect, app: &App, look: &Look) -> Option<Act> {
        on_plate(ui, row, look);
        let file = short(&self.system, app);
        let at = key_at(row, row.right() - 14.0, look::key_width(ui, "Add") + 8.0);
        let right = at.left() - 14.0;
        let about = match app.installs() {
            true => "+ 1 extension".to_owned(),
            false => ending(ui, &file, right - row.left() - INSET, look),
        };
        title(ui, row, [app.name, &about], None, right, look);
        // All of it, for someone who asks.
        let mut whole = format!("Changes its theme in {file}");
        for note in app.notes() {
            whole = format!("{}. {note}", whole.trim_end_matches('.'));
        }
        spoken(ui, row.with_max_x(at.left()), "about", whole.clone()).on_hover_text(whole);
        let name = format!("Add {}", app.name);
        let clicked = look::key(ui, at, "Add", &name, Key::Accent, look).clicked();
        clicked.then_some(Act::Add(app.id))
    }

    fn on_board(&mut self, ui: &mut Ui, app: &BoardApp, look: &Look) -> Option<Act> {
        let id = &app.program;
        let item = self.item_of(id);
        let open = self.opened.as_ref() == Some(id);
        let narrow = ui.available_width() < 640.0;
        let problem = self.keeper.problems.contains_key(&**id);
        let group = app.group.as_ref();
        let group = group.map(|group| format!("In {}", self.group_of(group, id)));
        let mut act = None;
        // What's under the row, first: it says how tall the plate is.
        let mut texts = Vec::new();
        let mut keys = Vec::new();
        let room = ui.available_width() - SIDE * 2.0 - INSET - 14.0;
        let mut extra = 0.0;
        if open {
            let group = group.clone().filter(|_| narrow);
            for text in group.into_iter().chain(self.details(app)) {
                let shown = wrapped(ui, &text, look, room);
                let y = extra;
                extra += shown.size().y + 4.0;
                texts.push((text, shown, y));
            }
            extra += 6.0;
            let (mut x, choices) = (0.0, self.choices(app, narrow, problem));
            for (text, kind, does) in choices {
                let wide = look::key_width(ui, text);
                if x > 0.0 && x + wide > room {
                    x = 0.0;
                    extra += 38.0;
                }
                keys.push((text, kind, does, vec2(x, extra), wide));
                x += wide + 8.0;
            }
            extra += 44.0;
        }
        let whole = plate(ui, ROW + extra, look);
        let row = whole.with_max_y(whole.top() + ROW - 8.0);
        // On a plate, a button is the color of the board.
        let on_plate = &Look {
            plate: look.board,
            ..*look
        };
        let details = look::key_width(ui, "Details");
        let mut right = row.right() - 14.0;
        let mut button = |ui: &mut Ui, wide: f32, text: &str, name: &str, kind| {
            let at = key_at(row, right, wide);
            right = at.left() - 10.0;
            look::key(ui, at, text, name, kind, on_plate).clicked()
        };
        let (text, kind) = match open {
            true => ("Less", Key::On),
            false => ("Details", Key::Plain),
        };
        if button(ui, details, text, &format!("{text} on {}", app.name), kind) {
            self.opened = (!open).then(|| id.clone());
        }
        if !narrow {
            let change = "Change theme…";
            let wide = look::key_width(ui, change);
            let name = format!("Change {}'s theme", app.name);
            if button(ui, wide, change, &name, Key::Plain) {
                act = Some(Act::SetFor(item));
            }
            let corner = pos2(right - 74.0, row.center().y - 20.0);
            let tile = Rect::from_min_size(corner, vec2(70.0, 40.0));
            look::worn(ui.painter(), tile, app.wears.as_ref(), look);
            right = tile.left() - 14.0;
        }
        let about = if self.keeper.changes(id) {
            "Changing its settings…".to_owned()
        } else if problem {
            "Couldn't be changed".to_owned()
        } else if self.keeper.is_behind(id) {
            let wears = look::pair_name(app.wears.as_ref());
            format!("{wears}. Not showing yet")
        } else {
            let wears = look::pair_name(app.wears.as_ref());
            match group {
                Some(group) if !narrow => format!("{wears}. {group}"),
                _ => wears,
            }
        };
        title(ui, row, [&app.name, &about], Some(app), right, look);
        let start = row.left_bottom() + vec2(INSET, 0.0);
        for (text, shown, y) in texts {
            let at = Rect::from_min_size(start + vec2(0.0, y), shown.size());
            spoken(ui, at, "details", text);
            ui.painter().galley(at.min, shown, look.ink);
        }
        for (text, kind, does, at, wide) in keys {
            let at = Rect::from_min_size(start + at, vec2(wide, 31.0));
            let name = format!("{text}: {}", app.name);
            if look::key(ui, at, text, &name, kind, on_plate).clicked() {
                act = Some(does);
            }
        }
        act
    }

    /// What someone can do with it, in its details.
    fn choices(
        &self,
        app: &BoardApp,
        narrow: bool,
        problem: bool,
    ) -> Vec<(&'static str, Key, Act)> {
        let id = || app.program.clone();
        let mut choices = Vec::new();
        if problem {
            choices.push(("Try again", Key::Accent, Act::Again(id())));
        }
        if narrow {
            let item = self.item_of(&app.program);
            choices.push(("Change theme…", Key::Plain, Act::SetFor(item)));
        }
        choices.push(("Show on Board", Key::Plain, Act::Show(id())));
        // Always there, so nothing moves when it's needed.
        if known(&app.program).is_some_and(App::can_restart) {
            let kind = match self.keeper.is_behind(&app.program) {
                true => Key::Accent,
                false => Key::Faint,
            };
            choices.push(("Restart", kind, Act::Restart(id())));
        }
        if app.by_hub {
            if app.wears.is_some() {
                choices.push(("Use its own theme", Key::Plain, Act::Own(id())));
            }
            choices.push(("Take off the hub", Key::Plain, Act::Remove(id())));
        }
        choices
    }

    /// What to call the group an app is in, to that app.
    fn group_of(&self, group: &str, program: &str) -> String {
        if self.is_one(group) {
            return self.title(group);
        }
        let others = self.board.members(group).filter(|a| a.program != program);
        let others: Vec<_> = others.map(|app| app.name.clone()).collect();
        match &others[..] {
            [one] => format!("a group with {one}"),
            [one, two] => format!("a group with {one} and {two}"),
            [one, rest @ ..] => format!("a group with {one} and {} more", rest.len()),
            [] => "a group".to_owned(),
        }
    }

    fn details(&self, app: &BoardApp) -> Vec<String> {
        if app.program == self.hub.program() {
            return vec!["This window. It's always on the Board.".to_owned()];
        }
        let Some(known) = known(&app.program).filter(|_| app.by_hub) else {
            return vec![
                "ThemeSpace is built in, so the hub changes no files.".to_owned(),
                "Turn off Share themes in its settings to take it off.".to_owned(),
            ];
        };
        let file = short(&self.system, known);
        let mut lines = Vec::new();
        let problem = self.keeper.problems.get(known.id);
        lines.extend(problem.cloned());
        lines.push(match (&app.wears, problem) {
            (Some(_), None) => format!("The hub changed its theme in {file}"),
            (Some(_), _) => format!("It still has the theme it had in {file}"),
            (None, _) => format!("Nothing is changed yet. A theme goes in {file}"),
        });
        lines.extend(known.notes().map(str::to_owned));
        lines
    }
}

fn title(
    ui: &Ui,
    row: Rect,
    [name, about]: [&str; 2],
    app: Option<&BoardApp>,
    right: f32,
    look: &Look,
) {
    let words = row.with_max_x(right);
    spoken(ui, words, name, format!("{name}. {about}"));
    let badge = pos2(row.left() + 32.0, row.center().y);
    let wears = app.and_then(|app| app.wears.as_ref());
    let colors = look::face(wears, look.appearance, look);
    letter(ui, ui.painter(), badge, 34.0, name, colors);
    let left = badge + vec2(28.0, 0.0);
    let room = right - left.x;
    let name = line(ui, name, 14.5, true, look.ink, room);
    write(ui.painter(), left - vec2(0.0, 9.0), name);
    let about = line(ui, about, 13.0, false, look.quiet, room);
    write(ui.painter(), left + vec2(0.0, 10.0), about);
}

pub fn wrapped(ui: &Ui, text: &str, look: &Look, width: f32) -> Arc<Galley> {
    let text = RichText::new(text).size(13.0).color(look.ink);
    let text = WidgetText::from(text.variation(b"wght", 450.0));
    text.into_galley(ui, Some(TextWrapMode::Wrap), width, FontSelection::Default)
}

/// Text that's drawn, for someone who hears it.
pub fn spoken(ui: &Ui, at: Rect, id: &str, text: String) -> Response {
    let id = ui.scope_id().with(("words", id, at.top() as i32));
    let response = ui.interact(at, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
    response
}

pub fn heading(ui: &mut Ui, text: &str, size: f32, look: &Look) {
    let row = ui
        .allocate_exact_size(vec2(ui.available_width(), size + 14.0), Sense::hover())
        .0;
    let text = line(ui, text, size, true, look.ink, row.width() - SIDE * 2.0);
    write(ui.painter(), row.left_center() + vec2(SIDE, 0.0), text);
}

/// One app's place, without the gap under it.
fn plate(ui: &mut Ui, height: f32, look: &Look) -> Rect {
    let size = vec2(ui.available_width(), height + 6.0);
    let row = ui.allocate_exact_size(size, Sense::hover()).0;
    let at = Rect::from_min_size(
        row.min + vec2(SIDE, 0.0),
        Vec2::new(row.width() - SIDE * 2.0, height - 4.0),
    );
    on_plate(ui, at, look);
    at
}

fn on_plate(ui: &Ui, at: Rect, look: &Look) {
    look::raised(ui.painter(), at, 12.into(), look.plate, look.side);
    if look.appearance == Appearance::Light {
        let edge = Stroke::new(1.0, look.side);
        ui.painter().rect_stroke(at, 12, edge, StrokeKind::Inside);
    }
}

fn key_at(row: Rect, right: f32, wide: f32) -> Rect {
    Rect::from_min_size(pos2(right - wide, row.center().y - 15.0), vec2(wide, 31.0))
}
