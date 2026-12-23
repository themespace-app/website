use gpui_kit::{
    AnyElement, App, AppContext as _, ClipboardItem, Context, Div, Entity, EventEmitter,
    FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Role as Kind, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    Subscription, Task, Window,
    base::TestSupportExt as _,
    component::{
        ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{InputEvent, InputState, TextareaState},
        scroll::ScrollableElement as _,
        slider::{Slider, SliderEvent, SliderState, SliderValue},
        spinner::Spinner,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px, relative,
};
#[cfg(feature = "online")]
use themespace::online::{self, Found, Login, SignIn};
use themespace::{
    Added, Appearance, CONTROLS, Color, Control, Draft, Mode, Pasted, Settings, Tab, Theme,
    hub::{Hub, Keep},
    show_code,
};

use crate::{
    apply, icon,
    picture::{self, Circles},
    settings,
};

mod account;
mod browse;
mod card;
mod editor;
mod import;
mod inspector;
mod sharing;
#[cfg(feature = "online")]
mod sign_in;
mod trying;

use editor::Editor;
use sharing::Sharing;
use trying::Trying;

/// Cards shown before "Show more".
const PAGE: usize = 24;

/// Someone changed the appearance. It's already on screen; save
/// [`settings`](crate::settings).
pub struct Changed;

/// The appearance settings for an app: light or dark, the themes, a window to
/// add more and an editor to make them, and the sliders.
pub struct AppearancePanel {
    /// System, light or dark.
    pub modes: bool,
    /// The themes.
    pub themes: bool,
    /// Making, adding, changing and removing themes.
    pub library: bool,
    /// The sliders for size, contrast, menus and roundness.
    pub sliders: bool,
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
    /// The app draws the editor and the bar itself, with `over_every_page`.
    floats: bool,
    interface_open: bool,
    message: Option<Message>,
    controls: Vec<(Control, Entity<SliderState>)>,
    search: Entity<InputState>,
    code: Entity<InputState>,
    json: Entity<TextareaState>,
    name: Entity<InputState>,
    circles: Circles,
    /// A file window, or a file being read.
    file: Option<Task<()>>,
    #[cfg(feature = "online")]
    explore: Explore,
    #[cfg(feature = "online")]
    lookup: Option<Task<()>>,
    #[cfg(feature = "online")]
    saved: Saved,
    #[cfg(feature = "online")]
    login: Option<Login>,
    /// The file and server `login` was read for. Reading again when the window
    /// is used again notices another app signing in or out.
    #[cfg(feature = "online")]
    login_read: Option<(Option<std::path::PathBuf>, String)>,
    #[cfg(feature = "online")]
    signing_in: Option<SigningIn>,
    _subscriptions: Vec<Subscription>,
}

#[cfg(feature = "online")]
struct SigningIn {
    /// What to approve, once the server has given a code.
    shown: Option<SignIn>,
    /// "Copy link" says "Copied" until this is dropped.
    copied: Option<Task<()>>,
    /// Dropping it stops asking.
    _task: Task<()>,
}

#[derive(Clone)]
enum Message {
    Done(SharedString),
    Problem(SharedString),
    /// A code that opened nothing, which signing in may change.
    #[cfg(feature = "online")]
    Locked(SharedString, String),
}

/// "Add a theme", while it's open.
struct Browser {
    tab: Tab,
    shown: usize,
    importing: bool,
    /// What a code or link turned out to be.
    found: Option<Added>,
}

#[cfg(feature = "online")]
#[derive(Default)]
struct Explore {
    /// The search the results are for.
    loaded: Option<String>,
    found: Vec<Found>,
    problem: Option<SharedString>,
    /// Dropping it drops the search.
    task: Option<Task<()>>,
}

/// The themes of the account someone's signed in to.
#[cfg(feature = "online")]
#[derive(Default)]
struct Saved {
    /// `None` until they've arrived.
    found: Option<Vec<Found>>,
    problem: Option<SharedString>,
    task: Option<Task<()>>,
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
#[derive(Clone)]
enum Act {
    Use(Option<Appearance>),
    Customize,
    Edit,
    CopyCode(String),
    #[cfg(feature = "online")]
    CopyLink(String),
    CopyJson,
    #[cfg(feature = "online")]
    Upload,
    Remove,
}

impl EventEmitter<Changed> for AppearancePanel {}

impl AppearancePanel {
    /// Call [`apply`] before making one.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut subscriptions = vec![cx.on_release(|this, cx| {
            this.circles.clear(cx);
            // Nobody is left with colours they never chose.
            let tried = this.trying.is_some() || this.sharing.waiting.is_some();
            if this.editor.is_some() || tried {
                apply(settings(cx).clone(), cx);
            }
        })];
        // The app or the computer changed what's under it.
        subscriptions.push(cx.observe_global::<crate::Current>(|this, cx| {
            this.wear(cx);
            this.hear(cx);
        }));
        // Once the app has set the fields.
        cx.spawn(async |this, cx| this.update(cx, Self::hear))
            .detach();
        let shown = shown(cx);
        let controls = CONTROLS
            .into_iter()
            // gpui-kit has no app-wide spacing to set.
            .filter(|control| control.label != "Spacing")
            .map(|control| {
                let state = cx.new(|cx| {
                    SliderState::new()
                        .min(*control.range.start() as f32)
                        .max(*control.range.end() as f32)
                        .step(control.step as f32)
                        .default_value(control.get(settings(cx), shown) as f32)
                });
                let moved = control.clone();
                subscriptions.push(cx.subscribe(&state, move |this, _, event, cx| {
                    let SliderEvent::Change(SliderValue::Single(value)) = event else {
                        return;
                    };
                    let value = f64::from(*value);
                    this.change(cx, |s| moved.set(s, value));
                }));
                (control, state)
            })
            .collect();
        let mut input = |placeholder: &'static str| {
            cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
        };
        let search = input("Search names and authors");
        let code = input("KQMX-HTZR");
        let name = input("Rosewood");
        let json = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(7)
                .placeholder(import::EXAMPLE)
        });
        subscriptions.push(cx.subscribe(&search, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                if let Some(browser) = &mut this.browser {
                    browser.shown = PAGE;
                }
                this.load_explore(true, cx);
                cx.notify();
            }
        }));
        subscriptions.push(cx.subscribe(&code, |this, _, event, cx| match event {
            InputEvent::Change => {
                this.message = None;
                cx.notify();
            }
            InputEvent::PressEnter { .. } => this.import_entered(cx),
            _ => {}
        }));
        subscriptions.push(cx.subscribe(&json, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.message = None;
                cx.notify();
            }
        }));
        subscriptions.push(cx.subscribe(&name, |this, name, event, cx| {
            if let (Some(editor), InputEvent::Change) = (&mut this.editor, event) {
                editor.draft.name = name.read(cx).value().to_string();
                this.message = None;
                cx.notify();
            }
        }));
        #[cfg(feature = "online")]
        subscriptions.push(cx.observe_window_activation(window, |this, _, cx| {
            // Another window of this app may have signed in or out meanwhile.
            this.login_read = None;
            cx.notify();
        }));
        Self {
            modes: true,
            themes: true,
            library: true,
            sliders: true,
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
            floats: false,
            interface_open: false,
            message: None,
            controls,
            search,
            code,
            json,
            name,
            circles: Circles::default(),
            file: None,
            #[cfg(feature = "online")]
            explore: Explore::default(),
            #[cfg(feature = "online")]
            lookup: None,
            #[cfg(feature = "online")]
            saved: Saved::default(),
            #[cfg(feature = "online")]
            login: None,
            #[cfg(feature = "online")]
            login_read: None,
            #[cfg(feature = "online")]
            signing_in: None,
            _subscriptions: subscriptions,
        }
    }

    fn change(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Settings)) {
        let mut next = settings(cx).clone();
        edit(&mut next);
        if next != *settings(cx) {
            self.sync(next, Hub::sync, cx);
        }
        cx.notify();
    }

    fn tell(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.message = Some(Message::Done(text.into()));
        cx.notify();
    }

    fn problem(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.message = Some(Message::Problem(text.into()));
        cx.notify();
    }

    fn main(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut page = v_flex().gap(px(22.));
        if self.modes {
            page = page.child(
                v_flex()
                    .gap(px(10.))
                    .child(heading("Color scheme"))
                    .child(self.mode_tiles(cx)),
            );
        }
        if self.themes {
            let list: Vec<Entry> = settings(cx)
                .main_list()
                .into_iter()
                .map(|theme| Entry::here(settings(cx), theme))
                .collect();
            let buttons = h_flex()
                .gap_2()
                .child(
                    Button::new("themespace-create")
                        .icon(icon::create())
                        .label("Create theme")
                        .outline()
                        .small()
                        .on_click(cx.listener(|this, _, window, cx| {
                            let draft = settings(cx).create();
                            this.open_editor(draft, window, cx);
                        })),
                )
                .child(
                    Button::new("themespace-browse")
                        .icon(icon::add())
                        .label("Add theme")
                        .outline()
                        .small()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_browser(window, cx);
                        })),
                )
                .child(self.account_button(cx));
            let quiet = self.browser.is_none() && self.editor.is_none();
            page = page.child(
                v_flex()
                    .gap(px(10.))
                    .child(
                        h_flex()
                            .justify_between()
                            .child(heading("Themes"))
                            .when(self.library, |d| d.child(buttons)),
                    )
                    .when(quiet, |d| d.children(self.say(cx)))
                    // A menu closes when they go to their browser, so the code shows here.
                    .when(self.library && self.browser.is_none(), |d| {
                        d.children(self.signing_in_box(cx))
                    })
                    .child(self.cards(&list, false, cx)),
            );
        }
        if self.sliders {
            page = page.child(self.interface(window, cx));
        }
        if self.offers_sharing() {
            page = page.child(self.other_apps(cx));
        }
        page
    }

    /// System, light and dark, each a picture of the themes chosen for it.
    fn mode_tiles(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let now = settings(cx);
        let mode = now.mode;
        let [light, dark] = [Appearance::Light, Appearance::Dark].map(|a| now.colors(a));
        const WIDTH: f32 = 208.;
        const HEIGHT: f32 = 124.;
        let half = |colors, right: bool| {
            let picture = picture::wireframe(colors, WIDTH, HEIGHT);
            div()
                .flex_none()
                .w(px(WIDTH / 2.))
                .h(px(HEIGHT))
                .overflow_hidden()
                .child(picture.when(right, |p| p.ml(px(-WIDTH / 2.))))
        };
        let tiles = [
            (Mode::System, "System", "themespace-system"),
            (Mode::Light, "Light", "themespace-light"),
            (Mode::Dark, "Dark", "themespace-dark"),
        ]
        .map(|(value, label, id)| {
            let selected = mode == value;
            let picture = match value {
                Mode::System => h_flex().child(half(&light, false)).child(half(&dark, true)),
                Mode::Light => picture::wireframe(&light, WIDTH, HEIGHT),
                Mode::Dark => picture::wireframe(&dark, WIDTH, HEIGHT),
            };
            let (edge, focus) = (cx.theme().border, cx.theme().ring);
            v_flex()
                .id(id)
                .role(Kind::RadioButton)
                .aria_label(label)
                .aria_selected(selected)
                .tab_index(0)
                .items_center()
                .gap_1p5()
                .p_2()
                .rounded(cx.theme().radius_lg)
                .border_2()
                .border_color(if selected { focus } else { edge })
                .bg(cx.theme().secondary.opacity(0.4))
                .hover(|d| d.bg(cx.theme().secondary))
                .focus_visible(|d| d.border_color(focus))
                .cursor_pointer()
                .child(
                    div()
                        .border_1()
                        .border_color(edge)
                        .rounded(px(4.))
                        .overflow_hidden()
                        .child(picture),
                )
                .child(
                    div()
                        .text_sm()
                        .when(!selected, |d| d.text_color(cx.theme().muted_foreground))
                        .child(label),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.change(cx, |s| s.mode = value)))
                .test_support()
        });
        div().grid().grid_cols(3).gap(px(10.)).children(tiles)
    }

    /// The sliders, behind a row that opens them.
    fn interface(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let open = self.interface_open;
        let hint = "Text size, contrast, menus and corners";
        let header = fold("themespace-interface", "Interface", hint, open, cx).on_click(
            cx.listener(|this, _, _, cx| {
                this.interface_open = !this.interface_open;
                cx.notify();
            }),
        );
        card(cx)
            .overflow_hidden()
            .child(header.test_support())
            .when(open, |d| d.children(self.slider_rows(window, cx)))
    }

    fn slider_rows(&self, window: &mut Window, cx: &mut Context<Self>) -> Vec<Div> {
        let shown = shown(cx);
        let mut rows = Vec::new();
        for (control, state) in &self.controls {
            // The theme moves the sliders too, not only the pointer.
            let value = control.get(settings(cx), shown) as f32;
            if state.read(cx).value() != SliderValue::Single(value) {
                state.update(cx, |state, cx| state.set_value(value, window, cx));
            }
            let reset = control.is_changed(settings(cx)).then(|| {
                let control = control.clone();
                let label = format!("Reset {}", control.label.to_lowercase());
                Button::new(SharedString::from(label.clone()))
                    .label("Reset")
                    .accessibility_label(label)
                    .tooltip("Go back to what the theme says")
                    .ghost()
                    .xsmall()
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.change(cx, |s| control.reset(s))),
                    )
            });
            let controls = h_flex()
                .gap_3()
                .children(reset)
                .child(
                    Slider::new(state)
                        .accessibility_label(control.label)
                        .w(px(150.)),
                )
                .child(
                    div()
                        .w(px(54.))
                        .py_0p5()
                        .rounded(cx.theme().radius)
                        .bg(cx.theme().secondary)
                        .text_sm()
                        .font_family(cx.theme().mono_font_family.clone())
                        .text_center()
                        .child(control.text(settings(cx), shown)),
                );
            rows.push(row(control.label, control.hint, controls, cx));
        }
        rows
    }

    fn say(&self, cx: &App) -> Option<Div> {
        let (text, problem) = match self.message.clone()? {
            Message::Done(text) => (text, false),
            Message::Problem(text) => (text, true),
            #[cfg(feature = "online")]
            Message::Locked(text, _) => (text, true),
        };
        Some(
            div().child(
                div()
                    .id("themespace-message")
                    .role(Kind::Status)
                    .aria_label(text.clone())
                    .text_sm()
                    // Many themes' error colour is too faint to read, so only the bar wears it.
                    .when(problem, |d| {
                        d.pl_2().border_l_3().border_color(cx.theme().danger)
                    })
                    .child(text)
                    .test_support(),
            ),
        )
    }

    fn is_online(&self) -> bool {
        #[cfg(feature = "online")]
        return self.online;
        #[cfg(not(feature = "online"))]
        false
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

    #[cfg(not(feature = "online"))]
    fn signing_in_box(&self, _: &mut Context<Self>) -> Option<Div> {
        None
    }

    #[cfg(not(feature = "online"))]
    fn account_line(&self, _: &mut Context<Self>) -> Option<Div> {
        None
    }

    #[cfg(not(feature = "online"))]
    fn load_explore(&mut self, _: bool, _: &mut Context<Self>) {}
}

impl Render for AppearancePanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "online")]
        self.read_login();
        let page = self.main(window, cx);
        let browser = self.browser_window(window, cx);
        let over = (!self.floats).then(|| self.over(window, cx)).flatten();
        page.w(relative(1.))
            .text_color(cx.theme().foreground)
            .children(browser)
            .children(over)
    }
}

fn name_of<'a>(settings: &'a Settings, id: &str) -> &'a str {
    settings.find(id).map_or("", |t| &t.name)
}

fn word(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::Light => "light",
        Appearance::Dark => "dark",
    }
}

/// The appearance on screen.
fn shown(cx: &App) -> Appearance {
    if cx.theme().is_dark() {
        Appearance::Dark
    } else {
        Appearance::Light
    }
}

/// Themes hold no transparency, so a picked one is left out.
pub(crate) fn solid(color: Hsla) -> Color {
    let c = color.to_rgb();
    let channel = |v: f32| (v * 255.0).round() as u8;
    Color {
        r: channel(c.r),
        g: channel(c.g),
        b: channel(c.b),
    }
}

fn heading(text: impl Into<SharedString>) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).child(text.into())
}

/// Words that screen readers say when they change, such as why nothing is shown.
fn status(id: &'static str, text: impl Into<SharedString>) -> impl IntoElement {
    let text = text.into();
    div()
        .id(id)
        .role(Kind::Status)
        .aria_label(text.clone())
        .child(text)
        .test_support()
}

fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

/// A bordered box, as the panel's sections and windows are.
fn card(cx: &App) -> Div {
    v_flex()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().secondary.opacity(0.25))
}

/// A small button with only a picture. `label` is what it's called aloud.
fn icon_button(
    id: impl Into<SharedString>,
    picture: Icon,
    hint: &'static str,
    label: impl Into<SharedString>,
) -> Button {
    Button::new(id.into())
        .icon(picture)
        .ghost()
        .small()
        .tooltip(hint)
        .accessibility_label(label)
}

/// The row at the top of a card that opens the rest of it.
fn fold(
    id: &'static str,
    label: &'static str,
    hint: impl Into<SharedString>,
    open: bool,
    cx: &App,
) -> Stateful<Div> {
    let muted = cx.theme().muted_foreground;
    h_flex()
        .id(id)
        .role(Kind::Button)
        .aria_label(label)
        .aria_expanded(open)
        .tab_index(0)
        .gap_3()
        .justify_between()
        .px_4()
        .py(px(10.))
        .min_h(px(58.))
        .cursor_pointer()
        .hover(|d| d.bg(cx.theme().secondary.opacity(0.5)))
        .focus_visible(|d| d.border_1().border_color(cx.theme().ring))
        .child(
            v_flex()
                .min_w_0()
                .gap(px(3.))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(label))
                .child(quiet(hint, cx).truncate()),
        )
        .child(
            match open {
                true => icon::down(),
                false => icon::right(),
            }
            .flex_none()
            .text_color(muted),
        )
}

/// A label and its explanation on the left, the control on the right.
fn row(
    label: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    control: impl IntoElement,
    cx: &App,
) -> Div {
    h_flex()
        .gap_3()
        .justify_between()
        .px_4()
        .py(px(11.))
        .border_t_1()
        .border_color(cx.theme().border)
        .child(
            v_flex()
                .gap(px(3.))
                .child(div().font_weight(FontWeight::MEDIUM).child(label.into()))
                .child(quiet(hint, cx)),
        )
        .child(control)
}

fn spinner() -> Spinner {
    Spinner::new().icon(picture::loader()).small()
}

/// Whatever the copy says it copied.
fn copy(text: String, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
}
