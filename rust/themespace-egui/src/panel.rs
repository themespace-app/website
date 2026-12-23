use std::collections::BTreeMap;

use egui::{
    Align, Button, Layout, Popup, PopupCloseBehavior, Rect, Response, RichText, Role as Kind,
    Sense, Slider, Stroke, StrokeKind, TextEdit, TextStyle, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};
use themespace::{
    Added, Appearance, CONTROLS, Color, Colors, Draft, GROUPS, Mode, Pasted, ROLES, Settings,
    Shade, Tab, Theme,
    hub::{Hub, Keep},
    show_code, theme_link, upload_link,
};

use crate::{
    color32, icon,
    inspect::Inspector,
    look, picker,
    picture::{self, CIRCLE},
    preview::Preview,
};

#[cfg(feature = "files")]
use crate::files;
#[cfg(any(feature = "online", feature = "files"))]
use crate::waiting::Waiting;
#[cfg(feature = "online")]
use themespace::online::{self, Asked, Found, Login, Opened, SignIn};

mod account;
mod browse;
mod card;
mod editor;
mod import;
mod minimized;
mod sharing;
#[cfg(feature = "online")]
mod sign_in;
mod trying;

use editor::Editor;
use sharing::Sharing;
use trying::Trying;

/// Cards shown before "Show more".
const PAGE: usize = 24;
const SECTION_GAP: f32 = 22.0;
/// How long typing must rest before a search is sent.
#[cfg(feature = "online")]
const REST: f64 = 0.35;

/// The appearance settings for an app: light or dark, the themes, a browser
/// and an editor for more, and the sliders. Keep one between frames.
#[derive(Clone, Debug)]
pub struct AppearancePanel {
    /// System, light or dark.
    pub modes: bool,
    /// The themes.
    pub themes: bool,
    /// Making, adding, changing and removing themes.
    pub library: bool,
    /// The sliders for size, contrast, menus, roundness and spacing.
    pub sliders: bool,
    /// Adding and making themes over the app, instead of in place of the panel.
    pub popup: bool,
    /// Explore, codes and links from ThemeSpace, signing in and uploading. The
    /// server is asked only when someone uses one of them.
    #[cfg(feature = "online")]
    pub online: bool,
    /// Where codes and published themes come from.
    #[cfg(feature = "online")]
    pub server: String,
    /// What people see this app called in their other apps, when they approve its
    /// sign-in, and in their account's list of signed-in apps. It starts as the
    /// program's own name.
    pub app_name: String,
    /// Where the person's ThemeSpace sign-in is kept, for the codes of their
    /// private themes. It starts as a file named after the program, so every app
    /// has its own. `None` never asks anyone to sign in.
    #[cfg(feature = "online")]
    pub login_file: Option<std::path::PathBuf>,
    /// The folder this app can share its themes through with others on the computer.
    /// Nothing is there until someone turns sharing on. `None` never offers it.
    pub hub: Option<std::path::PathBuf>,
    sharing: Sharing,
    browser: Option<Browser>,
    editor: Option<Box<Editor>>,
    trying: Option<Trying>,
    /// What the app shows while someone makes or tries a theme.
    worn: Option<Settings>,
    /// The app draws the editor and the bar itself, with `show_editor`.
    floats: bool,
    interface_open: bool,
    message: Option<Message>,
    #[cfg(feature = "online")]
    explore: Explore,
    #[cfg(feature = "online")]
    lookup: Option<(Wanted, Waiting<Opened>)>,
    #[cfg(feature = "online")]
    saved: Saved,
    #[cfg(feature = "online")]
    login: Option<Login>,
    /// The pass the panel was last drawn in, to notice someone coming back to it.
    #[cfg(feature = "online")]
    drawn_at: Option<u64>,
    #[cfg(feature = "online")]
    signing_in: Option<SigningIn>,
    /// The file "Export your themes" is saving.
    #[cfg(feature = "files")]
    saving: Option<Waiting<Option<String>>>,
    /// The file "Import themes" is opening.
    #[cfg(feature = "files")]
    opening: Option<Waiting<Option<String>>>,
}

#[cfg(feature = "online")]
#[derive(Clone, Debug)]
struct SigningIn {
    /// The code to try again afterwards.
    code: Option<String>,
    step: Step,
}

#[cfg(feature = "online")]
#[derive(Clone, Debug)]
enum Step {
    Starting(Waiting<SignIn>),
    /// Shown, until it's time to ask about it.
    Showing(SignIn, f64),
    Asking(SignIn, Waiting<Asked>),
}

#[derive(Clone, Debug)]
enum Message {
    Done(String),
    Problem(String),
    /// A code that opened nothing, which signing in may change.
    #[cfg(feature = "online")]
    Locked(String, String),
}

/// "Add a theme", while it's open.
#[derive(Clone, Debug, Default)]
struct Browser {
    tab: Tab,
    query: String,
    shown: usize,
    import: Option<Import>,
    /// What a code or link turned out to be.
    found: Option<Added>,
    /// So typing goes to the search at once.
    focused: bool,
}

/// What's been entered to import.
#[derive(Clone, Debug, Default)]
struct Import {
    code: String,
    json: String,
    #[cfg(feature = "files")]
    file: Option<Waiting<Option<String>>>,
}

#[cfg(feature = "online")]
#[derive(Clone, Debug, Default)]
struct Explore {
    /// The search the results are for.
    loaded: Option<String>,
    found: Vec<Found>,
    problem: Option<String>,
    waiting: Option<(String, Waiting<Vec<Found>>)>,
    typed_at: f64,
}

/// What was pasted that only ThemeSpace can open.
#[cfg(feature = "online")]
#[derive(Clone, Debug)]
enum Wanted {
    Code(String),
    /// The ID in a link to a published theme.
    Published(String),
}

/// The themes of the account someone's signed in to.
#[cfg(feature = "online")]
#[derive(Clone, Debug, Default)]
struct Saved {
    /// `None` until they've arrived.
    found: Option<Vec<Found>>,
    problem: Option<String>,
    waiting: Option<Waiting<Option<Vec<Found>>>>,
}

/// A theme to show a card of.
#[derive(Clone)]
struct Entry {
    theme: Theme,
    code: Option<String>,
    private: bool,
}

impl Entry {
    fn here(settings: &Settings, theme: &Theme) -> Self {
        let added = settings.added().iter().find(|a| a.theme.id == theme.id);
        Self {
            theme: theme.clone(),
            code: settings.code(&theme.id).map(str::to_owned),
            private: added.is_some_and(|a| a.private),
        }
    }
}

#[cfg(feature = "online")]
impl From<&Found> for Entry {
    fn from(found: &Found) -> Self {
        Self {
            theme: found.theme.clone(),
            code: Some(found.code.clone()),
            private: found.private,
        }
    }
}

/// What someone did to a card.
enum Act {
    Use(Option<Appearance>),
    Customize,
    Edit,
    CopyCode(String),
    CopyLink(String),
    CopyJson,
    Upload,
    Remove,
}

impl Default for AppearancePanel {
    fn default() -> Self {
        Self {
            modes: true,
            themes: true,
            library: true,
            sliders: true,
            popup: true,
            #[cfg(feature = "online")]
            online: true,
            #[cfg(feature = "online")]
            server: online::SERVER.to_owned(),
            app_name: themespace::app_name(),
            #[cfg(feature = "online")]
            login_file: Login::file(),
            hub: Hub::folder(),
            sharing: Sharing::default(),
            browser: None,
            editor: None,
            trying: None,
            worn: None,
            floats: false,
            interface_open: false,
            message: None,
            #[cfg(feature = "online")]
            explore: Explore::default(),
            #[cfg(feature = "online")]
            lookup: None,
            #[cfg(feature = "online")]
            saved: Saved::default(),
            #[cfg(feature = "online")]
            login: None,
            #[cfg(feature = "online")]
            drawn_at: None,
            #[cfg(feature = "online")]
            signing_in: None,
            #[cfg(feature = "files")]
            saving: None,
            #[cfg(feature = "files")]
            opening: None,
        }
    }
}

impl AppearancePanel {
    /// Draws the panel. When something changed it applies it to the app and
    /// returns `true`, which is when to save `settings`.
    ///
    /// While someone makes or tries a theme the app wears it. It goes back to its
    /// own when they cancel or go back, or when neither this nor [`show_editor`](Self::show_editor)
    /// is called anymore.
    pub fn show(&mut self, ui: &mut Ui, settings: &mut Settings) -> bool {
        let before = settings.clone();
        ui.spacing_mut().item_spacing.y = ui.spacing().item_spacing.y.max(6.0);
        #[cfg(feature = "online")]
        {
            self.came_back(ui);
            self.finish_lookup();
            self.finish_sign_in(ui);
        }
        #[cfg(feature = "files")]
        self.finish_files(ui, settings);
        self.hear(ui, settings);
        let colors = self.colors(ui, settings);
        if self.popup {
            self.main(ui, settings, &colors);
            self.browser_window(ui, settings, &colors);
            if !self.floats {
                self.editor_window(ui, settings, &colors);
            }
        } else if self.editor.is_some() {
            self.edit(ui, settings, &colors);
        } else if self.browser.is_some() {
            self.browse(ui, settings, &colors, None);
        } else {
            self.main(ui, settings, &colors);
        }
        if !self.floats {
            self.trying_bar(ui, settings, &colors);
        }
        if *settings != before {
            self.keep_in_step(settings);
        }
        let changed = *settings != before;
        self.wear(ui, settings, changed);
        changed
    }

    /// Keeps the theme editor over every page while someone makes a theme, and the
    /// bar to keep one they're trying, so they can see it where it's used. Call it every frame, after your pages. Returns
    /// `true` when to save `settings`, as [`show`](Self::show) does.
    ///
    /// It draws nothing until someone makes, edits or tries a theme. It's also where
    /// the app takes in what other apps shared.
    pub fn show_editor(&mut self, ui: &Ui, settings: &mut Settings) -> bool {
        self.floats = true;
        let editing = self.editor.is_some() && self.popup;
        let before = settings.clone();
        self.hear(ui, settings);
        if !editing && self.trying.is_none() && self.sharing.waiting.is_none() {
            let changed = *settings != before;
            if changed || self.worn.is_some() {
                self.wear(ui, settings, changed);
            }
            return changed;
        }
        let colors = self.colors(ui, settings);
        if editing {
            self.editor_window(ui, settings, &colors);
        }
        self.trying_bar(ui, settings, &colors);
        if *settings != before {
            self.keep_in_step(settings);
        }
        let changed = *settings != before;
        self.wear(ui, settings, changed);
        changed
    }

    /// What the app wears now.
    fn colors(&self, ui: &Ui, settings: &Settings) -> Colors {
        let worn = self.worn.as_ref().unwrap_or(settings);
        worn.colors(dark_or_light(ui))
    }

    /// Puts the theme being made or tried on the app, or one that waits in the hub, or
    /// the chosen ones.
    fn wear(&mut self, ui: &Ui, settings: &Settings, changed: bool) {
        let ctx = ui.ctx();
        let editing = self.editor.as_ref().map(|e| e.settings(settings));
        let trying = || self.trying.as_ref().map(|t| t.settings(ui, settings));
        let waiting = || self.sharing.waiting.as_ref().map(|p| p.on(settings));
        if let Some(worn) = editing.or_else(trying).or_else(waiting) {
            let preview = ctx.plugin_or_default::<Preview>();
            let showing = preview.lock().real.is_some();
            if !showing || self.worn.as_ref() != Some(&worn) {
                crate::apply(ctx, &worn);
                self.worn = Some(worn);
            }
            let mut preview = preview.lock();
            preview.real = Some(settings.clone());
            preview.drawn = true;
            return;
        }
        self.worn = None;
        let preview = ctx.plugin_opt::<Preview>();
        let showing = preview.is_some_and(|p| p.lock().real.take().is_some());
        if changed || showing {
            crate::apply(ctx, settings);
        }
    }

    fn open_editor(&mut self, draft: Draft, ui: &Ui) {
        self.close_browser();
        self.trying = None;
        self.editor = Some(Box::new(Editor::new(draft, dark_or_light(ui))));
    }

    fn main(&mut self, ui: &mut Ui, settings: &mut Settings, colors: &Colors) {
        if self.modes {
            look::heading(ui, "Color scheme");
            ui.add_space(4.0);
            modes(ui, settings);
            ui.add_space(SECTION_GAP);
        }
        if self.themes {
            ui.horizontal(|ui| {
                look::heading(ui, "Themes");
                if !self.library {
                    return;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    self.account_button(ui, settings, colors);
                    if ui.add(look::button(icon::ADD, "Add theme")).clicked() {
                        self.open_browser();
                    }
                    if ui.add(look::button(icon::CREATE, "Create theme")).clicked() {
                        self.open_editor(settings.create(), ui);
                    }
                });
            });
            ui.add_space(4.0);
            if self.browser.is_none() && self.editor.is_none() {
                self.say(ui);
                if self.message.is_some() {
                    ui.add_space(4.0);
                }
            }
            // A menu closes when they go to their browser, so the code shows here.
            #[cfg(feature = "online")]
            // Not twice: "Add a theme" shows it too.
            if self.library && self.is_signing_in() && self.browser.is_none() {
                self.sign_in(ui, colors);
                ui.add_space(8.0);
            }
            let list: Vec<Entry> = settings
                .main_list()
                .into_iter()
                .map(|theme| Entry::here(settings, theme))
                .collect();
            if let Some((i, act)) = self.grid(ui, settings, &list, false) {
                self.act(ui, settings, &list[i], act);
            }
            ui.add_space(SECTION_GAP);
        }
        if self.sliders {
            self.interface(ui, settings, colors);
        }
        if self.offers_sharing() {
            if self.sliders {
                ui.add_space(10.0);
            }
            self.other_apps(ui, settings, colors);
        }
    }

    /// The sliders, behind a row that opens them.
    fn interface(&mut self, ui: &mut Ui, settings: &mut Settings, colors: &Colors) {
        let hint = "Text size, contrast, corners and spacing";
        fold(ui, "Interface", hint, &mut self.interface_open, |ui| {
            sliders(ui, settings, colors);
        });
    }

    fn say(&self, ui: &mut Ui) {
        let problem = |ui: &mut Ui, text: &str| {
            // Many themes' error colour is too faint to read, so only the bar wears it.
            let margin = egui::Margin {
                left: 10,
                ..egui::Margin::ZERO
            };
            let said = egui::Frame::new()
                .inner_margin(margin)
                .show(ui, |ui| ui.label(text));
            let mut bar = said.response.rect;
            bar.max.x = bar.min.x + 3.0;
            let color = ui.visuals().error_fg_color;
            ui.painter().rect_filled(bar, 0.0, color);
        };
        match &self.message {
            Some(Message::Done(text)) => {
                ui.label(text);
            }
            Some(Message::Problem(text)) => problem(ui, text),
            #[cfg(feature = "online")]
            Some(Message::Locked(text, _)) => problem(ui, text),
            None => {}
        }
    }

    fn is_online(&self) -> bool {
        #[cfg(feature = "online")]
        return self.online;
        #[cfg(not(feature = "online"))]
        false
    }

    /// Where ThemeSpace is, for an app that uses it.
    fn home(&self) -> Option<&str> {
        #[cfg(feature = "online")]
        return self.online.then_some(self.server.as_str());
        #[cfg(not(feature = "online"))]
        None
    }

    /// Whether "Add a theme" has any themes the first page doesn't.
    fn has_more(&self) -> bool {
        self.is_online() || Theme::all().len() > Theme::featured().len()
    }

    fn is_signing_in(&self) -> bool {
        #[cfg(feature = "online")]
        return self.signing_in.is_some();
        #[cfg(not(feature = "online"))]
        false
    }

    fn is_looking_up(&self) -> bool {
        #[cfg(feature = "online")]
        return self.lookup.is_some();
        #[cfg(not(feature = "online"))]
        false
    }
}

/// A card with a row that opens the rest of it.
fn fold(ui: &mut Ui, label: &str, hint: &str, open: &mut bool, content: impl FnOnce(&mut Ui)) {
    look::card(ui).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let size = vec2(ui.available_width(), 58.0);
        let (rect, header) = ui.allocate_exact_size(size, Sense::click());
        if header.clicked() {
            *open = !*open;
        }
        header.widget_info(|| WidgetInfo::selected(Kind::Button, true, *open, label));
        if header.hovered() {
            let fill = look::raised(ui, 0.03);
            ui.painter().rect_filled(rect, look::corner(ui), fill);
        }
        if header.has_focus() {
            let edge = ui.visuals().widgets.active.bg_stroke;
            let corner = look::corner(ui);
            ui.painter()
                .rect_stroke(rect, corner, edge, StrokeKind::Inside);
        }
        let chevron = if *open { icon::DOWN } else { icon::RIGHT };
        let color = ui.visuals().weak_text_color();
        let middle = pos2(rect.right() - 24.0, rect.center().y);
        icon::paint(ui.painter(), middle, 16.0, chevron, color);
        let mut inside = rect.shrink2(vec2(16.0, 10.0));
        inside.max.x -= 32.0;
        ui.scope_builder(UiBuilder::new().max_rect(inside), |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            // The row says its own name to screen readers.
            ui.add(egui::Label::new(look::strong(label)).selectable(false));
            let size = TextStyle::Body.resolve(ui.style()).size * 0.88;
            let hint = RichText::new(hint).weak().size(size);
            ui.add(egui::Label::new(hint).selectable(false).truncate());
        });
        ui.advance_cursor_after_rect(rect);
        if *open {
            content(ui);
        }
    });
}

fn dark_or_light(ui: &Ui) -> Appearance {
    match ui.visuals().dark_mode {
        true => Appearance::Dark,
        false => Appearance::Light,
    }
}

fn added(settings: &Settings, id: &str) -> Message {
    let name = settings.find(id).map_or("", |t| &t.name);
    Message::Done(format!("Now using {name}."))
}

/// System, light and dark, each a picture of the themes chosen for it.
fn modes(ui: &mut Ui, settings: &mut Settings) {
    let gap = 10.0;
    let width = (ui.available_width() - gap * 2.0) / 3.0;
    let picture = (width * 0.56).min(140.0);
    let height = picture + 40.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (mode, label) in [
            (Mode::System, "System"),
            (Mode::Light, "Light"),
            (Mode::Dark, "Dark"),
        ] {
            let selected = settings.mode == mode;
            let (rect, tile) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            tile.widget_info(|| WidgetInfo::selected(Kind::RadioButton, true, selected, label));
            if tile.clicked() {
                settings.mode = mode;
            }
            mode_tile(ui, settings, mode, label, rect, &tile, selected);
        }
    });
}

fn mode_tile(
    ui: &Ui,
    settings: &Settings,
    mode: Mode,
    label: &str,
    rect: Rect,
    tile: &Response,
    selected: bool,
) {
    let visuals = ui.visuals();
    let corner = look::corner(ui);
    let edge = if selected {
        Stroke::new(2.0, visuals.hyperlink_color)
    } else if tile.hovered() || tile.has_focus() {
        Stroke::new(1.0, visuals.weak_text_color())
    } else {
        visuals.widgets.noninteractive.bg_stroke
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        corner,
        look::raised(ui, if selected { 0.06 } else { 0.02 }),
        edge,
        StrokeKind::Inside,
    );
    let frame = Rect::from_min_max(rect.min + vec2(8.0, 8.0), rect.max - vec2(8.0, 30.0));
    let draw = |clip, appearance| {
        picture::wireframe(painter, frame, clip, &settings.colors(appearance));
    };
    match mode {
        Mode::Light => draw(frame, Appearance::Light),
        Mode::Dark => draw(frame, Appearance::Dark),
        Mode::System => {
            let (left, right) = frame.split_left_right_at_fraction(0.5);
            draw(left, Appearance::Light);
            draw(right, Appearance::Dark);
        }
    }
    let line = visuals.widgets.noninteractive.bg_stroke;
    painter.rect_stroke(frame, 0.0, line, StrokeKind::Inside);
    let color = if selected {
        visuals.text_color()
    } else {
        visuals.weak_text_color()
    };
    painter.text(
        pos2(rect.center().x, rect.bottom() - 15.0),
        egui::Align2::CENTER_CENTER,
        label,
        TextStyle::Button.resolve(ui.style()),
        color,
    );
}

/// A label and its explanation on the left, the control on the right.
fn row(ui: &mut Ui, label: &str, hint: &str, control: impl FnOnce(&mut Ui)) {
    let line = ui.visuals().widgets.noninteractive.bg_stroke;
    ui.painter().hline(
        ui.available_rect_before_wrap().x_range(),
        ui.cursor().top(),
        line,
    );
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 11))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(look::strong(label).variation(b"wght", 500.0));
                    look::quiet(ui, hint);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), control);
            });
        });
}

fn sliders(ui: &mut Ui, settings: &mut Settings, colors: &Colors) {
    let appearance = dark_or_light(ui);
    for control in CONTROLS {
        row(ui, control.label, control.hint, |ui| {
            // Narrow windows keep room for "Reset" and the label.
            let width = (ui.available_width() - 120.0).clamp(80.0, 150.0);
            let slider = ui.scope(|ui| {
                quiet_slider(ui, colors);
                ui.spacing_mut().slider_width = width;
                let slider = Slider::from_get_set(control.range.clone(), |new| {
                    // egui also writes the value back when nobody moved it.
                    if let Some(new) = new
                        && new != control.get(settings, appearance)
                    {
                        control.set(settings, new);
                    }
                    control.get(settings, appearance)
                });
                ui.add(
                    slider
                        .step_by(control.step)
                        .trailing_fill(true)
                        .handle_shape(egui::style::HandleShape::Circle)
                        .show_value(false),
                )
            });
            let slider = slider.inner;
            let now = control.get(settings, appearance);
            let (low, high) = (*control.range.start(), *control.range.end());
            slider_handle(ui, &slider, ((now - low) / (high - low)) as f32, colors);
            slider.widget_info(|| WidgetInfo::slider(ui.is_enabled(), now, control.label));
            value_box(ui, &control.text(settings, appearance));
            if control.is_changed(settings) {
                let reset = ui
                    .add(
                        Button::new(RichText::new("Reset").weak())
                            .small()
                            .frame(false),
                    )
                    .on_hover_text("Go back to what the theme says");
                let label = format!("Reset {}", control.label.to_lowercase());
                reset.widget_info(|| WidgetInfo::labeled(Kind::Button, true, &label));
                if reset.clicked() {
                    control.reset(settings);
                }
            }
        });
    }
}

/// A thin track, filled up to the handle in the theme's accent.
fn quiet_slider(ui: &mut Ui, colors: &Colors) {
    ui.spacing_mut().interact_size.y = 18.0;
    ui.spacing_mut().slider_rail_height = 5.0;
    let visuals = ui.visuals_mut();
    visuals.selection.bg_fill = color32(colors.accent_fill);
    let widgets = &mut visuals.widgets;
    widgets.inactive.bg_fill = color32(colors.selection);
    for state in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
    ] {
        state.fg_stroke = Stroke::NONE;
    }
}

/// Drawn over egui's own handle, which can't be another colour than the track.
fn slider_handle(ui: &Ui, slider: &Response, at: f32, colors: &Colors) {
    // Where egui puts it.
    let radius = slider.rect.height() / 2.5;
    let x = egui::lerp(slider.rect.x_range().shrink(radius), at);
    let edge = if slider.has_focus() {
        Stroke::new(2.0, color32(colors.foreground))
    } else {
        let width = if slider.hovered() || slider.dragged() {
            2.0
        } else {
            1.0
        };
        Stroke::new(width, color32(colors.accent_fill))
    };
    let fill = color32(colors.background);
    ui.painter()
        .circle(pos2(x, slider.rect.center().y), radius, fill, edge);
}

/// A slider's value, as wide whatever the number is so the sliders line up.
fn value_box(ui: &mut Ui, text: &str) {
    let (rect, label) = ui.allocate_exact_size(vec2(54.0, 24.0), Sense::hover());
    label.widget_info(|| WidgetInfo::labeled(Kind::Label, true, text));
    let radius = ui.visuals().widgets.inactive.corner_radius;
    ui.painter()
        .rect_filled(rect, radius, look::raised(ui, 0.08));
    let mut font = TextStyle::Monospace.resolve(ui.style());
    font.size = TextStyle::Body.resolve(ui.style()).size * 0.86;
    let color = ui.visuals().text_color();
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        font,
        color,
    );
}
