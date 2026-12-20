//! Finding a theme's colours in the app by pointing at it. egui keeps no
//! elements to ask, so this reads the shapes it has just drawn.
use egui::{
    Align2, Color32, Context, CursorIcon, Event, Id, Key, LayerId, Order, Plugin, PointerButton,
    Pos2, RawInput, Rect, Shape, Stroke, StrokeKind, TextStyle, Ui,
    epaint::{ClippedShape, ColorMode},
    pos2, vec2,
};
use themespace::{Colors, GROUPS, Shade};

use crate::color32;

/// How near a line has to be to the pointer.
const NEAR: f32 = 3.0;
/// Rounding, when a see-through colour is worked back.
const SAME: i32 = 3;

#[derive(Default)]
pub(crate) struct Inspector {
    /// Someone is choosing something in the app.
    pub picking: bool,
    /// The colour that's outlined wherever the app uses it.
    pub selected: Option<&'static Shade>,
    /// What was just clicked, for the editor to show.
    pub picked: Option<&'static Shade>,
    /// How often the selected colour was used, the last time anyone looked.
    pub uses: usize,
    /// Where the editor is. Set it every frame, or the inspector stops.
    pub editor: Option<Rect>,
    /// The colours the app wears.
    pub colors: Option<Colors>,
    last_editor: Option<Rect>,
    at: Option<Pos2>,
    clicked: bool,
    /// A press that began on the editor, such as dragging it.
    held: bool,
    /// The release that belongs to a click the app never saw.
    releasing: bool,
}

impl Inspector {
    pub fn stop(&mut self) {
        self.picking = false;
        self.at = None;
        self.clicked = false;
    }

    /// What's under the pointer, unless that's the editor.
    fn outside(&self, at: Pos2) -> bool {
        !self.last_editor.is_some_and(|editor| editor.contains(at))
    }
}

impl Plugin for Inspector {
    fn debug_name(&self) -> &'static str {
        "themespace-inspector"
    }

    /// Keeps what's done to the app from reaching it. Without a pointer, nothing
    /// in it looks hovered either.
    fn input_hook(&mut self, _: &Context, input: &mut RawInput) {
        if !self.picking && !self.releasing {
            return;
        }
        input.events.retain_mut(|event| match event {
            Event::PointerMoved(at) if self.picking => {
                self.at = Some(*at);
                if !self.held && self.outside(*at) {
                    *event = Event::PointerGone;
                }
                true
            }
            Event::PointerButton {
                pos,
                button,
                pressed,
                ..
            } => {
                if self.releasing && !*pressed {
                    self.releasing = false;
                    return false;
                }
                if !self.picking || self.held || !self.outside(*pos) {
                    self.held = *pressed;
                    return true;
                }
                if *pressed && *button == PointerButton::Primary {
                    self.at = Some(*pos);
                    self.clicked = true;
                    self.releasing = true;
                }
                false
            }
            Event::PointerGone => {
                self.at = None;
                true
            }
            Event::Key {
                key: Key::Escape,
                pressed,
                ..
            } if self.picking => {
                if *pressed {
                    self.stop();
                    self.selected = None;
                }
                false
            }
            _ => true,
        });
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        self.last_editor = self.editor.take();
        let (Some(_), Some(colors)) = (self.last_editor, &self.colors) else {
            // The editor is gone.
            self.stop();
            self.selected = None;
            return;
        };
        let ctx = ui.ctx();
        // Above the app and its windows, and under the editor.
        let layer = LayerId::new(Order::Middle, Id::unique("themespace-inspector"));
        let painter = ctx.layer_painter(layer);
        let accent = color32(colors.accent);
        if self.picking {
            let Some(at) = self.at.filter(|at| self.outside(*at)) else {
                return;
            };
            ctx.set_cursor_icon(CursorIcon::Crosshair);
            let found = under(ctx, colors, at);
            if let Some((rect, shade)) = found {
                painter.rect_filled(rect, 2.0, accent.gamma_multiply(0.15));
                outline(&painter, rect, colors);
                let name = shade.map_or("Not from the theme", |shade| shade.label);
                tag(ui, &painter, rect, at, name, colors);
            }
            if std::mem::take(&mut self.clicked) {
                // Something that isn't from the theme leaves them choosing.
                if let Some((_, Some(shade))) = found {
                    self.picked = Some(shade);
                    self.selected = Some(shade);
                    self.stop();
                }
                ctx.request_repaint();
            }
        } else if let Some(shade) = self.selected {
            let used = uses(ctx, colors, shade);
            for rect in &used {
                outline(&painter, *rect, colors);
            }
            if self.uses != used.len() {
                self.uses = used.len();
                ctx.request_repaint();
            }
        }
    }
}

/// In two colours, so one of them shows on anything.
fn outline(painter: &egui::Painter, rect: Rect, colors: &Colors) {
    let back = Stroke::new(1.0, color32(colors.background));
    painter.rect_stroke(rect.shrink(1.5), 2.0, back, StrokeKind::Inside);
    let line = Stroke::new(1.5, color32(colors.accent));
    painter.rect_stroke(rect, 2.0, line, StrokeKind::Inside);
}

fn tag(ui: &Ui, painter: &egui::Painter, rect: Rect, at: Pos2, name: &str, colors: &Colors) {
    let font = TextStyle::Body.resolve(ui.style());
    let ink = color32(colors.accent_foreground);
    let words = painter.layout_no_wrap(name.to_owned(), font, ink);
    let size = words.size() + vec2(16.0, 8.0);
    let screen = painter.ctx().content_rect().shrink(4.0);
    // Something large is named at the pointer, where they're looking.
    let mut corner = match rect.height() > 120.0 {
        true => at + vec2(14.0, 18.0),
        false if rect.top() - size.y - 4.0 > screen.top() => {
            pos2(rect.left(), rect.top() - size.y - 4.0)
        }
        false => pos2(rect.left(), rect.bottom() + 4.0),
    };
    corner.x = corner.x.min(screen.right() - size.x).max(screen.left());
    corner.y = corner.y.min(screen.bottom() - size.y).max(screen.top());
    let back = Rect::from_min_size(corner, size);
    painter.rect_filled(back, 4.0, color32(colors.accent_fill));
    painter.galley(
        Align2::CENTER_CENTER
            .align_size_within_rect(words.size(), back)
            .min,
        words,
        ink,
    );
}

#[derive(Clone, Copy, PartialEq)]
enum Use {
    Fill,
    Line,
    Text,
}

/// One coloured thing that was drawn.
struct Drawn {
    rect: Rect,
    color: Color32,
    how: Use,
}

/// The app's layers, the top one first. Menus and the editor are above these.
fn layers(ctx: &Context) -> Vec<LayerId> {
    let app = |layer: &LayerId| matches!(layer.order, Order::Background | Order::Middle);
    let mut layers: Vec<LayerId> = ctx.memory(|m| m.layer_ids().filter(app).collect());
    if !layers.contains(&LayerId::background()) {
        layers.insert(0, LayerId::background());
    }
    layers.reverse();
    layers
}

/// The topmost thing here, and which of the theme's colours it's in.
fn under(ctx: &Context, colors: &Colors, at: Pos2) -> Option<(Rect, Option<&'static Shade>)> {
    for layer in layers(ctx) {
        let found = ctx.graphics(|graphics| {
            let shapes: Vec<&ClippedShape> = graphics.get(layer)?.all_entries().collect();
            shapes.into_iter().rev().find_map(|shape| {
                if !shape.clip_rect.contains(at) {
                    return None;
                }
                let mut found = None;
                each(&shape.shape, Some(at), &mut |drawn| {
                    let rect = drawn.rect.intersect(shape.clip_rect);
                    found = Some((rect, which(colors, drawn.color, drawn.how)));
                });
                found
            })
        });
        if found.is_some() {
            return found;
        }
    }
    None
}

/// Everything in view that's in this colour.
fn uses(ctx: &Context, colors: &Colors, shade: &'static Shade) -> Vec<Rect> {
    let screen = ctx.content_rect();
    let mut used: Vec<Rect> = Vec::new();
    for layer in layers(ctx) {
        ctx.graphics(|graphics| {
            let Some(list) = graphics.get(layer) else {
                return;
            };
            for shape in list.all_entries() {
                each(&shape.shape, None, &mut |drawn| {
                    let rect = drawn.rect.intersect(shape.clip_rect).intersect(screen);
                    if rect.is_positive()
                        && !used.contains(&rect)
                        && which(colors, drawn.color, drawn.how) == Some(shade)
                    {
                        used.push(rect);
                    }
                });
            }
        });
    }
    used
}

/// Takes a shape apart. With `at`, only the parts there, the top one last.
fn each(shape: &Shape, at: Option<Pos2>, found: &mut dyn FnMut(Drawn)) {
    let mut add = |rect: Rect, color: Color32, how| {
        // A hint of a colour isn't what anyone is pointing at.
        if color.a() > 12 {
            // An outline this close would cover the edges of words.
            let rect = match how {
                Use::Text => rect.expand(3.0),
                _ => rect,
            };
            found(Drawn { rect, color, how });
        }
    };
    let here = |rect: Rect| at.is_none_or(|at| rect.contains(at));
    let edge = |rect: Rect| {
        at.is_none_or(|at| rect.expand(NEAR).contains(at) && !rect.shrink(NEAR).contains(at))
    };
    match shape {
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| each(shape, at, found)),
        Shape::Rect(shape) if shape.blur_width == 0.0 && shape.brush.is_none() => {
            if here(shape.rect) {
                add(shape.rect, shape.fill, Use::Fill);
            }
            if shape.stroke.width > 0.0 && edge(shape.rect) {
                add(shape.rect, shape.stroke.color, Use::Line);
            }
        }
        Shape::Circle(shape) => {
            let rect = Rect::from_center_size(shape.center, egui::Vec2::splat(shape.radius * 2.0));
            if here(rect) {
                add(rect, shape.fill, Use::Fill);
            }
            if shape.stroke.width > 0.0 && edge(rect) {
                add(rect, shape.stroke.color, Use::Line);
            }
        }
        Shape::LineSegment { points, stroke } if stroke.width > 0.0 => {
            let rect = Rect::from_two_pos(points[0], points[1]).expand(stroke.width / 2.0);
            if here(rect.expand(NEAR)) {
                add(rect, stroke.color, Use::Line);
            }
        }
        Shape::Path(path) => {
            let rect = Rect::from_points(&path.points);
            if here(rect.expand(NEAR)) {
                add(rect, path.fill, Use::Fill);
                // An icon, more often than an edge.
                if let (true, ColorMode::Solid(color)) =
                    (path.stroke.width > 0.0, &path.stroke.color)
                {
                    add(rect, *color, Use::Text);
                }
            }
        }
        Shape::Text(text) if text.angle == 0.0 => {
            for row in &text.galley.rows {
                let place = text.pos + row.pos.to_vec2();
                let whole = Rect::from_min_size(place, row.size);
                if !here(whole) {
                    continue;
                }
                // Letters side by side in one colour are one thing.
                let mut run: Option<(Rect, Color32)> = None;
                for glyph in &row.glyphs {
                    let vertex = row.visuals.mesh.vertices.get(glyph.first_vertex as usize);
                    let (Some(vertex), false) = (vertex, glyph.uv_rect.is_nothing()) else {
                        continue;
                    };
                    let color = match (text.override_text_color, vertex.color) {
                        (Some(color), _) => color,
                        (None, Color32::PLACEHOLDER) => text.fallback_color,
                        (None, color) => color,
                    };
                    let color = color.gamma_multiply(text.opacity_factor);
                    let left = place.x + glyph.pos.x;
                    let letter =
                        Rect::from_x_y_ranges(left..=left + glyph.advance_width, whole.y_range());
                    run = match run {
                        Some((rect, same)) if same == color => Some((rect.union(letter), color)),
                        before => {
                            if let Some((rect, color)) = before.filter(|(rect, _)| here(*rect)) {
                                add(rect, color, Use::Text);
                            }
                            Some((letter, color))
                        }
                    };
                }
                if let Some((rect, color)) = run.filter(|(rect, _)| here(*rect)) {
                    add(rect, color, Use::Text);
                }
            }
        }
        _ => {}
    }
}

/// Where to look first, since a theme can use one colour for several things.
fn usual(how: Use) -> &'static [&'static str] {
    match how {
        Use::Fill => &[
            "background",
            "surface",
            "elevated",
            "input",
            "accentFill",
            "accent",
            "selection",
            "hover",
        ],
        Use::Line => &["border", "focus", "accent", "muted"],
        Use::Text => &["foreground", "muted", "accent"],
    }
}

/// The theme's colour that something was drawn in.
fn which(colors: &Colors, drawn: Color32, how: Use) -> Option<&'static Shade> {
    let [r, g, b, _] = drawn.to_srgba_unmultiplied();
    let drawn = [r, g, b].map(i32::from);
    let theme: Vec<(String, [i32; 3])> = colors
        .iter()
        .map(|(name, c)| (name, [c.r, c.g, c.b].map(i32::from)))
        .collect();
    let apart = |a: [i32; 3], b: [i32; 3]| (0..3).map(|i| (a[i] - b[i]).abs()).max().unwrap_or(0);
    let all = || GROUPS.iter().flat_map(|group| group.shades);
    let named = |name: &str| all().find(|shade| shade.name == name);
    let is = |shade: &&Shade| {
        let mut same = theme.iter().filter(|(name, _)| name == shade.name);
        same.any(|(_, color)| apart(*color, drawn) <= SAME)
    };
    let usual = usual(how).iter().filter_map(|name| named(name));
    if let Some(shade) = usual.chain(all()).find(is) {
        return Some(shade);
    }
    // Buttons and cards are the background with a little of the text in it.
    let of = |c: themespace::Color| [c.r, c.g, c.b].map(i32::from);
    let (back, text) = (of(colors.background), of(colors.foreground));
    let mixed = (0..=30).any(|step| {
        let mix = |i: usize| back[i] + (text[i] - back[i]) * step / 100;
        apart([mix(0), mix(1), mix(2)], drawn) <= SAME
    });
    (how == Use::Fill && mixed)
        .then(|| named("background"))
        .flatten()
}
