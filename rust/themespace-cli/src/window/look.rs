//! The hub's own look, made from whichever theme it wears.
use std::{f32::consts::FRAC_PI_4, sync::Arc};

use eframe::egui::{
    self, Color32, Context, CornerRadius, FontSelection, Galley, Id, Painter, Pos2, Rect, Response,
    RichText, Role, Sense, Shape, Stroke, StrokeKind, TextWrapMode, Ui, Vec2, WidgetInfo,
    WidgetText, pos2, vec2,
};
use themespace::{Appearance, Color, Settings, Theme, hub::Pair};
use themespace_egui::color32;

/// Until it's given a theme.
pub fn own() -> Theme {
    Theme::from_json(include_str!("hub.theme.json")).expect("a test reads it")
}

#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    pub appearance: Appearance,
    pub board: Color32,
    pub hole: Color32,
    pub plate: Color32,
    /// Under what stands on the board.
    pub side: Color32,
    pub rail: Color32,
    pub ink: Color32,
    pub quiet: Color32,
    pub line: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub accent_side: Color32,
    /// For what comes together, and what comes apart.
    pub join: Color32,
    pub part: Color32,
}

impl Look {
    pub fn new(settings: &Settings, system_is_dark: bool) -> Self {
        let wanted = settings.appearance(system_is_dark);
        let theme = settings.worn(wanted);
        let appearance = theme.nearest(wanted);
        let c = theme.colors(appearance).expect("a theme has the nearest");
        let dark = appearance == Appearance::Dark;
        let (black, white) = (Color::hex(0), Color::hex(0xff_ffff));
        let sunk = |much: f64| {
            let much = if dark { much } else { much * 0.3 };
            color32(c.background.mix(black, much))
        };
        let plate = match dark {
            true => c.background.mix(c.foreground, 0.095),
            false => c.background.mix(white, 0.85),
        };
        Self {
            appearance,
            board: color32(c.background),
            hole: sunk(0.38),
            plate: color32(plate),
            side: sunk(0.5),
            rail: sunk(0.3),
            ink: color32(c.foreground),
            quiet: color32(c.muted),
            line: color32(plate.mix(c.foreground, 0.35)),
            accent: color32(c.accent_fill),
            on_accent: color32(c.accent_foreground),
            accent_side: color32(c.accent_fill.mix(black, 0.32)),
            join: color32(c.info),
            part: color32(c.error),
        }
    }

    /// Part of the way to another.
    pub fn toward(self, other: Self, much: f32) -> Self {
        let mix = |a: Color32, b: Color32| a.lerp_to_gamma(b, much);
        Self {
            appearance: other.appearance,
            board: mix(self.board, other.board),
            hole: mix(self.hole, other.hole),
            plate: mix(self.plate, other.plate),
            side: mix(self.side, other.side),
            rail: mix(self.rail, other.rail),
            ink: mix(self.ink, other.ink),
            quiet: mix(self.quiet, other.quiet),
            line: mix(self.line, other.line),
            accent: mix(self.accent, other.accent),
            on_accent: mix(self.on_accent, other.on_accent),
            accent_side: mix(self.accent_side, other.accent_side),
            join: mix(self.join, other.join),
            part: mix(self.part, other.part),
        }
    }
}

/// One line of text, cut short where it ends.
pub fn line(ui: &Ui, text: &str, size: f32, bold: bool, color: Color32, width: f32) -> Arc<Galley> {
    let weight = if bold { 650.0 } else { 450.0 };
    let text = RichText::new(text)
        .size(size)
        .color(color)
        .variation(b"wght", weight);
    let wrap = Some(TextWrapMode::Truncate);
    WidgetText::from(text).into_galley(ui, wrap, width, FontSelection::Default)
}

/// Draws text with its middle at this height.
pub fn write(painter: &Painter, left: Pos2, text: Arc<Galley>) -> f32 {
    let width = text.size().x;
    painter.galley(left - vec2(0.0, text.size().y / 2.0), text, Color32::WHITE);
    width
}

pub fn write_middle(painter: &Painter, middle: Pos2, text: Arc<Galley>) {
    let left = middle - vec2(text.size().x / 2.0, 0.0);
    write(painter, left, text);
}

/// Something that stands on the board.
pub fn raised(painter: &Painter, rect: Rect, corners: CornerRadius, fill: Color32, side: Color32) {
    let below = CornerRadius {
        nw: corners.nw.max(corners.sw),
        ne: corners.ne.max(corners.se),
        ..corners
    };
    painter.rect_filled(rect.translate(vec2(0.0, 5.0)), below, side);
    painter.rect_filled(rect, corners, fill);
}

pub fn dashed(painter: &Painter, rect: Rect, color: Color32) {
    const R: f32 = 14.0;
    // The corners too, so the dashes go all the way around.
    let mut path = Vec::new();
    for (corner, start) in [
        (rect.right_top() + vec2(-R, R), -2.0),
        (rect.right_bottom() + vec2(-R, -R), 0.0),
        (rect.left_bottom() + vec2(R, -R), 2.0),
        (rect.left_top() + vec2(R, R), 4.0),
    ] {
        path.extend(
            (0..=4).map(|i| corner + Vec2::angled((start + i as f32 * 0.5) * FRAC_PI_4) * R),
        );
    }
    path.push(path[0]);
    painter.extend(Shape::dashed_line(&path, Stroke::new(2.5, color), 9.0, 7.0));
}

/// What an app looks like in light, on the left, and in dark.
pub fn tile(painter: &Painter, rect: Rect, light: &Theme, dark: &Theme) {
    let round = if rect.height() < 44.4 { 6 } else { 9 };
    let (l, r) = halves(round);
    let (left, right) = rect.split_left_right_at_x(rect.center().x);
    side(painter, left, l, light, Appearance::Light);
    side(painter, right, r, dark, Appearance::Dark);
    edge(painter, rect, round);
}

/// What an app looks like in one mode.
pub fn one_mode(painter: &Painter, rect: Rect, theme: &Theme, appearance: Appearance) {
    side(painter, rect, CornerRadius::same(6), theme, appearance);
    edge(painter, rect, 6);
}

fn side(
    painter: &Painter,
    area: Rect,
    corners: CornerRadius,
    theme: &Theme,
    appearance: Appearance,
) {
    let scale = (area.height() / 74.0).min(1.0);
    let colors = theme.colors(theme.nearest(appearance));
    let c = colors.expect("a theme has the nearest");
    painter.rect_filled(area, corners, color32(c.background));
    for (y, w, h, color) in [
        (0.29, 0.64, 5.0, c.foreground),
        (0.44, 0.42, 5.0, c.muted),
        (0.62, 0.36, 13.0, c.accent),
    ] {
        let at = area.min + vec2(area.width() * 0.17, area.height() * y);
        let h: f32 = (h * scale).max(2.5);
        let bar = Rect::from_min_size(at, vec2(area.width() * w, h));
        painter.rect_filled(bar, h.min(8.0) / 2.0, color32(color));
    }
}

/// Some are the color of what they're on.
fn edge(painter: &Painter, rect: Rect, round: u8) {
    let edge = Stroke::new(1.0, Color32::from_gray(128).gamma_multiply(0.3));
    painter.rect_stroke(rect, round, edge, StrokeKind::Inside);
}

/// What an app that has its own theme looks like: nobody knows.
fn bare(painter: &Painter, rect: Rect, look: &Look) {
    let round = if rect.height() < 45.0 { 6 } else { 9 };
    painter.rect_filled(rect, round, look.board.lerp_to_gamma(look.ink, 0.12));
    let edge = Stroke::new(1.0, look.ink.gamma_multiply(0.18));
    painter.rect_stroke(rect, round, edge, StrokeKind::Inside);
    let scale = (rect.height() / 74.0).min(1.0);
    for (y, w, h) in [(0.29, 0.4, 5.0), (0.44, 0.26, 5.0), (0.62, 0.2, 13.0)] {
        let at = rect.min + vec2(rect.width() * 0.09, rect.height() * y);
        let h: f32 = (h * scale).max(2.5);
        let bar = Rect::from_min_size(at, vec2(rect.width() * w, h));
        painter.rect_filled(bar, h.min(8.0) / 2.0, look.ink.gamma_multiply(0.3));
    }
}

/// What an app wears, or that it has its own.
pub fn worn(painter: &Painter, rect: Rect, wears: Option<&Pair>, look: &Look) {
    match wears {
        Some(pair) => tile(painter, rect, &pair.light, &pair.dark),
        None => bare(painter, rect, look),
    }
}

pub fn pair_name(wears: Option<&Pair>) -> String {
    wears.map_or("Own theme".to_owned(), Pair::name)
}

/// The color of an app's letter, and what's behind it.
pub fn face(wears: Option<&Pair>, appearance: Appearance, look: &Look) -> [Color32; 2] {
    let Some(pair) = wears else {
        return [look.ink, look.board.lerp_to_gamma(look.ink, 0.25)];
    };
    let theme = match appearance {
        Appearance::Light => &pair.light,
        Appearance::Dark => &pair.dark,
    };
    let colors = theme.colors(theme.nearest(appearance));
    let c = colors.expect("a theme has the nearest");
    [color32(c.accent_foreground), color32(c.accent_fill)]
}

/// Something needs a look.
pub fn flag(ui: &Ui, painter: &Painter, middle: Pos2, look: &Look) {
    painter.circle_filled(middle, 11.0, look.plate);
    painter.circle_filled(middle, 9.0, look.ink);
    write_middle(painter, middle, line(ui, "!", 13.0, true, look.board, 12.0));
}

/// Rounded on the left, and on the right.
pub fn halves(round: u8) -> (CornerRadius, CornerRadius) {
    let left = CornerRadius {
        nw: round,
        sw: round,
        ..CornerRadius::ZERO
    };
    let right = CornerRadius {
        ne: round,
        se: round,
        ..CornerRadius::ZERO
    };
    (left, right)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Key {
    Plain,
    /// The one most people want.
    Accent,
    /// Pressed in, or open.
    On,
    /// There, but with nothing to do now.
    Faint,
}

pub fn key_width(ui: &Ui, text: &str) -> f32 {
    line(ui, text, 13.5, true, Color32::WHITE, f32::INFINITY)
        .size()
        .x
        + 24.0
}

/// A button. `name` says what it does when `text` alone doesn't.
pub fn key(ui: &Ui, at: Rect, text: &str, name: &str, kind: Key, look: &Look) -> Response {
    let sense = match kind {
        Key::Faint => Sense::hover(),
        _ => Sense::click(),
    };
    let response = ui.interact(at, ui.scope_id().with(("key", name)), sense);
    response.widget_info(|| match kind {
        Key::Faint => WidgetInfo::labeled(Role::Button, false, name),
        Key::On => WidgetInfo::selected(Role::Button, true, true, name),
        _ => WidgetInfo::labeled(Role::Button, true, name),
    });
    let (fill, side, ink) = match kind {
        Key::Plain => (look.plate, look.side, look.ink),
        Key::Faint => (look.plate, look.plate, look.quiet.gamma_multiply(0.6)),
        Key::Accent => (look.accent, look.accent_side, look.on_accent),
        Key::On => (look.ink, look.ink, look.board),
    };
    let painter = ui.painter();
    let down = response.is_pointer_button_down_on() || kind == Key::On;
    let face = at.with_max_y(at.bottom() - 3.0);
    let face = if down {
        face.translate(vec2(0.0, 2.0))
    } else {
        face
    };
    painter.rect_filled(at, 9, side);
    painter.rect_filled(face, 9, fill);
    if response.hovered() && !matches!(kind, Key::On | Key::Faint) {
        // On a card, a plain one is as dark as the board, and 0.09 would be the card.
        let more = if kind == Key::Plain { 0.18 } else { 0.09 };
        painter.rect_filled(face, 9, ink.gamma_multiply(more));
    }
    let text = line(ui, text, 13.5, true, ink, at.width() - 12.0);
    write_middle(painter, face.center(), text);
    if response.has_focus() {
        focus(painter, at.shrink(1.0), look);
    }
    response
}

/// A button that's only a picture, over something of the color `behind`.
pub fn icon_button(
    ui: &Ui,
    at: Rect,
    name: &str,
    color: Color32,
    behind: Color32,
    look: &Look,
    icon: impl FnOnce(&Painter, Pos2, Color32),
) -> Response {
    let response = ui.interact(at, ui.scope_id().with(("icon", name)), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(at, 8, behind.lerp_to_gamma(color, 0.16));
    }
    icon(painter, at.center(), color);
    if response.has_focus() {
        painter.rect_stroke(at, 8, Stroke::new(2.0, look.ink), StrokeKind::Inside);
    }
    response.on_hover_text(name)
}

/// One of a few to choose from. Which was clicked.
pub fn segment(ui: &Ui, at: Rect, options: &[&str], now: usize, look: &Look) -> Option<usize> {
    let painter = ui.painter();
    painter.rect_filled(at, 10, look.rail);
    let widths: Vec<_> = options
        .iter()
        .map(|text| key_width(ui, text) - 2.0)
        .collect();
    let spare = (at.width() - 6.0 - widths.iter().sum::<f32>()) / options.len() as f32;
    let (mut left, mut clicked) = (at.left() + 3.0, None);
    for (i, (text, width)) in options.iter().zip(widths).enumerate() {
        let area = Rect::from_min_size(
            pos2(left, at.top() + 3.0),
            vec2(width + spare, at.height() - 6.0),
        );
        left = area.right();
        let response = ui.interact(area, ui.scope_id().with(("segment", text)), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, i == now, text));
        if i == now {
            painter.rect_filled(area, 8, look.plate);
        }
        let color = if i == now || response.hovered() {
            look.ink
        } else {
            look.quiet
        };
        write_middle(
            painter,
            area.center(),
            line(ui, text, 13.0, true, color, area.width()),
        );
        if response.has_focus() {
            painter.rect_stroke(area, 8, Stroke::new(2.0, look.ink), StrokeKind::Inside);
        }
        if response.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// Text that's a button, underlined.
pub fn link(ui: &Ui, right: Pos2, text: &str, look: &Look) -> Response {
    let text_ = line(ui, text, 13.5, true, look.ink, 300.0);
    let size = text_.size();
    let at = Rect::from_min_size(right - vec2(size.x + 6.0, 14.0), vec2(size.x + 6.0, 28.0));
    let response = ui.interact(at, ui.scope_id().with(("link", text)), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, text));
    let left = at.left_center() + vec2(3.0, 0.0);
    write(ui.painter(), left, text_);
    let width = if response.hovered() { 2.0 } else { 1.0 };
    let y = left.y + size.y / 2.0;
    ui.painter()
        .hline(left.x..=left.x + size.x, y, Stroke::new(width, look.ink));
    if response.has_focus() {
        ui.painter()
            .rect_stroke(at, 6, Stroke::new(2.0, look.ink), StrokeKind::Inside);
    }
    response
}

pub fn focus(painter: &Painter, rect: Rect, look: &Look) {
    let stroke = Stroke::new(2.5, look.ink);
    painter.rect_stroke(rect.expand(3.0), 12, stroke, StrokeKind::Outside);
}

pub fn board_icon(painter: &Painter, at: Pos2, color: Color32) {
    for [x, y, w, h] in [
        [-9.0, -8.0, 11.0, 7.0],
        [5.0, -8.0, 4.0, 7.0],
        [-9.0, 2.0, 4.0, 6.0],
        [-2.0, 2.0, 11.0, 6.0],
    ] {
        let area = Rect::from_min_size(at + vec2(x, y), vec2(w, h));
        painter.rect_stroke(area, 1, Stroke::new(1.7, color), StrokeKind::Middle);
    }
}

pub fn themes_icon(painter: &Painter, at: Pos2, color: Color32) {
    let stroke = Stroke::new(1.7, color);
    let area = Rect::from_center_size(at, vec2(19.0, 15.0));
    painter.rect_stroke(area, 2, stroke, StrokeKind::Middle);
    painter.vline(at.x, area.y_range(), stroke);
    for y in [-3.0, 1.0] {
        painter.hline(at.x - 6.5..=at.x - 3.0, at.y + y, stroke);
        painter.hline(at.x + 3.0..=at.x + 6.5, at.y + y, stroke);
    }
}

pub fn apps_icon(painter: &Painter, at: Pos2, color: Color32) {
    let stroke = Stroke::new(1.7, color);
    for (x, y) in [(-8.0, -8.0), (1.5, -8.0), (-8.0, 1.5)] {
        let area = Rect::from_min_size(at + vec2(x, y), vec2(6.5, 6.5));
        painter.rect_stroke(area, 1, stroke, StrokeKind::Middle);
    }
    let plus = at + vec2(4.8, 4.8);
    painter.hline(plus.x - 4.0..=plus.x + 4.0, plus.y, stroke);
    painter.vline(plus.x, plus.y - 4.0..=plus.y + 4.0, stroke);
}

pub fn looks_icon(painter: &Painter, at: Pos2, color: Color32) {
    let stroke = Stroke::new(1.7, color);
    let top = [(0.0, -8.5), (9.0, -3.5), (0.0, 1.5), (-9.0, -3.5)];
    let top = top.map(|(x, y)| at + vec2(x, y)).to_vec();
    painter.add(Shape::closed_line(top, stroke));
    for y in [1.0, 5.5] {
        let below = [(-9.0, y), (0.0, y + 5.0), (9.0, y)];
        painter.line(below.map(|(x, y)| at + vec2(x, y - 0.5)).to_vec(), stroke);
    }
}

/// A clock that goes back.
pub fn history_icon(painter: &Painter, at: Pos2, color: Color32) {
    clock(painter, at, color, 1.0);
}

fn clock(painter: &Painter, at: Pos2, color: Color32, much: f32) {
    let stroke = Stroke::new(1.7 * much.sqrt(), color);
    let on_ring = |turn: f32| at + Vec2::angled(turn * FRAC_PI_4) * 8.5 * much;
    let ring = (0..=28).map(|i| on_ring(-3.4 + i as f32 * 0.25));
    painter.line(ring.collect(), stroke);
    let start = on_ring(-3.4);
    let head = [(-1.6, -5.0), (0.0, 0.0), (5.0, -0.6)];
    painter.line(
        head.map(|(x, y)| start + vec2(x, y) * much).to_vec(),
        stroke,
    );
    let hands = [(0.0, -4.8), (0.0, 0.4), (3.6, 2.4)];
    painter.line(hands.map(|(x, y)| at + vec2(x, y) * much).to_vec(), stroke);
}

/// An arrow that turns back. `redo` turns it over, from 0 to 1, and `more` adds a
/// second head.
pub fn undo_icon(painter: &Painter, middle: Pos2, color: Color32, redo: f32, more: f32) {
    let stroke = Stroke::new(1.8, color);
    let way = 1.0 - 2.0 * redo;
    let at = |x: f32, y: f32| middle + vec2((more * 2.0 + x) * way, y);
    let turn = (0..=12).map(|i| {
        let turn = Vec2::angled(i as f32 * FRAC_PI_4 / 3.0 - FRAC_PI_4 * 2.0);
        at(2.8 + turn.x * 4.2, 2.0 + turn.y * 4.2)
    });
    let mut path = vec![at(-6.8, -2.2)];
    path.extend(turn);
    path.push(at(-0.5, 6.2));
    painter.line(path, stroke);
    for (from, much) in [(0.0, 1.0), (-4.6, more)] {
        if much > 0.0 {
            let head = [(-3.0, -6.0), (-6.8, -2.2), (-3.0, 1.6)];
            let head = head.map(|(x, y)| at(from + x, y)).to_vec();
            painter.line(head, Stroke::new(1.8, color.gamma_multiply(much)));
        }
    }
}

/// Goes to a new number over a moment, quick at first.
pub fn glide(ctx: &Context, id: Id, to: f32) -> f32 {
    /// From where, to where, and since when.
    #[derive(Clone, Copy)]
    struct Way(f32, f32, f64);
    let now = ctx.input(|i| i.time);
    let takes = ctx.global_style().animation_time * 1.25;
    let mut way = ctx
        .data(|data| data.get_temp(id))
        .unwrap_or(Way(to, to, f64::NEG_INFINITY));
    let at = |Way(from, to, since): Way| {
        let left = 1.0 - ((now - since) as f32 / takes.max(0.001)).min(1.0);
        egui::lerp(to..=from, left * left * left)
    };
    if way.1 != to {
        way = Way(at(way), to, now);
    }
    ctx.data_mut(|data| data.insert_temp(id, way));
    let value = at(way);
    if value != to {
        ctx.request_repaint();
    }
    value
}

pub fn more_icon(painter: &Painter, at: Pos2, color: Color32) {
    for x in [-5.5, 0.0, 5.5] {
        painter.circle_filled(at + vec2(x, 0.0), 1.7, color);
    }
}

pub fn chevron(painter: &Painter, at: Pos2, color: Color32, up: bool) {
    let way = if up { -1.0 } else { 1.0 };
    let points = [(-4.5, -2.3), (0.0, 2.3), (4.5, -2.3)];
    let points = points.map(|(x, y)| at + vec2(x, y * way)).to_vec();
    painter.line(points, Stroke::new(2.0, color));
}

pub fn back(painter: &Painter, at: Pos2, color: Color32) {
    let points = [(2.3, -4.5), (-2.3, 0.0), (2.3, 4.5)];
    let points = points.map(|(x, y)| at + vec2(x, y)).to_vec();
    painter.line(points, Stroke::new(2.0, color));
}

pub fn arrow(painter: &Painter, at: Pos2, color: Color32) {
    let stroke = Stroke::new(1.7, color);
    painter.hline(at.x - 6.0..=at.x + 6.0, at.y, stroke);
    let points = [(2.0, -4.0), (6.0, 0.0), (2.0, 4.0)];
    painter.line(points.map(|(x, y)| at + vec2(x, y)).to_vec(), stroke);
}

pub fn copy_icon(painter: &Painter, at: Pos2, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    let front = Rect::from_min_size(at + vec2(-2.5, -2.5), vec2(9.0, 9.0));
    painter.rect_stroke(front, 2, stroke, StrokeKind::Middle);
    let behind = [
        (-4.0, 3.0),
        (-6.5, 3.0),
        (-6.5, -6.5),
        (3.0, -6.5),
        (3.0, -4.0),
    ];
    painter.line(behind.map(|(x, y)| at + vec2(x, y)).to_vec(), stroke);
}

/// Out of a tray: a link to give someone.
pub fn share_icon(painter: &Painter, at: Pos2, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    painter.vline(at.x, at.y - 6.5..=at.y + 2.5, stroke);
    for path in [
        &[(-3.5, -3.2), (0.0, -6.7), (3.5, -3.2)][..],
        &[(-6.0, 1.5), (-6.0, 6.5), (6.0, 6.5), (6.0, 1.5)],
    ] {
        painter.line(
            path.iter().map(|(x, y)| at + vec2(*x, *y)).collect(),
            stroke,
        );
    }
}

pub fn open_icon(painter: &Painter, at: Pos2, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let corner = at + vec2(x, y) * 6.0;
        let path = vec![
            corner - vec2(x * 3.8, 0.0),
            corner,
            corner - vec2(0.0, y * 3.8),
        ];
        painter.line(path, stroke);
    }
}

/// What a menu's lines have in front of them, all as big.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sign {
    Start,
    Theme,
    Copy,
    Paste,
    Group,
    Out,
    In,
    Add,
    Look,
    History,
    Rename,
    Split,
    Back,
    Remove,
    Again,
}

pub fn sign(painter: &Painter, at: Pos2, color: Color32, sign: Sign) {
    let stroke = Stroke::new(1.5, color);
    let path = |points: &[(f32, f32)]| {
        let points = points.iter().map(|(x, y)| at + vec2(*x, *y));
        painter.line(points.collect(), stroke);
    };
    let area = |x: f32, y: f32, w: f32, h: f32| {
        let area = Rect::from_min_size(at + vec2(x, y), vec2(w, h));
        painter.rect_stroke(area, 2, stroke, StrokeKind::Middle);
    };
    match sign {
        Sign::Start => {
            path(&[
                (-1.5, -6.0),
                (-6.0, -6.0),
                (-6.0, 6.0),
                (6.0, 6.0),
                (6.0, 1.5),
            ]);
            path(&[(-0.5, 0.5), (6.0, -6.0)]);
            path(&[(1.8, -6.0), (6.0, -6.0), (6.0, -1.8)]);
        }
        Sign::Theme => {
            area(-7.0, -5.5, 14.0, 11.0);
            path(&[(0.0, -5.5), (0.0, 5.5)]);
            path(&[(3.0, -1.5), (4.8, -1.5)]);
            path(&[(-4.8, -1.5), (-3.0, -1.5)]);
        }
        Sign::Copy => copy_icon(painter, at, color),
        Sign::Paste => {
            area(-5.5, -4.5, 11.0, 11.5);
            path(&[(-2.5, -4.5), (-2.5, -7.0), (2.5, -7.0), (2.5, -4.5)]);
            path(&[(-2.5, 1.5), (2.5, 1.5)]);
        }
        Sign::Group => {
            area(-6.5, -6.5, 8.5, 8.5);
            area(-2.0, -2.0, 8.5, 8.5);
        }
        Sign::Out => {
            path(&[(0.0, -6.0), (-6.0, -6.0), (-6.0, 6.0), (0.0, 6.0)]);
            path(&[(-1.5, 0.0), (6.5, 0.0)]);
            path(&[(3.0, -3.5), (6.5, 0.0), (3.0, 3.5)]);
        }
        Sign::In => {
            path(&[(0.0, -6.0), (6.0, -6.0), (6.0, 6.0), (0.0, 6.0)]);
            path(&[(-6.5, 0.0), (2.0, 0.0)]);
            path(&[(-1.5, -3.5), (2.0, 0.0), (-1.5, 3.5)]);
        }
        Sign::Add => {
            path(&[(-5.5, 0.0), (5.5, 0.0)]);
            path(&[(0.0, -5.5), (0.0, 5.5)]);
        }
        Sign::Look => {
            path(&[
                (0.0, -6.5),
                (7.0, -2.7),
                (0.0, 1.1),
                (-7.0, -2.7),
                (0.0, -6.5),
            ]);
            path(&[(-7.0, 1.7), (0.0, 5.5), (7.0, 1.7)]);
        }
        Sign::History => clock(painter, at, color, 0.78),
        Sign::Rename => {
            path(&[
                (-6.0, 6.0),
                (-5.0, 2.0),
                (3.0, -6.0),
                (6.0, -3.0),
                (-2.0, 5.0),
                (-6.0, 6.0),
            ]);
        }
        Sign::Split => {
            path(&[(0.0, -6.0), (0.0, 6.0)]);
            for side in [-1.0, 1.0] {
                path(&[(3.0 * side, 0.0), (7.5 * side, 0.0)]);
                path(&[(5.0 * side, -2.5), (7.5 * side, 0.0), (5.0 * side, 2.5)]);
            }
        }
        Sign::Back | Sign::Again => undo_icon(
            painter,
            at,
            color,
            f32::from(u8::from(matches!(sign, Sign::Again))),
            0.0,
        ),
        Sign::Remove => {
            path(&[(-4.5, -4.5), (4.5, 4.5)]);
            path(&[(4.5, -4.5), (-4.5, 4.5)]);
        }
    }
}

pub fn settings_icon(painter: &Painter, at: Pos2, color: Color32, behind: Color32) {
    let stroke = Stroke::new(1.7, color);
    for (y, knob) in [(-4.5, 3.5), (4.5, -3.5)] {
        painter.hline(at.x - 9.0..=at.x + 9.0, at.y + y, stroke);
        painter.circle(at + vec2(knob, y), 3.0, behind, stroke);
    }
}

/// Someone's head and shoulders, in a circle.
pub fn person(painter: &Painter, at: Pos2, radius: f32, color: Color32) {
    let stroke = Stroke::new((radius * 0.11).max(1.7), color);
    painter.circle_stroke(at - vec2(0.0, radius * 0.24), radius * 0.26, stroke);
    let shoulders = (0..=12).map(|i| {
        let way = Vec2::angled(std::f32::consts::PI * (1.0 + i as f32 / 12.0));
        at + vec2(way.x * radius * 0.48, radius * 0.56 + way.y * radius * 0.4)
    });
    painter.line(shoulders.collect(), stroke);
}

pub fn sun(painter: &Painter, at: Pos2, color: Color32) {
    painter.circle_filled(at, 3.2, color);
    for i in 0..8 {
        let way = Vec2::angled(i as f32 * FRAC_PI_4);
        painter.line_segment([at + way * 5.2, at + way * 7.0], Stroke::new(1.5, color));
    }
}

pub fn moon(painter: &Painter, at: Pos2, color: Color32, behind: Color32) {
    painter.circle_filled(at, 6.0, color);
    painter.circle_filled(at + vec2(3.0, -2.6), 5.0, behind);
}

/// The two halves of the board's own mark.
pub fn mark(painter: &Painter, at: Pos2, look: &Look) {
    let area = Rect::from_center_size(at, vec2(30.0, 22.0));
    let (left, right) = area.split_left_right_at_x(area.center().x);
    painter.rect_filled(area.translate(vec2(0.0, 3.0)), 6, look.side);
    let (l, r) = halves(6);
    painter.rect_filled(left, l, look.accent);
    painter.rect_filled(right, r, look.ink);
}

pub fn outline(painter: &Painter, middle: Pos2, look: &Look) {
    for x in [-56.0, 56.0] {
        let area = Rect::from_center_size(middle + vec2(x, 0.0), vec2(88.0, 108.0));
        painter.rect_filled(area, 14, look.board);
        dashed(painter, area, look.line);
        let top = pos2(area.center().x, area.top() + 8.0);
        painter.vline(
            top.x,
            top.y..=area.bottom() - 8.0,
            Stroke::new(1.5, look.line),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gliding_starts_quick_and_can_turn_halfway() {
        let ctx = Context::default();
        let step = |at: f64, to: f32| {
            let input = egui::RawInput {
                time: Some(at),
                ..Default::default()
            };
            let mut value = 0.0;
            let mut out = ctx.run_ui(input, |ui| value = glide(ui.ctx(), Id::unique("one"), to));
            out.textures_delta.clear();
            value
        };
        assert_eq!(step(0.0, 0.0), 0.0);
        assert_eq!(step(5.0, 1.0), 0.0, "it starts where it was");
        let some = step(5.05, 1.0);
        assert!(some > 0.3 && some < 1.0, "{some}");
        assert_eq!(step(5.06, 0.0), step(5.06, 0.0));
        let back = step(5.1, 0.0);
        assert!(back > 0.0 && back < 1.0, "{back}");
        assert_eq!(step(6.0, 0.0), 0.0);
    }

    #[test]
    fn its_own_look_is_a_theme_with_both() {
        for appearance in [Appearance::Light, Appearance::Dark] {
            let mut settings = Settings::default();
            settings.wear(own(), own());
            assert_eq!(settings.theme(appearance).name, "ThemeSpace");
            let colors = settings.colors(appearance);
            assert!(colors.background.contrast(colors.muted) >= 4.5);
            assert!(colors.accent_fill.contrast(colors.accent_foreground) >= 4.5);
        }
    }
}
