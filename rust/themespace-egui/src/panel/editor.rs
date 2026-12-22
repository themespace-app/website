//! Making a theme while the app wears it.
use super::minimized::{self, ACROSS, Glide, Minimized, Spot};
use super::*;

const WIDTH: f32 = 400.0;
/// Between the editor and the edges of the app's window.
const MARGIN: f32 = 16.0;
/// How long it takes to grow from the circle, or shrink to it.
const GROWING: f64 = 0.22;

/// How much of the app's window the editor takes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum View {
    Corner,
    /// A circle in the corner, wherever it was dragged.
    Minimized,
    Full,
}

#[derive(Clone, Debug)]
pub(super) struct Editor {
    draft: Draft,
    appearance: Appearance,
    /// Every colour, instead of the eight most come from.
    advanced: bool,
    /// The colour codes being typed.
    hex: BTreeMap<&'static str, String>,
    view: View,
    /// How far it was dragged from the corner.
    moved: egui::Vec2,
    /// The same when this drag began.
    grabbed: egui::Vec2,
    height: f32,
    /// How far it has grown from the circle.
    grown: Glide,
    minimized: Minimized,
    /// A colour that was just picked in the app, to scroll to.
    reveal: Option<&'static str>,
    /// What the app shows meanwhile.
    pub worn: Option<Settings>,
    #[cfg(feature = "files")]
    image: Option<Waiting<Option<Vec<u8>>>>,
}

impl Editor {
    pub fn new(draft: Draft, shown: Appearance) -> Self {
        let appearance = match draft.theme().palette(shown) {
            Some(_) => shown,
            None => draft.theme().default_appearance(),
        };
        Self {
            draft,
            appearance,
            advanced: false,
            hex: BTreeMap::new(),
            view: View::Corner,
            moved: egui::Vec2::ZERO,
            grabbed: egui::Vec2::ZERO,
            height: 0.0,
            grown: Glide::at_rest(1.0, GROWING),
            minimized: Minimized::default(),
            reveal: None,
            worn: None,
            #[cfg(feature = "files")]
            image: None,
        }
    }

    fn show(&mut self, view: View, ui: &Ui) {
        if view == View::Minimized {
            self.minimized = Minimized::default();
        }
        if view == View::Full || self.view == View::Full {
            // The page has no corner to grow from.
            let grown = if view == View::Minimized { 0.0 } else { 1.0 };
            self.grown = Glide::at_rest(grown, GROWING);
        } else {
            self.grown
                .go(if view == View::Minimized { 0.0 } else { 1.0 }, ui);
        }
        self.view = view;
    }

    fn title(&self) -> &'static str {
        match self.draft.is_edit() {
            true => "Edit theme",
            false => "Create theme",
        }
    }

    /// The app's settings, if this theme were in use.
    pub fn settings(&self, settings: &Settings) -> Settings {
        let mut settings = settings.clone();
        let mut theme = self.draft.theme().clone();
        theme.id = "themespace-draft".to_owned();
        let id = settings.insert(theme, None);
        settings.choose_for(&id, self.appearance);
        settings.mode = match self.appearance {
            Appearance::Light => Mode::Light,
            Appearance::Dark => Mode::Dark,
        };
        settings
    }
}

/// What was done with the editor's buttons.
#[derive(Default)]
struct Done {
    cancel: bool,
    save: bool,
}

impl AppearancePanel {
    pub(super) fn editor_window(&mut self, ui: &Ui, settings: &mut Settings, colors: &Colors) {
        let Some(mut editor) = self.editor.take() else {
            return;
        };
        let ctx = ui.ctx();
        let inspector = ctx.plugin_or_default::<Inspector>();
        if let Some(shade) = inspector.lock().picked.take() {
            editor.advanced |= ROLES.iter().all(|role| role.name() != shade.name);
            editor.reveal = Some(shade.name);
            editor.show(View::Corner, ui);
        }
        let (view, screen) = (editor.view, ctx.content_rect());
        let full = view == View::Full;
        let grown = editor.grown.now(ctx);
        if !full && grown == 0.0 {
            return self.minimized(ui, settings, editor);
        }
        let mut frame = egui::Frame::new();
        if full {
            frame = frame.fill(ui.visuals().panel_fill);
        } else {
            frame = frame
                .fill(ui.visuals().panel_fill)
                .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                .corner_radius(look::corner(ui))
                .shadow(ui.visuals().window_shadow);
        }
        let area = egui::Area::new(egui::Id::unique("themespace-editor"))
            // Over the app's own windows too.
            .order(egui::Order::Foreground);
        let corner = screen.max - egui::Vec2::splat(MARGIN) + editor.moved * grown;
        let area = if full {
            area.fixed_pos(screen.min)
        } else {
            area.pivot(egui::Align2::RIGHT_BOTTOM).fixed_pos(corner)
        };
        let width = WIDTH.min(screen.width() - MARGIN * 2.0);
        // The whole editor, seen through an opening that grows from the circle.
        let opening = (grown < 1.0).then(|| {
            let small = vec2(ACROSS, editor.minimized.tall(ctx));
            let size = small + (vec2(width, editor.height) - small) * grown;
            Rect::from_min_max(corner - size, corner)
        });
        let mut done = Done::default();
        let drawn = area.show(ctx, |ui| {
            if let Some(opening) = opening {
                let round = f32::from(look::corner(ui).nw);
                let round = ACROSS / 2.0 + (round - ACROSS / 2.0) * grown;
                let back = frame.corner_radius(round);
                ui.painter()
                    .add(back.paint(opening.shrink(frame.stroke.width)));
                let brush = opening.max - egui::Vec2::splat(ACROSS / 2.0);
                let mut painter = ui.painter().clone();
                painter.set_opacity(1.0 - grown);
                let (theme, appearance) = (editor.draft.theme(), editor.appearance);
                minimized::face(&painter, brush, theme, appearance, ui);
                ui.set_clip_rect(opening);
                ui.multiply_opacity(grown);
                // Only its margins are left to draw.
                frame.fill = egui::Color32::TRANSPARENT;
                frame.stroke.color = egui::Color32::TRANSPARENT;
                frame.shadow = egui::Shadow::NONE;
            }
            frame.show(ui, |ui| {
                if full {
                    ui.set_min_size(screen.size());
                    ui.set_max_size(screen.size());
                    self.full_page(ui, &mut editor, colors, &mut done);
                } else {
                    ui.set_width(width);
                    self.corner(ui, &mut editor, colors, &mut done);
                }
            });
        });
        let rect = opening.unwrap_or(drawn.response.rect);
        if !full && opening.is_none() {
            // Dragged past an edge, it stays at that edge.
            let room = (screen.size() - rect.size() - egui::Vec2::splat(MARGIN * 2.0))
                .max(egui::Vec2::ZERO);
            editor.moved = editor.moved.clamp(-room, egui::Vec2::ZERO);
        }
        // It grows up from the corner, which takes knowing its height first.
        let tall = drawn.response.rect.height();
        if editor.view != view || (!full && (editor.height - tall).abs() > 0.5) {
            if !full {
                editor.height = tall;
            }
            ctx.request_discard("the theme editor changed size");
        } else {
            editor.reveal = None;
        }
        watch(ui, rect, &editor, settings);
        self.finish(settings, editor, done);
    }

    fn minimized(&mut self, ui: &Ui, settings: &mut Settings, mut editor: Box<Editor>) {
        let inspector = ui.ctx().plugin_or_default::<Inspector>();
        let picking = inspector.lock().picking;
        let corner = ui.ctx().content_rect().max - egui::Vec2::splat(MARGIN);
        let worn = (editor.draft.theme(), editor.appearance);
        let (rect, spot) = editor.minimized.show(ui, corner, worn, picking);
        let mut done = Done::default();
        match spot {
            Some(Spot::Open) => editor.show(View::Corner, ui),
            Some(Spot::Expand) => {
                editor.show(View::Full, ui);
                inspector.lock().selected = None;
            }
            Some(Spot::Inspect) => {
                let mut inspector = inspector.lock();
                inspector.selected = None;
                match picking {
                    true => inspector.stop(),
                    false => inspector.picking = true,
                }
            }
            Some(Spot::Close) => done.cancel = true,
            None => {}
        }
        if spot.is_some() {
            ui.ctx().request_repaint();
        }
        watch(ui, rect, &editor, settings);
        self.finish(settings, editor, done);
    }

    /// Cancels, saves or goes on.
    fn finish(&mut self, settings: &mut Settings, editor: Box<Editor>, done: Done) {
        if done.cancel {
            self.message = None;
            return;
        }
        if done.save {
            match settings.save(editor.draft.clone()) {
                Ok(id) => {
                    let name = settings.find(&id).map_or("", |t| &t.name);
                    self.message = Some(Message::Done(format!("Saved {name}.")));
                    return;
                }
                Err(error) => self.message = Some(Message::Problem(error.to_string())),
            }
        }
        self.editor = Some(editor);
    }

    /// In the corner of the app's window.
    fn corner(&mut self, ui: &mut Ui, editor: &mut Editor, colors: &Colors, done: &mut Done) {
        let margin = egui::Margin::symmetric(12, 8);
        let bar = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            title_bar(ui, editor, done);
        });
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        let across = bar.response.rect.x_range();
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.painter().hline(across, ui.cursor().top(), line);
        let inside = egui::Margin {
            left: 16,
            right: 16,
            top: 8,
            bottom: 0,
        };
        // Short enough to leave some of the app in view.
        let height = (ui.ctx().content_rect().height() - MARGIN * 2.0 - 120.0).clamp(120.0, 460.0);
        egui::Frame::new().inner_margin(inside).show(ui, |ui| {
            look::scroll(ui, "themespace-edit", height, false, |ui| {
                self.details(ui, editor);
                advanced_line(ui, editor, colors);
                color_rows(ui, editor);
                ui.add_space(8.0);
            });
        });
        ui.painter().hline(across, ui.cursor().top(), line);
        let margin = egui::Margin::symmetric(16, 8);
        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            save_line(ui, editor, colors, done);
        });
    }

    /// Over the whole of the app's window, with room for every colour and a sample.
    fn full_page(&mut self, ui: &mut Ui, editor: &mut Editor, colors: &Colors, done: &mut Done) {
        let screen = ui.max_rect();
        let width = (screen.width() - MARGIN * 3.0).min(980.0);
        let column = Rect::from_center_size(screen.center(), vec2(width, screen.height()));
        let column = column.shrink2(vec2(0.0, MARGIN));
        ui.scope_builder(UiBuilder::new().max_rect(column), |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            title_bar(ui, editor, done);
            ui.add_space(10.0);
            let height = (column.bottom() - ui.cursor().top() - look::LINE - 20.0).max(120.0);
            if width < 720.0 {
                look::scroll(ui, "themespace-edit", height, true, |ui| {
                    self.details(ui, editor);
                    sample(ui, colors);
                    advanced_line(ui, editor, colors);
                    color_rows(ui, editor);
                });
            } else {
                let gap = 40.0;
                let half = vec2((width - gap) / 2.0, height);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    let top = Layout::top_down(Align::Min);
                    ui.allocate_ui_with_layout(half, top, |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        look::scroll(ui, "themespace-edit", height, true, |ui| {
                            self.details(ui, editor);
                            ui.add_space(8.0);
                            sample(ui, colors);
                        });
                    });
                    ui.allocate_ui_with_layout(half, top, |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        advanced_line(ui, editor, colors);
                        let height = height - look::LINE - 6.0;
                        look::scroll(ui, "themespace-colors", height, true, |ui| {
                            color_rows(ui, editor);
                        });
                    });
                });
            }
            ui.add_space(8.0);
            save_line(ui, editor, colors, done);
        });
    }

    /// In place of the panel, in apps that want no windows.
    pub(super) fn edit(&mut self, ui: &mut Ui, settings: &mut Settings, colors: &Colors) {
        let Some(mut editor) = self.editor.take() else {
            return;
        };
        let mut done = Done::default();
        ui.horizontal(|ui| {
            look::heading(ui, editor.title());
            look::quiet(ui, "The app shows it as you go");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                done.cancel = look::icon_button(ui, icon::CLOSE, "Close", "Close").clicked();
            });
        });
        ui.add_space(6.0);
        self.details(ui, &mut editor);
        advanced_line(ui, &mut editor, colors);
        color_rows(ui, &mut editor);
        ui.add_space(8.0);
        save_line(ui, &editor, colors, &mut done);
        self.finish(settings, editor, done);
    }

    /// What the theme is called, which half is shown, and starting from an image.
    fn details(&mut self, ui: &mut Ui, editor: &mut Editor) {
        if self.message.is_some() {
            self.say(ui);
            ui.add_space(6.0);
        }
        look::line(ui, |ui| {
            let label = ui.label("Name").id;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let name = look::field(ui, &mut editor.draft.name)
                    .id_salt("themespace-name")
                    .hint_text("Rosewood")
                    .char_limit(80)
                    .desired_width(220.0_f32.min(ui.available_width()));
                if ui.add(name).labelled_by(label).changed() {
                    self.message = None;
                }
            });
        });
        look::line(ui, |ui| {
            ui.label("Appearance");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Right to left, so last comes first.
                for (other, label) in [(Appearance::Dark, "Dark"), (Appearance::Light, "Light")] {
                    // A theme with one half has nothing to switch to.
                    if editor.draft.theme().palette(other).is_some()
                        && look::choice(ui, editor.appearance == other, label).clicked()
                    {
                        editor.appearance = other;
                    }
                }
            });
        });
        #[cfg(feature = "files")]
        self.image_box(ui, editor);
    }

    /// Takes the theme's colours from a picture, chosen or dropped.
    #[cfg(feature = "files")]
    fn image_box(&mut self, ui: &mut Ui, editor: &mut Editor) {
        let mut picked = editor.image.as_ref().and_then(Waiting::take);
        if picked.is_some() {
            editor.image = None;
        }
        let over = ui.input(|i| !i.raw.hovered_files.is_empty());
        let mut frame = look::card(ui).inner_margin(12.0);
        if over {
            frame.stroke = Stroke::new(2.0, ui.visuals().hyperlink_color);
        }
        ui.add_space(2.0);
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(look::strong("From an image"));
                    look::quiet(ui, "It stays on this computer");
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if editor.image.is_some() {
                        ui.spinner();
                    }
                    let choose = look::button(icon::IMAGE, "Choose image");
                    if ui.add_enabled(editor.image.is_none(), choose).clicked() {
                        let endings = ["png", "jpg", "jpeg", "webp", "gif"];
                        let image = files::pick(ui.ctx(), "Image", &endings, files::image);
                        editor.image = Some(image);
                        self.message = None;
                    }
                });
            });
        });
        ui.add_space(2.0);
        if let Some(file) = ui.input(|i| i.raw.dropped_files.first().cloned()) {
            let bytes = file.bytes().map_err(themespace::Error);
            picked = Some(bytes.and_then(|bytes| files::image(&bytes)).map(Some));
        }
        let problem = match picked {
            Some(Ok(Some(pixels))) => editor.draft.use_image(&pixels).err(),
            Some(Err(error)) => Some(error),
            _ => return,
        };
        self.message = problem.map(|error| Message::Problem(error.to_string()));
    }
}

/// Tells the inspector where the editor is, and what the app wears.
fn watch(ui: &Ui, rect: Rect, editor: &Editor, settings: &Settings) {
    let inspector = ui.ctx().plugin_or_default::<Inspector>();
    let mut inspector = inspector.lock();
    inspector.editor = Some(rect);
    let worn = editor.worn.as_ref().unwrap_or(settings);
    inspector.colors = Some(worn.colors(dark_or_light(ui)));
}

/// What it is, and the buttons for how much of the window it takes. Dragging it
/// moves the editor.
fn title_bar(ui: &mut Ui, editor: &mut Editor, done: &mut Done) {
    let inspector = ui.ctx().plugin_or_default::<Inspector>();
    let (picking, selected, uses) = {
        let inspector = inspector.lock();
        (inspector.picking, inspector.selected, inspector.uses)
    };
    let full = editor.view == View::Full;
    if !full {
        let size = vec2(ui.available_width(), 28.0);
        let rect = Rect::from_min_size(ui.cursor().min, size);
        // Under the buttons, so they still get their clicks.
        let bar = ui.interact(rect, ui.scope_id().with("themespace-drag"), Sense::drag());
        if bar.drag_started() {
            editor.grabbed = editor.moved;
        }
        if let Some(dragged) = bar.total_drag_delta() {
            editor.moved = editor.grabbed + dragged;
        }
        if bar.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if bar.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
    }
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            done.cancel |= look::icon_button(ui, icon::CLOSE, "Close", "Close").clicked();
            let (next, icon, hint) = match full {
                true => (View::Corner, icon::SHRINK, "Back to the corner"),
                false => (View::Full, icon::EXPAND, "Expand"),
            };
            if look::icon_button(ui, icon, hint, hint).clicked() {
                editor.show(next, ui);
                // What it outlined is behind the page now.
                inspector.lock().selected = None;
            }
            if look::icon_button(ui, icon::DOWN, "Minimize", "Minimize").clicked() {
                editor.show(View::Minimized, ui);
            }
            let (name, hint) = match picking {
                true => ("Stop inspecting", "Go back to using the app"),
                false => ("Inspect", "Pick a color from the app"),
            };
            let label = if picking { "Stop" } else { "Inspect" };
            let inspect = ui.add(look::button(icon::INSPECT, label).selected(picking));
            inspect.widget_info(|| WidgetInfo::labeled(Kind::Button, true, name));
            if inspect.on_hover_text(hint).clicked() {
                let mut inspector = inspector.lock();
                inspector.selected = None;
                if picking {
                    inspector.stop();
                } else {
                    inspector.picking = true;
                    // There has to be some app to point at.
                    if full {
                        editor.show(View::Corner, ui);
                    }
                }
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                // While it's being used, the inspector needs the room.
                let about = match (selected, uses) {
                    _ if picking => Some("Click something to find its color".to_owned()),
                    (Some(shade), 1) => Some(format!("{} · 1 use", shade.label)),
                    (Some(shade), uses) => Some(format!("{} · {uses} uses", shade.label)),
                    _ => None,
                };
                if let Some(about) = about {
                    ui.add(egui::Label::new(about).truncate().selectable(false));
                    return;
                }
                ui.add(egui::Label::new(look::strong(editor.title())).selectable(false));
            });
        });
    });
}

fn advanced_line(ui: &mut Ui, editor: &mut Editor, colors: &Colors) {
    look::line(ui, |ui| {
        ui.label(look::strong("Colors"));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            look::switch(ui, colors, &mut editor.advanced, "Advanced");
        });
    });
}

fn save_line(ui: &mut Ui, editor: &Editor, colors: &Colors, done: &mut Done) {
    look::actions(ui, |ui| {
        let text = match editor.draft.is_edit() {
            true => "Save changes",
            false => "Save theme",
        };
        done.save = ui.add(look::primary(colors, icon::CREATE, text)).clicked();
        done.cancel |= ui.button("Cancel").clicked();
    });
}

/// A bit of an app, for when the editor covers the real one.
fn sample(ui: &mut Ui, colors: &Colors) {
    look::line(ui, |ui| {
        ui.label(look::strong("Sample"));
    });
    let frame = egui::Frame::new()
        .fill(color32(colors.surface))
        .stroke(Stroke::new(1.0, color32(colors.border)))
        .corner_radius(look::corner(ui))
        .inner_margin(16.0);
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 10.0;
        look::heading(ui, "Weekly notes");
        ui.label("Text people read, on a panel.");
        ui.label(RichText::new("Quiet text, for what matters less.").weak());
        ui.horizontal(|ui| {
            let _ = ui.add(look::primary(colors, icon::ADD, "New note"));
            let _ = ui.button("Share");
            ui.label(RichText::new("A link").color(color32(colors.accent)));
        });
        let field = egui::Frame::new()
            .fill(color32(colors.input))
            .stroke(Stroke::new(1.0, color32(colors.border)))
            .corner_radius(ui.visuals().widgets.inactive.corner_radius)
            .inner_margin(egui::Margin::symmetric(10, 7));
        field.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("A text field").weak());
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for (color, name) in [
                (colors.success, "Success"),
                (colors.warning, "Warning"),
                (colors.error, "Error"),
                (colors.info, "Info"),
            ] {
                let (dot, _) = ui.allocate_exact_size(vec2(8.0, 14.0), Sense::hover());
                let color = color32(color);
                ui.painter().circle_filled(dot.center(), 4.0, color);
                ui.label(name);
                ui.add_space(8.0);
            }
        });
        let code = egui::Frame::new()
            .fill(color32(colors.background))
            .corner_radius(ui.visuals().widgets.inactive.corner_radius)
            .inner_margin(12.0);
        code.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(0.0, 4.0);
            let comment = [("// how long a note takes to read", colors.syntax_comment)];
            let line = [
                ("let ", colors.syntax_keyword),
                ("minutes", colors.foreground),
                (": ", colors.muted),
                ("u32", colors.syntax_type),
                (" = ", colors.muted),
                ("read", colors.syntax_function),
                ("(", colors.muted),
                ("\"today\"", colors.syntax_string),
                (", ", colors.muted),
                ("200", colors.syntax_number),
                (");", colors.muted),
            ];
            for line in [&comment[..], &line[..]] {
                ui.horizontal_wrapped(|ui| {
                    for (text, color) in line {
                        let text = RichText::new(*text).monospace();
                        ui.label(text.color(color32(*color)));
                    }
                });
            }
        });
    });
}

fn color_rows(ui: &mut Ui, editor: &mut Editor) {
    if editor.advanced {
        for group in GROUPS {
            ui.add_space(6.0);
            ui.label(look::strong(group.title));
            for shade in group.shades {
                color_row(ui, editor, shade);
            }
        }
        return;
    }
    let all = || GROUPS.iter().flat_map(|group| group.shades);
    for role in &ROLES {
        if let Some(shade) = all().find(|shade| shade.name == role.name()) {
            color_row(ui, editor, shade);
        }
    }
}

/// What the colour is for, a circle to pick it with, and its code.
fn color_row(ui: &mut Ui, editor: &mut Editor, shade: &'static Shade) {
    let Some(color) = editor.draft.shade(shade, editor.appearance) else {
        return;
    };
    let mut chosen = None;
    let inspector = ui.ctx().plugin_opt::<Inspector>();
    let selected = inspector
        .as_ref()
        .is_some_and(|i| i.lock().selected == Some(shade));
    let row = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), look::LINE));
    if selected {
        let radius = ui.visuals().widgets.inactive.corner_radius;
        let fill = look::raised(ui, 0.1);
        ui.painter()
            .rect_filled(row.expand2(vec2(6.0, 1.0)), radius, fill);
    }
    if editor.reveal == Some(shade.name) {
        ui.scroll_to_rect(row, Some(Align::Center));
    }
    look::line(ui, |ui| {
        match inspector.filter(|_| editor.view == View::Corner) {
            // Clicking its name shows where the app uses it.
            Some(inspector) => {
                let name = egui::Label::new(shade.label).sense(Sense::click());
                let name = ui.add(name.selectable(false));
                name.widget_info(|| {
                    WidgetInfo::selected(Kind::Button, true, selected, shade.label)
                });
                let hint = if selected {
                    "Stop showing"
                } else {
                    "Show where it's used"
                };
                if name.on_hover_text(hint).clicked() {
                    let mut inspector = inspector.lock();
                    inspector.stop();
                    inspector.selected = (!selected).then_some(shade);
                }
            }
            None => {
                ui.label(shade.label);
            }
        }
        let text = editor.hex.entry(shade.name).or_default();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let field = ui.add(
                look::field(ui, text)
                    .id_salt(("themespace-hex", shade.name))
                    .font(TextStyle::Monospace)
                    .margin(egui::Margin::symmetric(8, 5))
                    .char_limit(7)
                    .desired_width(84.0),
            );
            field.widget_info(|| {
                WidgetInfo::labeled(Kind::TextInput, true, format!("{} code", shade.label))
            });
            if field.changed() {
                chosen = text.parse().ok();
            }
            // Follow the colour in use, except while someone types.
            if !field.has_focus() && *text != color.to_string() {
                *text = color.to_string();
                ui.ctx().request_repaint();
            }
            let (rect, circle) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
            circle.widget_info(|| {
                WidgetInfo::labeled(Kind::ColorWell, true, format!("{} color", shade.label))
            });
            // A background's own colour would blend into the page.
            let edge = match circle.hovered() || circle.has_focus() {
                true => ui.visuals().text_color(),
                false => look::raised(ui, 0.3),
            };
            let edge = Stroke::new(1.0, edge);
            ui.painter()
                .circle(rect.center(), 10.0, color32(color), edge);
            let id = circle.id.with("picked");
            Popup::menu(&circle)
                .gap(8.0)
                .frame(egui::Frame::menu(ui.style()).inner_margin(12.0))
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    if let Some(picked) = picker::show(ui, id, color32(color)) {
                        let [r, g, b, _] = picked.to_array();
                        chosen = Some(Color { r, g, b });
                    }
                });
        });
    });
    if let Some(chosen) = chosen {
        editor.draft.set_shade(shade, editor.appearance, chosen);
    }
}
