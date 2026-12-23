//! One theme's own page.
use eframe::egui::{
    Align, FontId, Key as Press, Painter, Pos2, Rect, ScrollArea, Sense, Stroke, StrokeKind,
    TextFormat, Ui, WidgetInfo, pos2, text::LayoutJob, vec2,
};
use themespace::{Appearance, Colors, Theme, hub::Pair};
use themespace_egui::color32;

use super::{
    Act, Look, Window,
    look::{self, Key, line, write, write_middle},
    themes::{Library, letter},
    waiting::{has, only},
};

const SIDE: f32 = 18.0;
const SAMPLE: f32 = 360.0;
const MODES: [(Appearance, &str); 2] = [(Appearance::Light, "light"), (Appearance::Dark, "dark")];

impl Window {
    pub(super) fn theme_page(
        &self,
        ui: &mut Ui,
        theme: &Theme,
        library: &mut Library,
        look: &Look,
    ) -> Option<Act> {
        let mut act = None;
        let scroll = ScrollArea::vertical().id_salt(("theme", &theme.id));
        scroll.auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let width = ui.available_width() - SIDE * 2.0;
            let top = ui.allocate_exact_size(vec2(width, 60.0), Sense::hover()).0;
            let (left, right) = (top.left() + SIDE, top.left() + SIDE + width);
            let wide = look::key_width(ui, "All themes") + 14.0;
            let back = Rect::from_min_size(pos2(left, top.top() + 14.0), vec2(wide, 34.0));
            let button = look::key(ui, back, "", "All themes", Key::Plain, look);
            let middle = back.center().y - 1.5;
            look::back(ui.painter(), pos2(back.left() + 15.0, middle), look.ink);
            let text = line(ui, "All themes", 13.5, true, look.ink, wide);
            write(ui.painter(), pos2(back.left() + 26.0, middle), text);
            let escape = ui.memory(|m| m.focused().is_none()) && !popup(ui);
            if button.clicked() || escape && ui.input(|i| i.key_pressed(Press::Escape)) {
                library.open = None;
                library.settled();
            }
            let kinds = ["Mail", "Code"];
            let segment = Rect::from_min_size(pos2(right - 118.0, back.top()), vec2(118.0, 34.0));
            if let Some(i) = look::segment(ui, segment, &kinds, library.code as usize, look) {
                library.code = i == 1;
            }

            let beside = width > 720.0;
            let start = pos2(left, top.bottom());
            let info = 260.0;
            let across = if beside { width - info - 22.0 } else { width };
            let mut y = start.y;
            let mut side_y = start.y;
            if !beside {
                y = self.about(ui, pos2(left, y), width, theme, look, &mut act) + 14.0;
            }
            let sample = Rect::from_min_size(
                pos2(left, y),
                vec2(across, SAMPLE + if across < 420.0 { 50.0 } else { 0.0 }),
            );
            self.sample(ui, sample, theme, library, look);
            y = sample.bottom() + 5.0;
            y = self.colors(ui, pos2(left, y), across, theme, look, &mut act);
            if beside {
                let at = pos2(right - info, side_y);
                side_y = self.about(ui, at, info, theme, look, &mut act);
                side_y = self.wearers(ui, pos2(at.x, side_y), info, theme, look);
            } else {
                y = self.wearers(ui, pos2(left, y), width, theme, look);
            }
            ui.add_space(y.max(side_y) - top.bottom() + 40.0);
            let title = line(ui, "More like this", 16.0, true, look.ink, width);
            write(ui.painter(), pos2(left, y.max(side_y) + 18.0), title);
            let did = self.like(ui, theme, library, look);
            act = act.take().or(did);
            ui.add_space(24.0 + self.changes.height);
        });
        act
    }

    /// Its name, and what to do with it. Where it ends.
    fn about(
        &self,
        ui: &Ui,
        at: Pos2,
        width: f32,
        theme: &Theme,
        look: &Look,
        act: &mut Option<Act>,
    ) -> f32 {
        let name = &theme.name;
        let title = LayoutJob::simple(name.clone(), FontId::proportional(26.0), look.ink, width);
        let mut title = title;
        for section in &mut title.sections {
            section.format.coords.push(b"wght", 650.0);
        }
        let title = ui.painter().layout_job(title);
        let mut y = at.y + title.size().y;
        ui.painter().galley(at, title, look.ink);
        let modes = match only(theme) {
            None => "Light and dark",
            Some(Appearance::Light) => "Light only",
            Some(Appearance::Dark) => "Dark only",
        };
        let by = format!("{}. {modes}", self.by(theme));
        write(
            ui.painter(),
            pos2(at.x, y + 11.0),
            line(ui, &by, 13.5, false, look.quiet, width),
        );
        y += 34.0;
        let previewing = self.preview.as_ref().is_some_and(|t| t.id == theme.id);
        let (preview, kind) = match previewing {
            true => ("Stop previewing", Key::On),
            false => ("Preview", Key::Plain),
        };
        if !self.board.apps.is_empty() {
            let area = Rect::from_min_size(pos2(at.x, y), vec2(width, 42.0));
            let put_on = look::key(ui, area, "Put on…", "Put on", Key::Accent, look);
            *act = act.take().or(self.put_on_menu(&put_on, theme));
            y += 50.0;
        }
        let area = Rect::from_min_size(pos2(at.x, y), vec2(width, 42.0));
        if look::key(ui, area, preview, preview, kind, look).clicked() {
            let theme = (!previewing).then(|| Box::new(theme.clone()));
            *act = Some(Act::Preview(theme));
        }
        y += 52.0;
        let (copy, link) = self.copies(theme);
        let mut x = at.x;
        for (i, (what, text, said)) in [Some(copy), link].into_iter().flatten().enumerate() {
            let short = match (i, self.now.settings.code(&theme.id)) {
                (0, Some(_)) => format!("Code {text}"),
                (0, None) => "Copy JSON".to_owned(),
                _ => "Copy link".to_owned(),
            };
            let label = line(ui, &short, 13.0, true, look.ink, width);
            let area = Rect::from_min_size(pos2(x, y), vec2(label.size().x + 36.0, 32.0));
            let button = look::icon_button(
                ui,
                area,
                &what,
                look.ink,
                look.board,
                look,
                |painter, _, color| {
                    let icon = area.left_center() + vec2(13.0, 0.0);
                    match i {
                        0 => look::copy_icon(painter, icon, color),
                        _ => look::share_icon(painter, icon, color),
                    }
                    write(painter, area.left_center() + vec2(28.0, 0.0), label);
                },
            );
            if button.clicked() {
                *act = Some(Act::Copy(text, said));
            }
            x = area.right() + 4.0;
        }
        y + 40.0
    }

    fn wearers(&self, ui: &Ui, at: Pos2, width: f32, theme: &Theme, look: &Look) -> f32 {
        let mut y = at.y;
        let pair = Pair {
            light: theme.clone(),
            dark: theme.clone(),
        };
        for (appearance, mode) in MODES {
            y += 18.0;
            let icon = pos2(at.x + 8.0, y);
            match appearance {
                Appearance::Light => look::sun(ui.painter(), icon, look.ink),
                Appearance::Dark => look::moon(ui.painter(), icon, look.ink, look.board),
            }
            let title = line(
                ui,
                &format!("Worn in {mode} mode"),
                14.0,
                true,
                look.ink,
                width,
            );
            write(ui.painter(), pos2(at.x + 23.0, y), title);
            y += 16.0;
            let ids = self.wearing(theme, appearance);
            if ids.is_empty() {
                let text = match has(theme, appearance) {
                    true => "Nothing yet.".to_owned(),
                    false => format!("It has no {mode} version."),
                };
                let text = line(ui, &text, 13.5, false, look.quiet, width);
                write(ui.painter(), pos2(at.x, y + 10.0), text);
                y += 24.0;
                continue;
            }
            for id in ids {
                let row = Rect::from_min_size(pos2(at.x, y), vec2(width, 34.0));
                ui.painter()
                    .rect_filled(row.translate(vec2(0.0, 3.0)), 9, look.side);
                ui.painter().rect_filled(row, 9, look.plate);
                let apps = self.apps_of(&id);
                let shown = apps.len().min(4);
                let start = row.right() - 12.0 - shown as f32 * 18.0;
                for (i, app) in apps.iter().take(shown).enumerate() {
                    let at = pos2(start + 9.0 + i as f32 * 18.0, row.center().y);
                    let colors = look::face(Some(&pair), appearance, look);
                    letter(ui, ui.painter(), at, 17.0, app, colors);
                }
                let mut room = start - row.left() - 18.0;
                if self.changes.pairs.contains_key(&id) {
                    let trying = line(ui, "Trying", 12.5, false, look.quiet, 60.0);
                    room -= trying.size().x + 10.0;
                    let at = pos2(start - trying.size().x - 9.0, row.center().y);
                    write(ui.painter(), at, trying);
                }
                let name = line(ui, &self.title(&id), 13.5, true, look.ink, room);
                write(ui.painter(), row.left_center() + vec2(11.0, 0.0), name);
                y = row.bottom() + 8.0;
            }
        }
        y + 8.0
    }

    fn colors(
        &self,
        ui: &Ui,
        at: Pos2,
        width: f32,
        theme: &Theme,
        look: &Look,
        act: &mut Option<Act>,
    ) -> f32 {
        let mut y = at.y + 30.0;
        let used = write(
            ui.painter(),
            pos2(at.x, y),
            line(ui, "Colors", 16.0, true, look.ink, width),
        );
        let how = line(ui, "Click one to copy it", 13.0, false, look.quiet, width);
        write(ui.painter(), pos2(at.x + used + 9.0, y + 1.0), how);
        y += 18.0;
        let each = (width - 22.0) / 8.0;
        for (appearance, mode) in MODES {
            let Some(c) = theme.colors(appearance) else {
                continue;
            };
            let icon = pos2(at.x + 8.0, y + 20.0);
            match appearance {
                Appearance::Light => look::sun(ui.painter(), icon, look.ink),
                Appearance::Dark => look::moon(ui.painter(), icon, look.ink, look.board),
            }
            let row = Rect::from_min_size(pos2(at.x + 22.0, y), vec2(width - 22.0, 40.0));
            for (i, (color, name)) in parts(&c).into_iter().enumerate() {
                let area = Rect::from_min_size(
                    row.min + vec2(i as f32 * each, 0.0),
                    vec2(each, row.height()),
                );
                let (first, last) = look::halves(9);
                let corners = match i {
                    0 => first,
                    7 => last,
                    _ => 0.into(),
                };
                let id = ui.scope_id().with((mode, name));
                let response = ui.interact(area, id, Sense::click());
                let lower = name.to_lowercase();
                let label = format!("Copy the {mode} {lower} color, {color}");
                response
                    .widget_info(|| WidgetInfo::labeled(eframe::egui::Role::Button, true, &label));
                ui.painter().rect_filled(area, corners, color32(color));
                if response.hovered() || response.has_focus() {
                    let ink = color32(color.readable_text());
                    let edge = Stroke::new(2.0, ink);
                    ui.painter()
                        .rect_stroke(area.shrink(3.0), 6, edge, StrokeKind::Inside);
                }
                if response.clicked() {
                    *act = Some(Act::Copy(color.to_string(), format!("Copied {color}.")));
                }
                response.on_hover_text(format!("{name}: {color}"));
            }
            let edge = Stroke::new(1.0, look.ink.gamma_multiply(0.14));
            ui.painter().rect_stroke(row, 9, edge, StrokeKind::Inside);
            y += 45.0;
        }
        let room = each > 48.0;
        if let Some(c) = theme.colors(theme.default_appearance()).filter(|_| room) {
            for (i, (_, name)) in parts(&c).into_iter().enumerate() {
                let middle = pos2(at.x + 22.0 + (i as f32 + 0.5) * each, y + 8.0);
                let name = line(ui, name, 12.0, false, look.quiet, each - 2.0);
                write_middle(ui.painter(), middle, name);
            }
        }
        y + if room { 22.0 } else { 4.0 }
    }

    /// A made-up app in it, light on the left and dark on the right.
    fn sample(&self, ui: &Ui, at: Rect, theme: &Theme, library: &mut Library, look: &Look) {
        ui.painter()
            .rect_filled(at.translate(vec2(0.0, 5.0)), 12, look.side);
        let (light, dark) = (
            theme.colors(Appearance::Light),
            theme.colors(Appearance::Dark),
        );
        let (Some(light), Some(dark)) = (&light, &dark) else {
            if let Some(c) = light.as_ref().or(dark.as_ref()) {
                app(ui, ui.painter(), at, c, library.code);
            }
            return;
        };
        let response = ui.interact(at, ui.scope_id().with("cut"), Sense::click_and_drag());
        let mut cut = library.cut.unwrap_or(0.5);
        if let Some(pointer) = response.interact_pointer_pos() {
            cut = (pointer.x - at.left()) / at.width();
        }
        if response.has_focus() {
            let (less, more) = ui.input(|i| {
                (
                    i.num_presses(Press::ArrowLeft),
                    i.num_presses(Press::ArrowRight),
                )
            });
            cut += 0.05 * (more as f32 - less as f32);
            ui.memory_mut(|m| {
                let keep = eframe::egui::EventFilter {
                    horizontal_arrows: true,
                    ..Default::default()
                };
                m.set_focus_lock_filter(response.id, keep);
            });
        }
        let cut = cut.clamp(0.0, 1.0);
        library.cut = Some(cut);
        response.widget_info(|| {
            WidgetInfo::slider(
                true,
                f64::from(cut * 100.0),
                "How much of the light version to show",
            )
        });
        let x = at.left() + at.width() * cut;
        let clip = ui.clip_rect();
        let left = ui
            .painter()
            .with_clip_rect(clip.intersect(at.with_max_x(x)));
        app(ui, &left, at, light, library.code);
        let right = ui
            .painter()
            .with_clip_rect(clip.intersect(at.with_min_x(x)));
        app(ui, &right, at, dark, library.code);
        let painter = ui.painter();
        painter.vline(x, at.y_range(), Stroke::new(4.0, look.accent));
        let handle = pos2(
            x.clamp(at.left() + 32.0, at.right() - 32.0),
            at.bottom() - 30.0,
        );
        let handle = Rect::from_center_size(handle, vec2(58.0, 30.0));
        painter.rect_filled(handle.translate(vec2(0.0, 3.0)), 9, look.accent_side);
        painter.rect_filled(handle, 9, look.accent);
        let middle = handle.center();
        look::sun(painter, middle - vec2(13.0, 0.0), look.on_accent);
        look::moon(
            painter,
            middle + vec2(12.0, 0.0),
            look.on_accent,
            look.accent,
        );
        if response.has_focus() {
            look::focus(painter, handle, look);
        }
        response.on_hover_cursor(eframe::egui::CursorIcon::ResizeHorizontal);
    }
}

fn popup(ui: &Ui) -> bool {
    eframe::egui::Popup::is_any_open(ui.ctx())
}

fn parts(c: &Colors) -> [(themespace::Color, &'static str); 8] {
    [
        (c.background, "Page"),
        (c.surface, "Panel"),
        (c.foreground, "Text"),
        (c.muted, "Quiet"),
        (c.accent, "Accent"),
        (c.success, "Good"),
        (c.warning, "Careful"),
        (c.error, "Problem"),
    ]
}

/// A made-up app: a mail window or a code editor.
fn app(ui: &Ui, painter: &Painter, at: Rect, c: &Colors, code: bool) {
    let [ink, quiet, accent, panel] = [c.foreground, c.muted, c.accent, c.surface].map(color32);
    let text = |text: &str, size: f32, bold: bool, color| line(ui, text, size, bold, color, 600.0);
    painter.rect_filled(at, 12, color32(c.background));
    let bar = at.with_max_y(at.top() + 36.0);
    let round = |nw, ne, sw| eframe::egui::CornerRadius { nw, ne, sw, se: 0 };
    painter.rect_filled(bar, round(12, 12, 0), panel);
    let title = if code { "hike.js" } else { "Mail" };
    write(
        painter,
        bar.left_center() + vec2(14.0, 0.0),
        text(title, 13.0, true, ink),
    );
    let narrow = at.width() < 420.0;
    let side = if narrow { 0.0 } else { 150.0 };
    if !narrow {
        let nav = Rect::from_min_max(bar.left_bottom(), pos2(at.left() + side, at.bottom()));
        painter.rect_filled(
            nav,
            round(0, 0, 12),
            color32(c.surface.mix(c.background, 0.45)),
        );
        let (rows, now) = match code {
            true => (["index.html", "hike.js", "map.js", "style.css"], 1),
            false => (["Inbox", "Drafts", "Sent", "Archive"], 0),
        };
        for (i, name) in rows.into_iter().enumerate() {
            let row = Rect::from_min_size(
                nav.min + vec2(8.0, 10.0 + i as f32 * 28.0),
                vec2(side - 16.0, 27.0),
            );
            let color = match i == now {
                true => {
                    painter.rect_filled(row, 7, color32(c.accent_fill));
                    color32(c.accent_foreground)
                }
                false => quiet,
            };
            let name = text(name, 13.0, i == now, color);
            write(painter, row.left_center() + vec2(9.0, 0.0), name);
        }
    }
    let main = Rect::from_min_max(
        pos2(at.left() + side + 22.0, bar.bottom() + 18.0),
        at.max - vec2(20.0, 16.0),
    );
    if code {
        return code_sample(painter, main.min, c);
    }
    write(
        painter,
        main.min + vec2(0.0, 13.0),
        text("Saturday's hike", 20.0, true, ink),
    );
    write(
        painter,
        main.min + vec2(0.0, 37.0),
        text("Nora Lind, 9:12", 13.0, false, quiet),
    );
    let mut job = LayoutJob::default();
    job.wrap.max_width = main.width().min(470.0);
    for (words, color) in [
        (
            "The weather looks good until four. I put the route and the train times below. ",
            ink,
        ),
        ("See the map", accent),
        (" if you want the short way down.", ink),
    ] {
        let format = TextFormat {
            valign: Align::Center,
            line_height: Some(19.0),
            ..TextFormat::simple(FontId::proportional(13.0), color)
        };
        job.append(words, 0.0, format);
    }
    let words = painter.layout_job(job);
    let mut y = main.top() + 58.0 + words.size().y + 10.0;
    painter.galley(main.min + vec2(0.0, 58.0), words, ink);
    for (name, state, color) in [
        ("Route.pdf", "Saved", c.success),
        ("Train times", "Changed", c.warning),
        ("Photos.zip", "Too big", c.error),
    ] {
        let row = Rect::from_min_size(pos2(main.left(), y), vec2(main.width().min(330.0), 34.0));
        painter.rect_filled(row, 8, panel);
        painter.circle_filled(row.left_center() + vec2(16.0, 0.0), 4.5, color32(color));
        write(
            painter,
            row.left_center() + vec2(29.0, 0.0),
            text(name, 13.0, false, ink),
        );
        let state = text(state, 13.0, false, color32(color));
        write(
            painter,
            row.right_center() - vec2(12.0 + state.size().x, 0.0),
            state,
        );
        y += 41.0;
    }
    let mut x = main.left();
    for (name, back, ink) in [
        ("Reply", c.accent_fill, c.accent_foreground),
        ("Forward", c.surface, c.foreground),
    ] {
        let name = text(name, 13.0, true, color32(ink));
        let button = Rect::from_min_size(pos2(x, y + 6.0), vec2(name.size().x + 28.0, 32.0));
        painter.rect_filled(button, 8, color32(back));
        write_middle(painter, button.center(), name);
        x = button.right() + 8.0;
    }
}

fn code_sample(painter: &Painter, at: Pos2, c: &Colors) {
    let (key, name, string) = (c.syntax_keyword, c.syntax_function, c.syntax_string);
    let (number, note, ink) = (c.syntax_number, c.syntax_comment, c.foreground);
    let lines: [&[(&str, themespace::Color)]; 11] = [
        &[("// How long will the walk take?", note)],
        &[
            ("import", key),
            (" { route } ", ink),
            ("from", key),
            (" './map.js'", string),
        ],
        &[],
        &[("function", key), (" hours", name), ("(km, climb) {", ink)],
        &[("  const", key), (" pace = ", ink), ("4.5", number)],
        &[
            ("  return", key),
            (" km / pace + climb / ", ink),
            ("600", number),
        ],
        &[("}", ink)],
        &[],
        &[
            ("const", key),
            (" day = ", ink),
            ("hours", name),
            ("(route.km, route.climb)", ink),
        ],
        &[
            ("console.", ink),
            ("log", name),
            ("(", ink),
            ("'Home by'", string),
            (", ", ink),
            ("9", number),
            (" + day)", ink),
        ],
        &[],
    ];
    let font = FontId::monospace(13.0);
    for (i, parts) in lines.iter().take(10).enumerate() {
        let mut job = LayoutJob::default();
        let format = |color| TextFormat::simple(font.clone(), color32(color));
        job.append(&format!("{:<4}", i + 1), 0.0, format(c.muted));
        for (text, color) in *parts {
            job.append(text, 0.0, format(*color));
        }
        let row = painter.layout_job(job);
        painter.galley(at + vec2(0.0, i as f32 * 23.0), row, color32(ink));
    }
}
