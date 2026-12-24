//! The Looks tab: whole boards, kept to put on again.
use std::collections::BTreeSet;

use eframe::egui::{
    Id, Key as Press, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};
use serde::{Deserialize, Serialize};
use themespace::{
    Appearance, Theme,
    hub::{Board, Change, Pair, Piece},
};

use super::{
    Act, Look, Window,
    apps::{heading, spoken, wrapped},
    board::{item, menu},
    look::{self, Key, line, write},
    waiting::Pairs,
};

const SIDE: f32 = 24.0;
const GAP: f32 = 14.0;
const CARD: Vec2 = vec2(290.0, 181.0);
/// How big an app is in a picture. The first with room for all of them.
const TILES: [Vec2; 4] = [
    vec2(56.0, 40.0),
    vec2(43.0, 31.0),
    vec2(35.0, 25.0),
    vec2(27.0, 19.0),
];
/// Around a group's tiles, between those, and between groups.
const EDGE: f32 = 5.0;
const NEAR: f32 = 3.0;
const APART: f32 = 6.0;

/// The whole board, as it was once.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedLook {
    pub name: String,
    /// As they were on the Board from the top.
    pieces: Vec<Piece>,
}

impl Window {
    pub(super) fn save_look(&mut self) {
        let free = |n: &usize| {
            let name = format!("Look {n}");
            self.now.looks.iter().all(|look| look.name != name)
        };
        let name = format!("Look {}", (1..).find(free).expect("one is free"));
        let ids = self.in_order();
        let pieces = ids.iter().filter_map(|id| self.shown.piece(id)).collect();
        self.now.looks.insert(0, SavedLook { name, pieces });
    }

    /// Someone's own theme as it is now. One that's gone is as it was.
    fn as_now(&self, theme: &Theme) -> Theme {
        let mut own = self.now.settings.added().iter();
        let now = own.find(|added| added.theme.id == theme.id);
        now.map_or(theme, |added| &added.theme).clone()
    }

    pub(super) fn wears_now(&self, piece: &Piece) -> Option<Pair> {
        piece.wears.as_ref().map(|pair| Pair {
            light: self.as_now(&pair.light),
            dark: self.as_now(&pair.dark),
        })
    }

    /// Whether every app in it that's here is as it was, on this board.
    pub(super) fn is_on(&self, pieces: &[Piece], board: &Board) -> bool {
        pieces.iter().all(|piece| {
            let is_here = |(app, _): &&(String, String)| board.app(app).is_some();
            let here: Vec<_> = piece.apps.iter().filter(is_here).collect();
            let Some((first, _)) = here.first() else {
                return true;
            };
            let now = board.piece(&self.item_of(first));
            now.is_some_and(|now| {
                now.apps
                    .iter()
                    .map(|(app, _)| app)
                    .eq(here.iter().map(|(app, _)| app))
                    && (here.len() == 1 || now.name == piece.name)
                    && now.wears == self.wears_now(piece)
            })
        })
    }

    pub(super) fn put_on_look(&mut self, i: usize) -> Option<Pairs> {
        let pieces = self.now.looks.get(i)?.pieces.clone();
        self.put_on_pieces(&pieces)
    }

    /// Changes the whole board to how it was once. Gives back what waited for
    /// anything it changed, or nothing if it couldn't.
    pub(super) fn put_on_pieces(&mut self, pieces: &[Piece]) -> Option<Pairs> {
        let apps: Vec<_> = pieces.iter().flat_map(|piece| &piece.apps).collect();
        let pieces = pieces.iter().map(|piece| Piece {
            wears: self.wears_now(piece),
            ..piece.clone()
        });
        let change = Change::Arrange(pieces.collect());
        let before = self.board.clone();
        if !self.change(&change) {
            return None;
        }
        // A new group starts where one of its apps was.
        for app in &self.board.apps {
            let now = app.group.as_ref().unwrap_or(&app.program);
            let was = before.app(&app.program);
            let was = was.map(|was| was.group.as_ref().unwrap_or(&was.program));
            if !self.now.places.contains_key(now)
                && let Some(place) = was.and_then(|was| self.now.places.get(was)).copied()
            {
                self.now.places.insert(now.clone(), place);
            }
        }
        let changed: BTreeSet<_> = apps.iter().map(|(app, _)| self.item_of(app)).collect();
        let waited = std::mem::take(&mut self.changes.pairs);
        let items = self.items();
        let stays = |id: &String| !changed.contains(id) && items.iter().any(|(item, _)| item == id);
        let (still, dropped): (Pairs, Pairs) = waited.into_iter().partition(|(id, _)| stays(id));
        self.changes.pairs = still;
        if changed.contains(&self.item_of(self.hub.program())) {
            self.preview = None;
        }
        Some(dropped)
    }

    /// What to say about a look that was put on.
    pub(super) fn put_on_said(&self, i: usize) -> String {
        let look = &self.now.looks[i];
        let apps = look.pieces.iter().flat_map(|piece| &piece.apps);
        let gone: Vec<_> = apps
            .filter(|(program, _)| self.board.app(program).is_none())
            .collect();
        let put_on = format!("Put on {}.", look.name);
        match &gone[..] {
            [] => put_on,
            [(_, name)] => format!("{put_on} {name} isn't on the Board, so it was left out."),
            _ => format!(
                "{put_on} {} apps aren't on the Board, so they were left out.",
                gone.len()
            ),
        }
    }

    pub(super) fn looks(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        let mut act = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(18.0);
            let top = ui.cursor().top();
            heading(ui, "Looks", 22.0, look);
            let save = "Save this look";
            let wide = look::key_width(ui, save) + 8.0;
            let right = ui.max_rect().right() - SIDE;
            let at = Rect::from_min_size(pos2(right - wide, top + 2.0), vec2(wide, 33.0));
            if look::key(ui, at, save, save, Key::Accent, look).clicked() {
                act = Some(Act::SaveLook);
            }
            let about = "A look is the whole Board: every group and what it wears. \
                         Put one on to change everything at once.";
            let about = match self.now.looks.is_empty() {
                true => format!("{about} Save the one your apps have now to start."),
                false => about.to_owned(),
            };
            let quiet = &Look {
                ink: look.quiet,
                ..*look
            };
            let room = ui.available_width() - SIDE * 2.0;
            let about = wrapped(ui, &about, quiet, room.min(640.0));
            let size = vec2(ui.available_width(), about.size().y + 24.0);
            let row = ui.allocate_exact_size(size, Sense::hover()).0;
            let corner = row.min + vec2(SIDE, 4.0);
            ui.painter().galley(corner, about, look.quiet);
            act = act.take().or(self.look_cards(ui, look));
            // So a note over the end can be scrolled clear of it.
            ui.add_space(70.0 + self.changes.height);
        });
        act
    }

    fn look_cards(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        let mut act = None;
        let width = ui.available_width() - SIDE * 2.0;
        let columns = (((width + GAP) / (CARD.x + GAP)) as usize).max(1);
        let wide = (width + GAP) / columns as f32 - GAP;
        let rows = self.now.looks.len().div_ceil(columns) as f32;
        let whole = vec2(ui.available_width(), rows * (CARD.y + GAP));
        let area = ui.allocate_exact_size(whole, Sense::hover()).0;
        for i in 0..self.now.looks.len() {
            let (column, row) = ((i % columns) as f32, (i / columns) as f32);
            let at = vec2(SIDE + column * (wide + GAP), row * (CARD.y + GAP));
            let at = Rect::from_min_size(area.min + at, vec2(wide, CARD.y));
            let did = ui.push_id(i, |ui| self.look_card(ui, at, i, look)).inner;
            act = act.take().or(did);
        }
        act
    }

    fn look_card(&mut self, ui: &mut Ui, at: Rect, i: usize, look: &Look) -> Option<Act> {
        let mut act = None;
        let saved = &self.now.looks[i];
        let face = at.with_max_y(at.bottom() - 5.0);
        look::raised(ui.painter(), face, 12.into(), look.plate, look.side);
        if look.appearance == Appearance::Light {
            let edge = Stroke::new(1.0, look.side);
            ui.painter().rect_stroke(face, 12, edge, StrokeKind::Inside);
        }
        let picture = face.shrink(8.0).with_max_y(face.bottom() - 50.0);
        self.picture_of(ui, picture, saved, look);

        // On a card, a button is the color of the board.
        let on_card = &Look {
            plate: look.board,
            ..*look
        };
        let middle = face.bottom() - 25.0;
        let more = Rect::from_center_size(pos2(face.right() - 24.0, middle), vec2(30.0, 30.0));
        let name = format!("More for {}", saved.name);
        let more = look::icon_button(ui, more, &name, look.ink, look.plate, look, look::more_icon);
        let mut naming = None;
        menu(&more, &saved.name, "A saved look", |ui| {
            if item(ui, "Rename".to_owned()) {
                naming = Some((i, saved.name.clone()));
            }
            if item(ui, "Delete".to_owned()) {
                act = Some(Act::DeleteLook(i));
            }
        });
        // The button's place, so nothing moves.
        let wide = look::key_width(ui, "Put on");
        let put_on = pos2(more.rect.left() - 6.0 - wide, middle - 15.0);
        let put_on = Rect::from_min_size(put_on, vec2(wide, 31.0));
        let name = format!("Put on {}", saved.name);
        if self.is_on(&saved.pieces, &self.shown) {
            let on = line(ui, "On now", 13.5, true, look.quiet, wide);
            look::write_middle(ui.painter(), put_on.center() - vec2(0.0, 1.0), on);
            spoken(ui, put_on, "on", format!("{} is on now", saved.name));
        } else if look::key(ui, put_on, "Put on", &name, Key::Plain, on_card).clicked() {
            act = Some(Act::PutOnLook(i));
        }
        let words = Rect::from_min_max(
            pos2(face.left() + 14.0, middle - 14.0),
            pos2(put_on.left() - 10.0, middle + 14.0),
        );
        if self.naming_look.as_ref().is_some_and(|(n, _)| *n == i) {
            act = act.or(self.name_look(ui, words));
        } else {
            let name = line(ui, &saved.name, 14.5, true, look.ink, words.width());
            write(ui.painter(), words.left_center(), name);
        }
        if naming.is_some() {
            self.naming_look = naming;
        }
        act
    }

    fn name_look(&mut self, ui: &mut Ui, at: Rect) -> Option<Act> {
        let (_, text) = self.naming_look.as_mut()?;
        let edit = TextEdit::singleline(text)
            .id(Id::unique("naming a look"))
            .hint_text("Name this look")
            .char_limit(40);
        let response = ui.put(at, edit);
        response.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Look name"));
        if ui.input(|i| i.key_pressed(Press::Escape)) {
            self.naming_look = None;
            return None;
        }
        if response.lost_focus() {
            let (i, name) = self.naming_look.take()?;
            return Some(Act::NameLook(i, name));
        }
        if !response.has_focus() {
            response.request_focus();
        }
        None
    }

    /// A small board: a plate for each group, with a tile for each app.
    fn picture_of(&self, ui: &Ui, at: Rect, saved: &SavedLook, look: &Look) {
        let painter = ui.painter();
        painter.rect_filled(at, 8, look.board);
        let inner = at.shrink(9.0);
        let all = saved.pieces.len();
        let mut sizes = TILES
            .iter()
            .map(|tile| (*tile, plates(inner, *tile, &saved.pieces)));
        let fits = sizes.clone().find(|(_, plates)| plates.len() == all);
        let (tile, plates) = fits.or_else(|| sizes.next_back()).expect("there are sizes");
        let mut told = vec![saved.name.clone()];
        for (i, piece) in saved.pieces.iter().enumerate() {
            let wears = self.wears_now(piece);
            let name = look::pair_name(wears.as_ref());
            told.push(format!("{}: {name}", piece.title()));
            let Some(&(plate, tiles)) = plates.get(i) else {
                continue;
            };
            painter.rect_filled(plate, 8, look.plate);
            if look.appearance == Appearance::Light {
                let edge = Stroke::new(1.0, look.side);
                painter.rect_stroke(plate, 8, edge, StrokeKind::Inside);
            }
            for n in 0..tiles {
                let corner = plate.min + vec2(EDGE + n as f32 * (tile.x + NEAR), EDGE);
                let at = Rect::from_min_size(corner, tile);
                look::worn(painter, at, wears.as_ref(), look);
            }
        }
        if let Some((last, _)) = plates.last().filter(|_| plates.len() < all) {
            let more = format!("+{}", all - plates.len());
            let more = line(ui, &more, 13.0, true, look.quiet, MORE);
            write(painter, last.right_center() + vec2(8.0, 0.0), more);
        }
        let response = ui.interact(at, ui.scope_id().with("picture"), Sense::hover());
        let told = told.join("\n");
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &told));
        response.on_hover_text(told);
    }
}

/// Room to say how many more there are.
const MORE: f32 = 34.0;

/// Where each group goes, and how many tiles are in it, for as many as fit.
fn plates(inner: Rect, tile: Vec2, pieces: &[Piece]) -> Vec<(Rect, usize)> {
    let step = tile.x + NEAR;
    let most = ((inner.width() - MORE - EDGE * 2.0 + NEAR) / step) as usize;
    let high = tile.y + EDGE * 2.0;
    let mut plates = Vec::new();
    let mut corner = inner.min;
    for (i, piece) in pieces.iter().enumerate() {
        let tiles = piece.apps.len().min(most);
        let wide = tiles as f32 * step - NEAR + EDGE * 2.0;
        let is_last_line = corner.y + high * 2.0 + APART > inner.bottom();
        let room = match is_last_line && i + 1 < pieces.len() {
            true => inner.right() - MORE,
            false => inner.right(),
        };
        if corner.x > inner.left() && corner.x + wide > room {
            if is_last_line {
                break;
            }
            corner = pos2(inner.left(), corner.y + high + APART);
        }
        let plate = Rect::from_min_size(corner, vec2(wide, high));
        plates.push((plate, tiles));
        corner.x = plate.right() + APART;
    }
    // In the middle, from top to bottom.
    let spare = (inner.bottom() - corner.y - high) / 2.0;
    for (plate, _) in &mut plates {
        *plate = plate.translate(vec2(0.0, spare));
    }
    plates
}
