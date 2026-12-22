//! The theme editor as a circle in the corner, which stretches into its buttons.
use super::*;

/// Across the circle.
pub(super) const ACROSS: f32 = 56.0;
/// How much taller it gets to show its buttons.
const STRETCH: f32 = 142.0;
const STRETCHING: f64 = 0.26;
/// The buttons there, and the space between them.
const SPOT: f32 = 28.0;
const SPOT_GAP: f32 = 4.0;
/// Between the brush's half of the circle and the first button.
const SPOT_START: f32 = 6.0;
/// A press sooner than this after the pointer arrives is a tap: a finger moves the
/// pointer and presses at once.
const TAP: f64 = 0.1;

/// A share from 0 to 1 on its way to one of them. It can turn back halfway.
#[derive(Clone, Copy, Debug)]
pub(super) struct Glide {
    from: f32,
    to: f32,
    start: Option<f64>,
    takes: f64,
}

impl Glide {
    pub fn at_rest(to: f32, takes: f64) -> Self {
        Self {
            from: to,
            to,
            start: None,
            takes,
        }
    }

    /// Where it is now. It asks for another frame until it arrives.
    pub fn now(&self, ctx: &egui::Context) -> f32 {
        let Some(start) = self.start else {
            return self.to;
        };
        let part = ((ctx.input(|i| i.time) - start) / self.takes).clamp(0.0, 1.0) as f32;
        if part < 1.0 {
            ctx.request_repaint();
        }
        // Fast at first, then settling.
        self.from + (self.to - self.from) * (1.0 - (1.0 - part).powi(3))
    }

    pub fn go(&mut self, to: f32, ui: &Ui) {
        if self.to == to {
            return;
        }
        self.from = self.now(ui.ctx());
        self.to = to;
        // Without motion in the app's style there's none here either.
        let moves = ui.style().animation_time > 0.0;
        self.start = moves.then(|| ui.input(|i| i.time));
    }
}

/// A button on the stretched circle, from the brush up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Spot {
    Open,
    Inspect,
    Expand,
    Close,
}

impl Spot {
    const ALL: [Self; 4] = [Self::Open, Self::Inspect, Self::Expand, Self::Close];

    fn name(self, picking: bool) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Inspect if picking => "Stop inspecting",
            Self::Inspect => "Inspect",
            Self::Expand => "Expand",
            Self::Close => "Close",
        }
    }

    fn icon(self) -> icon::Icon {
        match self {
            Self::Open => icon::OPEN,
            Self::Inspect => icon::INSPECT,
            Self::Expand => icon::EXPAND,
            Self::Close => icon::CLOSE,
        }
    }

    /// From the bottom of the circle to the middle of the button.
    fn up(self) -> f32 {
        ACROSS + SPOT_START + SPOT / 2.0 + (SPOT + SPOT_GAP) * f32::from(self as u8)
    }

    fn id(self) -> egui::Id {
        egui::Id::unique(("themespace-spot", self as u8))
    }
}

#[derive(Clone, Debug)]
pub(super) struct Minimized {
    stretch: Glide,
    /// A tap stretched it, and it stays so until something else is pointed at.
    tapped: bool,
    /// When it last began to stretch.
    since: Option<f64>,
    /// Whether the buttons were already there when the brush was pressed.
    ready: bool,
    /// Where the names beside the buttons were drawn.
    names: Vec<Rect>,
}

impl Default for Minimized {
    fn default() -> Self {
        Self {
            stretch: Glide::at_rest(0.0, STRETCHING),
            tapped: false,
            since: None,
            ready: false,
            names: Vec::new(),
        }
    }
}

impl Minimized {
    pub fn tall(&self, ctx: &egui::Context) -> f32 {
        ACROSS + STRETCH * self.stretch.now(ctx)
    }

    /// Draws it up from `corner`. Gives back where it is, names included, and the
    /// button that was pressed.
    pub fn show(
        &mut self,
        ui: &Ui,
        corner: egui::Pos2,
        (theme, appearance): (&Theme, Appearance),
        picking: bool,
    ) -> (Rect, Option<Spot>) {
        let ctx = ui.ctx();
        let brush_id = egui::Id::unique("themespace-open-editor");
        let place = |tall: f32| Rect::from_min_max(corner - vec2(ACROSS, tall), corner);
        let (at, pressed, now) = ctx.input(|i| {
            let pointer = &i.pointer;
            (pointer.hover_pos(), pointer.primary_pressed(), i.time)
        });
        let focused = ctx
            .memory(|m| m.focused())
            .is_some_and(|id| id == brush_id || Spot::ALL.iter().any(|spot| spot.id() == id));
        let before = place(self.tall(ctx));
        let over = at.is_some_and(|at| {
            before.contains(at) || self.names.iter().any(|name| name.contains(at))
        });
        if pressed {
            self.ready = self.since.is_some_and(|since| now - since >= TAP);
        }
        // A finger that lifts leaves no pointer, and that isn't pointing elsewhere.
        self.tapped &= over || at.is_none();
        let wide = over || self.tapped || focused || picking;
        self.since = wide.then(|| self.since.unwrap_or(now));
        self.stretch.go(if wide { 1.0 } else { 0.0 }, ui);
        let open = self.stretch.now(ctx);
        let pill = place(self.tall(ctx));

        let mut chosen = None;
        let mut named = Vec::new();
        egui::Area::new(egui::Id::unique("themespace-minimized"))
            .order(egui::Order::Foreground)
            .fixed_pos(pill.min)
            .constrain(false)
            .show(ctx, |ui| {
                ui.allocate_exact_size(pill.size(), Sense::hover());
                let look = ui.visuals();
                let line = look.widgets.noninteractive.bg_stroke;
                let back = egui::Frame::new()
                    .fill(look.panel_fill)
                    .stroke(line)
                    .corner_radius(ACROSS / 2.0)
                    .shadow(look.window_shadow);
                ui.painter().add(back.paint(pill.shrink(line.width)));

                let middle = pill.max - egui::Vec2::splat(ACROSS / 2.0);
                let brush = Rect::from_center_size(middle, egui::Vec2::splat(ACROSS));
                let brush = ui.interact(brush, brush_id, Sense::click());
                brush.widget_info(|| WidgetInfo::labeled(Kind::Button, true, "Open theme editor"));
                face(ui.painter(), middle, theme, appearance, ui);
                if brush.has_focus() {
                    let edge = ui.visuals().widgets.active.bg_stroke;
                    ui.painter().circle_stroke(middle, ACROSS / 2.0 - 1.0, edge);
                }
                if brush.clicked() {
                    // The first tap only shows the buttons.
                    if brush.clicked_by(egui::PointerButton::Primary) && !self.ready {
                        self.tapped = true;
                    } else {
                        chosen = Some(Spot::Open);
                    }
                }
                if open <= 0.0 {
                    return;
                }
                let mut painter = ui.painter().with_clip_rect(pill.shrink(line.width));
                painter.set_opacity(open);
                for spot in Spot::ALL {
                    let center = pos2(middle.x, pill.bottom() - spot.up());
                    let area = Rect::from_center_size(center, egui::Vec2::splat(SPOT));
                    let button = ui.interact(area.intersect(pill), spot.id(), Sense::click());
                    let name = spot.name(picking);
                    button.widget_info(|| WidgetInfo::labeled(Kind::Button, true, name));
                    let on = spot == Spot::Inspect && picking;
                    let lit = button.hovered() || button.has_focus() || on;
                    if lit {
                        painter.circle_filled(center, SPOT / 2.0, look::raised(ui, 0.1));
                    }
                    if button.has_focus() {
                        let edge = ui.visuals().widgets.active.bg_stroke;
                        painter.circle_stroke(center, SPOT / 2.0 - 0.5, edge);
                    }
                    icon::paint(
                        &painter,
                        center,
                        17.0,
                        spot.icon(),
                        ui.visuals().text_color(),
                    );
                    if button.clicked() {
                        chosen = Some(spot);
                    }
                    // Without a pointer to ask with, every button is named.
                    if self.tapped || focused || button.hovered() || on {
                        named.push((spot, center));
                    }
                }
            });

        self.names.clear();
        for (spot, center) in named {
            let at = pos2(pill.left() - 8.0, center.y);
            let (rect, pressed) = name_beside(ctx, spot, at, spot.name(picking), open);
            self.names.push(rect);
            // A finger may land on the name instead.
            if pressed {
                chosen = Some(spot);
            }
        }
        let all = self.names.iter().fold(pill, |all, name| all.union(*name));
        (all, chosen)
    }
}

/// Its name in a small box that ends at `right`.
fn name_beside(
    ctx: &egui::Context,
    spot: Spot,
    right: egui::Pos2,
    name: &str,
    opacity: f32,
) -> (Rect, bool) {
    let shown = egui::Area::new(egui::Id::unique(("themespace-spot-name", spot as u8)))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::RIGHT_CENTER)
        .fixed_pos(right)
        .show(ctx, |ui| {
            ui.multiply_opacity(opacity);
            let mut font = TextStyle::Body.resolve(ui.style());
            font.size *= 0.88;
            let look = ui.visuals();
            let (ink, fill, line) = (look.text_color(), look.window_fill, look.window_stroke);
            let text = ui.painter().layout_no_wrap(name.to_owned(), font, ink);
            let size = text.size() + vec2(16.0, 8.0);
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            let radius = look::corner(ui);
            ui.painter()
                .rect(rect, radius, fill, line, StrokeKind::Inside);
            ui.painter().galley(rect.min + vec2(8.0, 4.0), text, ink);
            response.clicked()
        });
    (shown.response.rect, shown.inner)
}

/// A brush, ringed by the theme being made.
pub(super) fn face(
    painter: &egui::Painter,
    middle: egui::Pos2,
    theme: &Theme,
    appearance: Appearance,
    ui: &Ui,
) {
    let ring = Rect::from_center_size(middle, egui::Vec2::splat(ACROSS - 10.0));
    picture::circle(painter, ring, theme, appearance);
    painter.circle_filled(middle, 18.0, ui.visuals().panel_fill);
    icon::paint(
        painter,
        middle,
        19.0,
        icon::CREATE,
        ui.visuals().text_color(),
    );
}
