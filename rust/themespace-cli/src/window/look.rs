//! The hub's own look, made from whichever theme it wears.
use std::{f32::consts::FRAC_PI_4, sync::Arc};

use eframe::egui::{
    Color32, CornerRadius, FontSelection, Galley, Painter, Pos2, Rect, RichText, Shape, Stroke,
    StrokeKind, TextWrapMode, Ui, Vec2, WidgetText, pos2, vec2,
};
use themespace::{Appearance, Color, Settings, Theme};
use themespace_egui::color32;

/// Until it's given a theme.
pub fn own() -> Theme {
    Theme::from_json(include_str!("hub.theme.json")).expect("a test reads it")
}

#[derive(Clone, Copy)]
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
    let half = vec2(rect.width() / 2.0, rect.height());
    let (l, r) = (
        CornerRadius {
            nw: 9,
            sw: 9,
            ..CornerRadius::ZERO
        },
        CornerRadius {
            ne: 9,
            se: 9,
            ..CornerRadius::ZERO
        },
    );
    for (theme, appearance, x, corners) in [
        (light, Appearance::Light, 0.0, l),
        (dark, Appearance::Dark, half.x, r),
    ] {
        let area = Rect::from_min_size(rect.min + vec2(x, 0.0), half);
        let colors = theme.colors(theme.nearest(appearance));
        let c = colors.expect("a theme has the nearest");
        painter.rect_filled(area, corners, color32(c.background));
        for (y, w, h, color) in [
            (0.29, 0.64, 5.0, c.foreground),
            (0.44, 0.42, 5.0, c.muted),
            (0.62, 0.36, 13.0, c.accent),
        ] {
            let at = area.min + vec2(area.width() * 0.17, area.height() * y);
            let bar = Rect::from_min_size(at, vec2(area.width() * w, h));
            painter.rect_filled(bar, h.min(8.0) / 2.0, color32(color));
        }
    }
    // Some are the color of what they're on.
    let edge = Stroke::new(1.0, Color32::from_gray(128).gamma_multiply(0.3));
    painter.rect_stroke(rect, 9, edge, StrokeKind::Inside);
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

pub fn settings_icon(painter: &Painter, at: Pos2, color: Color32, behind: Color32) {
    let stroke = Stroke::new(1.7, color);
    for (y, knob) in [(-4.5, 3.5), (4.5, -3.5)] {
        painter.hline(at.x - 9.0..=at.x + 9.0, at.y + y, stroke);
        painter.circle(at + vec2(knob, y), 3.0, behind, stroke);
    }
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
    painter.rect_filled(
        left,
        CornerRadius {
            nw: 6,
            sw: 6,
            ..CornerRadius::ZERO
        },
        look.accent,
    );
    painter.rect_filled(
        right,
        CornerRadius {
            ne: 6,
            se: 6,
            ..CornerRadius::ZERO
        },
        look.ink,
    );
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
