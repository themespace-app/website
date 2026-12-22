//! The small parts the panel is built from.
use egui::{
    Align, Atom, Button, Color32, CornerRadius, Frame, Layout, Margin, Rect, Response, RichText,
    Role as Kind, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, TextStyle, Ui, UiBuilder, Vec2,
    WidgetInfo, vec2,
};
use themespace::Colors;

use crate::{
    color32,
    icon::{self, Icon},
};

/// Room for a field, so what stands beside it lines up with its middle.
pub(crate) const LINE: f32 = 32.0;
/// The scroll bar sits in a window's margin, not on what it scrolls.
const BAR: f32 = 14.0;

/// What something is on the left, and what to do about it on the right.
pub(crate) fn line(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let size = vec2(ui.available_width(), LINE);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_height(LINE);
        content(ui);
    });
}

/// What a window ends with, its main button last.
pub(crate) fn actions(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    line(ui, |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), content);
    });
}

/// Scrolls what's taller than `height`. `fill` takes the height up either way.
pub(crate) fn scroll<R>(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    height: f32,
    fill: bool,
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = ui.available_width();
    let wide = Rect::from_min_size(ui.cursor().min, vec2(width + BAR, height));
    let mut inner = ui.new_child(UiBuilder::new().max_rect(wide));
    let scrolled = ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, !fill])
        .max_height(height)
        .show(&mut inner, |ui| {
            ui.set_max_width(width);
            content(ui)
        });
    let used = match fill {
        true => height,
        false => scrolled.content_size.y.min(height),
    };
    ui.allocate_space(vec2(width, used));
    scrolled.inner
}

/// The page's colour, moved a little toward the text's.
pub(crate) fn raised(ui: &Ui, amount: f32) -> Color32 {
    let visuals = ui.visuals();
    visuals
        .panel_fill
        .lerp_to_gamma(visuals.text_color(), amount)
}

/// Cards and dialogs are a little rounder than the buttons in them.
pub(crate) fn corner(ui: &Ui) -> CornerRadius {
    match ui.visuals().widgets.inactive.corner_radius.nw {
        0 => CornerRadius::ZERO,
        radius => CornerRadius::same(radius.saturating_add(4).min(16)),
    }
}

/// egui has no bold. A font with weights, such as Inter's variable one, shows this.
pub(crate) fn strong(text: impl Into<String>) -> RichText {
    RichText::new(text).strong().variation(b"wght", 600.0)
}

pub(crate) fn heading(ui: &mut Ui, text: &str) -> Response {
    let size = TextStyle::Body.resolve(ui.style()).size * 1.1;
    ui.label(strong(text).size(size))
}

pub(crate) fn quiet(ui: &mut Ui, text: &str) -> Response {
    let size = TextStyle::Body.resolve(ui.style()).size * 0.88;
    ui.label(RichText::new(text).size(size).weak())
}

fn picture(icon: Icon) -> Atom<'static> {
    Atom::paint(Vec2::splat(15.0), move |ui, args| {
        icon::paint(
            ui.painter(),
            args.rect.center(),
            15.0,
            icon,
            args.fallback_text_color,
        );
    })
}

pub(crate) fn button(icon: Icon, text: &str) -> Button<'_> {
    Button::new((picture(icon), text)).gap(6.0)
}

/// The button that goes on with what someone started.
pub(crate) fn primary<'a>(colors: &Colors, icon: Icon, text: &'a str) -> Button<'a> {
    let ink = color32(colors.accent_foreground);
    let paint = Atom::paint(
        Vec2::splat(15.0),
        move |ui: &Ui, args: egui::AtomPaintArgs| {
            let ink = ink.gamma_multiply(ui.opacity());
            icon::paint(ui.painter(), args.rect.center(), 15.0, icon, ink);
        },
    );
    Button::new((paint, RichText::new(text).color(ink)))
        .gap(6.0)
        .fill(color32(colors.accent_fill))
        .stroke(Stroke::NONE)
}

/// The same without an icon.
pub(crate) fn primary_words<'a>(colors: &Colors, text: &'a str) -> Button<'a> {
    Button::new(RichText::new(text).color(color32(colors.accent_foreground)))
        .fill(color32(colors.accent_fill))
        .stroke(Stroke::NONE)
}

/// Only an icon. `hint` says what it does, and `name` also to what.
pub(crate) fn icon_button(ui: &mut Ui, icon: Icon, hint: &str, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(23.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Kind::Button, ui.is_enabled(), name));
    let lit = response.hovered() || response.has_focus();
    if lit {
        let radius = ui.visuals().widgets.inactive.corner_radius;
        ui.painter().rect_filled(rect, radius, raised(ui, 0.1));
    }
    if response.has_focus() {
        let edge = ui.visuals().widgets.active.bg_stroke;
        let radius = ui.visuals().widgets.inactive.corner_radius;
        ui.painter()
            .rect_stroke(rect, radius, edge, StrokeKind::Inside);
    }
    let color = match lit {
        true => ui.visuals().text_color(),
        false => ui.visuals().weak_text_color(),
    };
    icon::paint(ui.painter(), rect.center(), 15.0, icon, color);
    response.on_hover_text(hint)
}

pub(crate) fn field<'a>(ui: &Ui, text: &'a mut String) -> TextEdit<'a> {
    TextEdit::singleline(text)
        .margin(Margin::symmetric(10, 7))
        .background_color(raised(ui, 0.04))
}

/// A row of choices, one of them in use.
pub(crate) fn choice(ui: &mut Ui, selected: bool, text: &str) -> Response {
    let fill = match selected {
        true => raised(ui, 0.12),
        false => Color32::TRANSPARENT,
    };
    let color = match selected {
        true => ui.visuals().text_color(),
        false => ui.visuals().weak_text_color(),
    };
    let button = Button::new(RichText::new(text).color(color))
        .fill(fill)
        .stroke(Stroke::NONE);
    let response = ui.add(button);
    response.widget_info(|| WidgetInfo::selected(Kind::Button, ui.is_enabled(), selected, text));
    if response.has_focus() {
        let edge = ui.visuals().widgets.active.bg_stroke;
        let radius = ui.visuals().widgets.inactive.corner_radius;
        ui.painter()
            .rect_stroke(response.rect, radius, edge, StrokeKind::Inside);
    }
    response
}

/// Its name, then the switch. Either can be clicked.
pub(crate) fn switch(ui: &mut Ui, colors: &Colors, on: &mut bool, name: &str) -> Response {
    let words = egui::WidgetText::from(name);
    let words = words.into_galley(ui, None, f32::INFINITY, TextStyle::Body);
    let size = vec2(words.size().x + 8.0 + 34.0, words.size().y.max(20.0));
    let (whole, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::selected(Kind::CheckBox, ui.is_enabled(), *on, name));
    let top = whole.center().y - words.size().y / 2.0;
    let color = ui.visuals().text_color();
    ui.painter()
        .galley(egui::pos2(whole.left(), top), words, color);
    paint_switch(ui, colors, &response, *on);
    response
}

/// Only the switch, where its name is already beside it.
pub(crate) fn bare_switch(ui: &mut Ui, colors: &Colors, on: &mut bool, name: &str) -> Response {
    let (_, mut response) = ui.allocate_exact_size(vec2(34.0, 20.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::selected(Kind::CheckBox, ui.is_enabled(), *on, name));
    paint_switch(ui, colors, &response, *on);
    response
}

/// At the right of `response`.
fn paint_switch(ui: &Ui, colors: &Colors, response: &Response, on: bool) {
    let whole = response.rect;
    let middle = egui::pos2(whole.right() - 17.0, whole.center().y);
    let rect = egui::Rect::from_center_size(middle, vec2(34.0, 20.0));
    let how = ui.ctx().animate_bool_responsive(response.id, on);
    let off = raised(ui, 0.18);
    let fill = off.lerp_to_gamma(color32(colors.accent_fill), how);
    ui.painter().rect_filled(rect, 10.0, fill);
    if response.has_focus() {
        let edge = ui.visuals().widgets.active.bg_stroke;
        ui.painter()
            .rect_stroke(rect.expand(2.0), 12.0, edge, StrokeKind::Inside);
    }
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, how);
    let knob = color32(colors.foreground).lerp_to_gamma(color32(colors.accent_foreground), how);
    ui.painter()
        .circle_filled(egui::pos2(x, rect.center().y), 7.0, knob);
}

/// A quiet outline around things that belong together.
pub(crate) fn card(ui: &Ui) -> Frame {
    Frame::new()
        .fill(raised(ui, 0.02))
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(corner(ui))
}

/// A line with words in the middle of it.
pub(crate) fn divider(ui: &mut Ui, text: &str) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 18.0), Sense::hover());
    let size = TextStyle::Body.resolve(ui.style()).size * 0.82;
    let words = egui::WidgetText::from(RichText::new(text).size(size).weak());
    let words = words.into_galley(ui, None, width, TextStyle::Body);
    let gap = words.size().x / 2.0 + 14.0;
    let line = ui.visuals().widgets.noninteractive.bg_stroke;
    let (middle, y) = (rect.center(), rect.center().y);
    ui.painter().hline(rect.left()..=middle.x - gap, y, line);
    ui.painter().hline(middle.x + gap..=rect.right(), y, line);
    let color = ui.visuals().weak_text_color();
    ui.painter()
        .galley(middle - words.size() / 2.0, words, color);
}
