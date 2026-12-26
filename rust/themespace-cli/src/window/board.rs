//! The Board: apps are pieces on a pegboard, and a group is one plate.
use eframe::egui::{
    Button, Color32, Context, CornerRadius, FontSelection, Id, Key, LayerId, Order, Painter, Popup,
    PopupCloseBehavior, Pos2, Rect, RectAlign, Response, RichText, Role, ScrollArea, Sense,
    TextEdit, Ui, Vec2, WidgetInfo, WidgetText, pos2, text::TextWrapping, vec2,
};
use themespace::hub::{Board, BoardApp, Pair};

use super::{
    Act, Look, Window,
    look::{self, line, write, write_middle},
    places::{self, Area},
};

const PEG: f32 = 22.0;
/// The room one app takes.
const CELL: Vec2 = vec2(110.0, 132.0);
/// A board narrower than this has rows, not places.
pub const WIDE: i32 = 36;

/// What's being dragged, and where in it someone took hold.
#[derive(Clone)]
pub struct Drag {
    what: What,
    grab: Vec2,
}

#[derive(Clone, PartialEq)]
enum What {
    App(String),
    Group(String),
}

/// Goes to its new place over a moment. `from` puts it somewhere at once.
fn glide(ctx: &Context, id: Id, to: Pos2, from: Option<Pos2>) -> Pos2 {
    let takes = ctx.global_style().animation_time * 1.4;
    let along = |name: &str, to: f32, from: Option<f32>| {
        let id = id.with(name);
        if let Some(from) = from {
            ctx.animate_value_with_time(id, from, 0.0);
        }
        ctx.animate_value_with_time(id, to, takes)
    };
    pos2(
        along("x", to.x, from.map(|p| p.x)),
        along("y", to.y, from.map(|p| p.y)),
    )
}

/// The part of a plate the pieces are on, under the tab.
fn body(plate: Rect) -> Rect {
    Rect::from_min_max(plate.min + vec2(0.0, PEG), plate.max)
}

fn cell(plate: Rect, across: i32, i: usize) -> Rect {
    let (column, row) = (i as i32 % across, i as i32 / across);
    let at = vec2(PEG / 2.0, 0.0) + CELL * vec2(column as f32, row as f32);
    Rect::from_min_size(body(plate).min + at, CELL)
}

fn draw_plate(painter: &Painter, plate: Rect, tab: bool, hot: bool, look: &Look) {
    let mut corners = CornerRadius::same(14);
    if tab {
        corners.nw = 0;
    }
    let (fill, side) = match hot {
        true => (look.accent, look.accent_side),
        false => (look.plate, look.side),
    };
    look::raised(painter, body(plate), corners, fill, side);
}

fn draw_app(
    ui: &Ui,
    painter: &Painter,
    cell: Rect,
    app: &BoardApp,
    alone: bool,
    hot: bool,
    look: &Look,
) {
    let tile = Rect::from_min_size(cell.min + vec2(4.0, 9.0), vec2(102.0, 74.0));
    look::worn(painter, tile, app.wears.as_ref(), look);
    let [on_badge, fill] = look::face(app.wears.as_ref(), look.appearance, look);
    let badge = Rect::from_min_size(cell.min + vec2(4.0, 91.0), Vec2::splat(26.0));
    painter.rect_filled(badge, 8, fill);
    let letter = app
        .name
        .chars()
        .next()
        .unwrap_or(' ')
        .to_uppercase()
        .to_string();
    let letter = line(ui, &letter, 14.0, true, on_badge, 26.0);
    write_middle(painter, badge.center(), letter);

    let (ink, quiet) = match hot {
        true => (look.on_accent, look.on_accent),
        false => (look.ink, look.quiet),
    };
    let left = badge.right_center() + vec2(7.0, 0.0);
    let room = tile.right() + 2.0 - left.x;
    let name = line(ui, &app.name, 13.0, true, ink, room);
    let mut words = app.name.split_whitespace();
    let whole = words.all(|word| !line(ui, word, 13.0, true, ink, room).elided);
    if alone && !name.elided || !whole {
        if !alone {
            write(painter, left, name);
            return;
        }
        write(painter, left - vec2(0.0, 7.0), name);
        let pair = look::pair_name(app.wears.as_ref());
        write(
            painter,
            left + vec2(0.0, 8.0),
            line(ui, &pair, 11.5, false, quiet, room + 6.0),
        );
        return;
    }
    // Two lines hold most names whole.
    let text = RichText::new(&app.name)
        .size(13.0)
        .color(ink)
        .variation(b"wght", 650.0);
    let wrap = TextWrapping {
        max_width: room,
        max_rows: 2,
        ..TextWrapping::default()
    };
    let (style, valign) = (ui.style(), ui.text_valign());
    let text = WidgetText::from(text);
    let name = text.into_galley_impl(ui.ctx(), style, wrap, FontSelection::Default, valign);
    write(painter, left, name);
}

fn tab_name(wears: Option<&Pair>) -> String {
    wears.map_or("No shared theme yet".to_owned(), Pair::name)
}

/// The name on a group. Without one it's what it wears. How wide it is.
fn draw_tab(
    ui: &Ui,
    painter: &Painter,
    plate: Rect,
    board: &Board,
    id: &str,
    hot: bool,
    look: &Look,
) -> Rect {
    let Some(group) = board.group(id) else {
        return Rect::NOTHING;
    };
    let (ink, quiet, fill) = match hot {
        true => (look.on_accent, look.on_accent, look.accent),
        false => (look.ink, look.quiet, look.plate),
    };
    let room = plate.width() - 26.0;
    let name = (!group.name.is_empty()).then(|| line(ui, &group.name, 13.0, true, ink, room * 0.6));
    let used = name.as_ref().map_or(0.0, |name| name.size().x + 8.0);
    let wears = line(
        ui,
        &tab_name(group.wears.as_ref()),
        13.0,
        false,
        quiet,
        room - used,
    );
    let size = vec2(used + wears.size().x + 24.0, PEG + 2.0);
    let tab = Rect::from_min_size(plate.min, size);
    let corners = CornerRadius {
        nw: 10,
        ne: 10,
        sw: 0,
        se: 0,
    };
    painter.rect_filled(tab, corners, fill);
    let left = tab.left_center() + vec2(12.0, 0.0);
    if let Some(name) = name {
        write(painter, left, name);
    }
    write(painter, left + vec2(used, 0.0), wears);
    tab
}

/// What someone can do with something on the board. It opens on a click.
pub fn menu(response: &Response, title: &str, wears: &str, add: impl FnOnce(&mut Ui)) {
    if response.secondary_clicked() {
        Popup::toggle_id(&response.ctx, Popup::default_response_id(response));
    }
    Popup::menu(response)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        // Beside it, so it stays in sight.
        .align(RectAlign::RIGHT_START)
        .gap(6.0)
        .show(|ui| {
            ui.set_min_width(210.0);
            // egui stops at 400 otherwise, however tall the window is.
            ui.set_max_height(ui.ctx().content_rect().height() * 0.75);
            ui.label(RichText::new(title).variation(b"wght", 650.0));
            ui.label(RichText::new(wears).small().weak());
            ui.add_space(4.0);
            ScrollArea::vertical().show(ui, add);
        });
}

pub fn item(ui: &mut Ui, text: String) -> bool {
    let button = Button::new(&*text).frame_when_inactive(false);
    let size = [ui.available_width(), 28.0];
    // Text on the right, though empty, keeps its own on the left.
    let button = ui.add_sized(size, button.right_text(""));
    button.widget_info(|| WidgetInfo::labeled(Role::Button, true, &text));
    if button.clicked() {
        ui.close();
    }
    button.clicked()
}

impl Window {
    pub(super) fn pinboard(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        let mut act = None;
        let top = ui.max_rect();
        let (header, rest) = top.split_top_bottom_at_y(top.top() + 54.0);
        let mark = header.left_center() + vec2(30.0, 0.0);
        look::mark(ui.painter(), mark, look);
        let title = line(ui, "Hub", 19.0, true, look.ink, 200.0);
        write(ui.painter(), mark + vec2(26.0, 0.0), title);
        let tidy = Rect::from_min_size(header.right_top() + vec2(-98.0, 11.0), vec2(84.0, 32.0));
        if self.shown.apps.len() > 1 && ui.put(tidy, Button::new("Tidy up")).clicked() {
            act = Some(Act::Tidy);
        }
        let add = Rect::from_min_size(header.right_top() + vec2(-190.0, 11.0), vec2(84.0, 32.0));
        let add = match self.shown.apps.len() {
            0 | 1 => add.translate(vec2(92.0, 0.0)),
            _ => add,
        };
        if !self.found.is_empty() && ui.put(add, Button::new("Add apps")).clicked() {
            act = Some(Act::Apps);
        }
        let mut below = ui.new_child(eframe::egui::UiBuilder::new().max_rect(rest));
        let scroll = ScrollArea::vertical().auto_shrink(false);
        let did = scroll.show(&mut below, |ui| self.field(ui, look)).inner;
        act.or(did)
    }

    fn field(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        let ctx = ui.ctx().clone();
        let mut act = None;
        let width = ui.available_width();
        let columns = (((width - 16.0) / PEG) as i32).max(6);
        self.columns = columns;
        let items = self.items();
        let wide = columns >= WIDE;
        if wide
            && items
                .iter()
                .any(|(id, _)| !self.now.places.contains_key(id))
        {
            self.settle(None);
        }
        let areas = match wide {
            true => places::settle(&items, &self.now.places, None, columns),
            false => places::rows(&items, &self.now.places, columns),
        };
        let lowest = areas.values().map(|a| a.y + a.h + 2).max().unwrap_or(0);
        let height = (lowest as f32 * PEG + self.changes.height).max(ui.available_height());
        let (whole, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let field = whole.min + vec2((width - columns as f32 * PEG) / 2.0, 0.0);
        self.holes(ui, whole, field, look);

        let pointer = ctx.input(|i| i.pointer.latest_pos());
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.drag = None;
        }
        let at = |area: &Area| field + vec2(area.x as f32, area.y as f32) * PEG;
        let rect =
            |area: &Area| Rect::from_min_size(at(area), vec2(area.w as f32, area.h as f32) * PEG);
        // Where it would go: an app it would join, or a place.
        let mut onto = None;
        let mut slot = None;
        if let (Some(drag), Some(pointer)) = (&self.drag, pointer) {
            let home = match &drag.what {
                What::App(app) => self.item_of(app),
                What::Group(id) => id.clone(),
            };
            let under = areas.iter().find(|(_, area)| rect(area).contains(pointer));
            let moves_app = matches!(drag.what, What::App(_));
            match under {
                Some((id, _)) if *id != home && moves_app => onto = Some(id.clone()),
                Some((id, _)) if *id == home && moves_app && self.shown.group(id).is_some() => {}
                _ if wide => {
                    let apps = if moves_app {
                        1
                    } else {
                        self.shown.members(&home).count()
                    };
                    let (w, h) = places::size(apps, columns);
                    let peg = (pointer - drag.grab - field) / PEG;
                    let x = (peg.x.round() as i32).clamp(0, columns - w);
                    slot = Some(Area {
                        x,
                        y: (peg.y.round() as i32).max(0),
                        w,
                        h,
                    });
                }
                // In rows, it can still come out of its group.
                _ => {}
            }
            // Near an edge, there's more that way.
            let clip = ui.clip_rect();
            let edge = (clip.top() + 40.0 - pointer.y).max(0.0)
                - (pointer.y - clip.bottom() + 40.0).max(0.0);
            if edge != 0.0 {
                ui.scroll_with_delta(vec2(0.0, edge * 0.2));
                ctx.request_repaint();
            }
        }
        if let Some(slot) = &slot {
            let area = rect(slot);
            look::dashed(ui.painter(), body(area), look.quiet);
        }

        for (id, area) in &areas {
            let glided = glide(&ctx, Id::unique(id), at(area) - field.to_vec2(), None);
            let plate = Rect::from_min_size(glided + field.to_vec2(), rect(area).size());
            let hot = onto.as_ref() == Some(id);
            let did = self.item(ui, id, plate, columns, hot, look);
            act = act.or(did);
        }
        if self.shown.apps.len() < 2 {
            self.empty(ui, whole, look);
        }
        if let (Some(drag), Some(pointer)) = (&self.drag, pointer) {
            self.carried(ui, drag, pointer, columns, look);
        }
        let let_go = ctx.input(|i| i.pointer.any_released());
        if let_go && let (Some(drag), Some(pointer)) = (self.drag.take(), pointer) {
            let place = slot.map(|slot| [slot.x, slot.y]);
            let from = (pointer - drag.grab - field).to_pos2();
            act = match (drag.what, onto) {
                (What::App(app), Some(onto)) => {
                    let with = self
                        .shown
                        .members(&onto)
                        .next()
                        .map(|app| app.program.clone());
                    Some(Act::Group {
                        app,
                        with: with.unwrap_or(onto),
                    })
                }
                (What::App(app), None) => {
                    let grouped = self.shown.app(&app).is_some_and(|app| app.group.is_some());
                    let outside = !areas.values().any(|area| rect(area).contains(pointer));
                    glide(&ctx, Id::unique(&app), from, Some(from));
                    match place {
                        Some(at) if grouped => Some(Act::Out { app, at: Some(at) }),
                        Some(at) => Some(Act::Move(app, at)),
                        None if grouped && outside => Some(Act::Out { app, at: None }),
                        None => None,
                    }
                }
                (What::Group(id), _) => {
                    glide(&ctx, Id::unique(&id), from, Some(from));
                    place.map(|at| Act::Move(id, at))
                }
            };
        }
        act
    }

    fn holes(&self, ui: &Ui, whole: Rect, field: Pos2, look: &Look) {
        let seen = ui.clip_rect().intersect(whole);
        let start = ((seen.min - field) / PEG).floor() * PEG + Vec2::splat(PEG / 2.0);
        let mut y = field.y + start.y;
        while y < seen.bottom() + PEG {
            let mut x = field.x + start.x;
            while x < seen.right() + PEG {
                ui.painter().circle_filled(pos2(x, y), 2.4, look.hole);
                x += PEG;
            }
            y += PEG;
        }
    }

    /// A group, or an app on its own.
    fn item(
        &mut self,
        ui: &mut Ui,
        id: &str,
        plate: Rect,
        columns: i32,
        hot: bool,
        look: &Look,
    ) -> Option<Act> {
        let mut act = None;
        let group = self.shown.group(id).is_some();
        let dragged = self.drag.as_ref().map(|drag| drag.what.clone());
        let faded = |ui: &Ui, what: &What| {
            let mut painter = ui.painter().clone();
            if dragged.as_ref() == Some(what) {
                painter.multiply_opacity(0.25);
            }
            painter
        };
        let own = if group {
            What::Group(id.to_owned())
        } else {
            What::App(id.to_owned())
        };
        let painter = faded(ui, &own);
        draw_plate(&painter, plate, group, hot, look);
        if group {
            act = self.tab(ui, &painter, id, plate, hot, look);
        }
        let apps: Vec<BoardApp> = match group {
            true => self.shown.members(id).cloned().collect(),
            false => self.shown.app(id).cloned().into_iter().collect(),
        };
        let across = places::across(apps.len(), columns);
        for (i, app) in apps.iter().enumerate() {
            let cell = cell(plate, across, i);
            let what = What::App(app.program.clone());
            let painter = if group && dragged.as_ref() != Some(&own) {
                faded(ui, &what)
            } else {
                painter.clone()
            };
            draw_app(ui, &painter, cell, app, !group, hot, look);
            if self.keeper.problems.contains_key(&*app.program) {
                look::flag(ui, &painter, cell.min + vec2(103.0, 12.0), look);
            }
            let reach = if group { cell } else { body(plate) };
            let sense = Sense::click_and_drag();
            let response = ui.interact(reach, ui.scope_id().with(("app", &app.program)), sense);
            let label = match group {
                true => format!("{}, in {}", app.name, self.shown.title(id)),
                false => format!("{}, on its own", app.name),
            };
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
            if self.finding.as_ref() == Some(&app.program) {
                self.finding = None;
                response.request_focus();
                response.scroll_to_me(None);
            }
            if response.has_focus() {
                look::focus(ui.painter(), reach.shrink(5.0), look);
            }
            if response.drag_started() {
                // Alone, it has the plate around it.
                let corner = cell.min - vec2(PEG / 2.0, PEG);
                self.take(ui, what, corner);
            }
            act = act.or(self.app_menu(&response, app, id));
            if !Popup::is_any_open(ui.ctx()) {
                let wears = look::pair_name(app.wears.as_ref());
                let how = match group {
                    true => "Drag it off to take it out of the group.",
                    false => "Drag it onto another app to group them.",
                };
                response.on_hover_text(format!("{}, in {wears}\n{how}", app.name));
            }
        }
        act
    }

    fn take(&mut self, ui: &Ui, what: What, corner: Pos2) {
        if let Some(from) = ui.input(|i| i.pointer.press_origin()) {
            self.naming = None;
            self.drag = Some(Drag {
                what,
                grab: from - corner,
            });
        }
    }

    fn tab(
        &mut self,
        ui: &mut Ui,
        painter: &Painter,
        id: &str,
        plate: Rect,
        hot: bool,
        look: &Look,
    ) -> Option<Act> {
        if self.naming.as_ref().is_some_and(|(naming, _)| naming == id) {
            return self.name(ui, id, plate, look);
        }
        let tab = draw_tab(ui, painter, plate, &self.shown, id, hot, look);
        let response = ui.interact(
            tab,
            ui.scope_id().with(("group", id)),
            Sense::click_and_drag(),
        );
        let title = self.shown.title(id);
        let label = format!("Group: {title}");
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
        if response.has_focus() {
            look::focus(ui.painter(), tab.shrink(2.0), look);
        }
        if response.drag_started() {
            self.take(ui, What::Group(id.to_owned()), plate.min);
        }
        let mut act = None;
        let wears = self
            .shown
            .group(id)
            .map_or(String::new(), |g| tab_name(g.wears.as_ref()));
        menu(&response, &title, &wears, |ui| {
            if item(ui, "Change theme…".to_owned()) {
                act = Some(Act::SetFor(id.to_owned()));
            }
            if item(ui, "Rename".to_owned()) {
                let name = self
                    .shown
                    .group(id)
                    .map_or(String::new(), |g| g.name.clone());
                self.naming = Some((id.to_owned(), name));
            }
            if item(ui, "Split up".to_owned()) {
                act = Some(Act::Split(id.to_owned()));
            }
            act = act.take().or(self.nudge(ui, id));
        });
        act
    }

    fn name(&mut self, ui: &mut Ui, id: &str, plate: Rect, look: &Look) -> Option<Act> {
        let (_, text) = self.naming.as_mut()?;
        let at = Rect::from_min_size(plate.min, vec2(190.0, 26.0));
        ui.painter().rect_filled(at, 8, look.plate);
        let edit = TextEdit::singleline(text)
            .id(Id::unique(("naming", id)))
            .hint_text("Name this group")
            .char_limit(40);
        let response = ui.put(at, edit);
        response.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Group name"));
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            self.naming = None;
            return None;
        }
        if response.lost_focus() {
            let (id, name) = self.naming.take()?;
            return Some(Act::Name(id, name));
        }
        if !response.has_focus() {
            response.request_focus();
        }
        None
    }

    fn app_menu(&self, response: &Response, app: &BoardApp, id: &str) -> Option<Act> {
        let mut act = None;
        menu(
            response,
            &app.name,
            &look::pair_name(app.wears.as_ref()),
            |ui| {
                if let Some(problem) = self.keeper.problems.get(&*app.program) {
                    ui.label(RichText::new(format!("Couldn't be changed. {problem}")).small());
                    if item(ui, "Try again".to_owned()) {
                        act = Some(Act::Again(app.program.clone()));
                    }
                }
                if item(ui, "Change theme…".to_owned()) {
                    act = Some(Act::SetFor(id.to_owned()));
                }
                if app.group.is_some() {
                    if item(ui, "Take out of its group".to_owned()) {
                        act = Some(Act::Out {
                            app: app.program.clone(),
                            at: None,
                        });
                    }
                } else {
                    act = act.take().or(self.nudge(ui, id));
                }
                if app.by_hub {
                    if app.wears.is_some() && item(ui, "Use its own theme".to_owned()) {
                        act = Some(Act::Own(app.program.clone()));
                    }
                    if item(ui, "Take off the hub".to_owned()) {
                        act = Some(Act::Remove(app.program.clone()));
                    }
                }
                let others = self.items().into_iter().filter(|(other, _)| other != id);
                let mut others: Vec<_> = others
                    .filter_map(|(other, _)| {
                        let with = match self.shown.group(&other) {
                            Some(_) => self.shown.members(&other).next()?,
                            None => self.shown.app(&other)?,
                        };
                        let title = match self.shown.group(&other) {
                            Some(_) => self.shown.title(&other),
                            None => with.name.clone(),
                        };
                        Some((title, with.program.clone(), with.wears.is_some()))
                    })
                    .collect();
                others.sort_by_key(|(title, ..)| title.to_lowercase());
                // One without a theme has none to give, so it takes this one's.
                let (giving, taking): (Vec<_>, Vec<_>) = others
                    .into_iter()
                    .partition(|(.., wears)| *wears && app.wears.is_some());
                for (label, others) in [
                    ("Group with, and wear the theme of", giving),
                    ("Group with", taking),
                ] {
                    if !others.is_empty() {
                        ui.add_space(6.0);
                        ui.label(RichText::new(label).small().weak());
                    }
                    for (title, with, _) in others {
                        if item(ui, title) {
                            act = Some(Act::Group {
                                app: app.program.clone(),
                                with,
                            });
                        }
                    }
                }
            },
        );
        act
    }

    /// Moving something without dragging it.
    fn nudge(&self, ui: &mut Ui, id: &str) -> Option<Act> {
        if self.columns < WIDE {
            return None;
        }
        let [x, y] = *self.now.places.get(id)?;
        let apps = self.items().into_iter().find(|(item, _)| item == id)?.1;
        let last = (self.columns - places::size(apps, self.columns).0).max(0);
        let mut act = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Move").weak());
            for (text, name, by) in [
                ("←", "Move left", [-1, 0]),
                ("→", "Move right", [1, 0]),
                ("↑", "Move up", [0, -1]),
                ("↓", "Move down", [0, 1]),
            ] {
                let to = [(x + by[0]).clamp(0, last), (y + by[1]).max(0)];
                // At the edge there's nowhere to go.
                let can = to != [x, y];
                let button = ui.add_enabled(can, Button::new(text));
                button.widget_info(|| WidgetInfo::labeled(Role::Button, can, name));
                if button.clicked() {
                    act = Some(Act::Move(id.to_owned(), to));
                }
            }
        });
        act
    }

    fn carried(&self, ui: &Ui, drag: &Drag, pointer: Pos2, columns: i32, look: &Look) {
        let painter = ui
            .ctx()
            .layer_painter(LayerId::new(Order::Tooltip, Id::unique("carried")));
        let (id, apps, group): (_, Vec<&BoardApp>, _) = match &drag.what {
            What::App(app) => (app, self.shown.app(app).into_iter().collect(), false),
            What::Group(id) => (id, self.shown.members(id).collect(), true),
        };
        let (w, h) = places::size(apps.len(), columns);
        let plate = Rect::from_min_size(pointer - drag.grab, vec2(w as f32, h as f32) * PEG);
        let shade = Color32::from_black_alpha(50);
        painter.rect_filled(body(plate).translate(vec2(0.0, 12.0)), 16, shade);
        draw_plate(&painter, plate, group, false, look);
        if group {
            draw_tab(ui, &painter, plate, &self.shown, id, false, look);
        }
        let across = places::across(apps.len(), columns);
        for (i, app) in apps.into_iter().enumerate() {
            draw_app(
                ui,
                &painter,
                cell(plate, across, i),
                app,
                !group,
                false,
                look,
            );
        }
    }

    fn empty(&self, ui: &Ui, whole: Rect, look: &Look) {
        let middle = whole.center();
        let painter = ui.painter();
        look::outline(painter, middle - vec2(0.0, 90.0), look);
        let room = whole.width() - 40.0;
        let how: &[&str] = match room > 340.0 {
            true if !self.found.is_empty() => &[
                "Click Add apps, at the top, for the ones on this computer.",
                "Apps made with ThemeSpace appear once you turn on",
                "Share themes in their settings.",
            ],
            true => &[
                "In an app's own settings, open Other apps and",
                "turn on Share themes. The app then appears here.",
            ],
            false if !self.found.is_empty() => &[
                "Click Add apps, at the top. Apps made",
                "with ThemeSpace appear once you turn",
                "on Share themes in their settings.",
            ],
            false => &[
                "In an app's own settings, open",
                "Other apps and turn on Share",
                "themes. The app then appears here.",
            ],
        };
        let title = line(ui, "No other apps yet", 26.0, true, look.ink, room);
        let how = how.iter().enumerate().map(|(i, text)| {
            let text = line(ui, text, 14.5, false, look.ink, room);
            (text, 34.0 + i as f32 * 20.0)
        });
        let lines: Vec<_> = [(title, 0.0)].into_iter().chain(how).collect();
        let wide = lines
            .iter()
            .map(|(text, _)| text.size().x)
            .fold(0.0, f32::max);
        let back = Rect::from_center_size(middle + vec2(0.0, 30.0), vec2(wide + 28.0, 116.0));
        painter.rect_filled(back, 10, look.board);
        for (text, y) in lines {
            write_middle(painter, middle + vec2(0.0, y), text);
        }
    }
}
