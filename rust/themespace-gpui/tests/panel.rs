use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, ClipboardItem, Context, Entity,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Point, Render, Role,
    StatefulInteractiveElement as _, Styled as _, TestAppContext, Window, WindowBounds,
    WindowOptions,
    base::TestSupportExt as _,
    component::{ActiveTheme as _, Root, ThemeMode, button::Button},
    div, point, px, rgb, size,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use themespace_gpui::{
    AppearancePanel, Changed, apply, hsla, settings, theme_config,
    themespace::{
        Appearance::{self, Dark, Light},
        Mode, Settings, Theme,
        hub::{Change, Hub, Pair},
    },
};

struct App {
    window: AnyWindowHandle,
    panel: Entity<AppearancePanel>,
    host: Entity<Host>,
    saves: Rc<Cell<usize>>,
}

/// An app's window: the settings page with the panel, or another page, and the
/// editor over either.
struct Host {
    panel: Entity<AppearancePanel>,
    /// The settings page is open.
    settings: bool,
    /// The app draws the editor over every page.
    floats: bool,
    /// Times the other page's button was pressed.
    pressed: Rc<Cell<usize>>,
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match self.settings {
            true => div().child(self.panel.clone()),
            false => {
                // Text isn't drawn in these tests; tests/pictures.rs points at some.
                let dot = |label: &'static str, color: gpui_kit::Hsla| {
                    let dot = div().id(label).role(Role::Image).aria_label(label);
                    dot.size(px(20.)).bg(color).test_support()
                };
                div()
                    .child(
                        Button::new("elsewhere")
                            .outline()
                            .label("Elsewhere")
                            .on_click(cx.listener(|this, _, _, _| {
                                this.pressed.set(this.pressed.get() + 1);
                            })),
                    )
                    .child(dot("Went wrong", cx.theme().danger))
                    .child(dot("Its own", rgb(0x12_ff_e3).into()))
            }
        };
        let editor = self
            .floats
            .then(|| AppearancePanel::over_every_page(&self.panel, window, cx));
        div().size_full().child(page).children(editor)
    }
}

fn open(mode: Mode, cx: &mut TestAppContext) -> App {
    let slot = Rc::new(Cell::new(None));
    let hosts = Rc::new(Cell::new(None));
    let saves = Rc::new(Cell::new(0));
    let opening = cx.update(|cx| {
        gpui_kit::init(cx);
        let mut settings = Settings::default();
        settings.mode = mode;
        apply(settings, cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: size(px(760.), px(1200.)),
            })),
            ..Default::default()
        };
        let (slot, hosts, saves) = (slot.clone(), hosts.clone(), saves.clone());
        cx.open_window(options, move |window, cx| {
            let panel = cx.new(|cx| {
                let mut panel = AppearancePanel::new(window, cx);
                // Nor share anything with this computer's own apps.
                panel.hub = None;
                // Nothing in a test may reach the real ThemeSpace.
                #[cfg(feature = "online")]
                {
                    panel.server = "http://127.0.0.1:1".to_owned();
                    // Nor touch this computer's own sign-in.
                    panel.login_file = None;
                }
                panel
            });
            cx.subscribe(&panel, move |_, _: &Changed, _| saves.set(saves.get() + 1))
                .detach();
            slot.set(Some(panel.clone()));
            let host = cx.new(|_| Host {
                panel,
                settings: true,
                floats: false,
                pressed: Rc::default(),
            });
            hosts.set(Some(host.clone()));
            cx.new(|cx| Root::new(host, window, cx))
        })
    });
    cx.run_until_parked();
    let window = cx.foreground_executor().block_test(opening).unwrap();
    App {
        window: window.into(),
        panel: slot.take().unwrap(),
        host: hosts.take().unwrap(),
        saves,
    }
}

impl App {
    /// Clicks whatever is announced with this name.
    fn click(&self, label: &str, cx: &mut TestAppContext) {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            let at = window.find_by_label(label).bounds().center();
            window.drag(at, at, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    fn bounds(&self, label: &str, cx: &mut TestAppContext) -> Bounds<Pixels> {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.find_by_label(label).bounds()
        })
        .unwrap()
    }
    fn drag(&self, from: Point<Pixels>, to: Point<Pixels>, cx: &mut TestAppContext) {
        cx.update_window(self.window, |_, window, cx| window.drag(from, to, cx))
            .unwrap();
        cx.run_until_parked();
    }
    /// Turns the wheel over what has this label.
    fn scroll_over(&self, label: &str, down: f32, cx: &mut TestAppContext) {
        let at = self.bounds(label, cx).center();
        cx.update_window(self.window, |_, window, cx| {
            window.dispatch_event(
                gpui_kit::PlatformInput::Scroll(gpui_kit::ScrollEvent {
                    position: at,
                    delta: gpui_kit::ScrollDelta::Pixels(point(px(0.), px(-down))),
                    ..Default::default()
                }),
                cx,
            );
        })
        .unwrap();
        cx.run_until_parked();
    }
    fn host(&self, cx: &mut TestAppContext, change: impl FnOnce(&mut Host)) {
        self.host.update(cx, |host, cx| {
            change(host);
            cx.notify();
        });
        cx.run_until_parked();
    }
    /// Whether it's in the part of the window with this ID.
    #[cfg(feature = "online")]
    fn shows_in(&self, part: &'static str, label: &str, cx: &mut TestAppContext) -> bool {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.within(part).try_find_by_label(label).is_some()
        })
        .unwrap()
    }
    fn shows(&self, label: &str, cx: &mut TestAppContext) -> bool {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.try_find_by_label(label).is_some()
        })
        .unwrap()
    }
    /// The minimized editor's buttons that have their name beside them.
    fn named(&self, cx: &mut TestAppContext) -> Vec<&'static str> {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            ["Open", "Inspect", "Expand", "Close"]
                .into_iter()
                .filter(|name| !window.find_all(name_id(name)).is_empty())
                .collect()
        })
        .unwrap()
    }
    /// What the editor's title says while it shows where a colour is used.
    #[cfg(feature = "inspect")]
    fn inspecting(&self, cx: &mut TestAppContext) -> String {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            let found = window.find_all("themespace-inspecting");
            let label = found.first().and_then(|found| found.label());
            label.unwrap_or_default().to_string()
        })
        .unwrap()
    }
    fn point_at(&self, to: Point<Pixels>, cx: &mut TestAppContext) {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseMove(gpui_kit::MouseMoveEvent {
                    position: to,
                    ..Default::default()
                }),
                cx,
            );
        })
        .unwrap();
        cx.run_until_parked();
    }
    fn press(&self, keys: &str, cx: &mut TestAppContext) {
        cx.update_window(self.window, |_, window, cx| window.press(keys, cx))
            .unwrap();
        cx.run_until_parked();
    }
    /// Replaces what a field holds.
    fn fill(&self, label: &str, text: &str, cx: &mut TestAppContext) {
        self.click(label, cx);
        self.press("secondary-a", cx);
        self.press("backspace", cx);
        cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
        self.press("secondary-v", cx);
    }
}

fn shipped(id: &str) -> &'static Theme {
    Theme::all().iter().find(|t| t.id == id).unwrap()
}

fn background(id: &str, appearance: Appearance) -> gpui_kit::Hsla {
    hsla(shipped(id).colors(appearance).unwrap().background)
}

#[gpui_kit::test]
fn picking_a_theme_changes_the_app_and_asks_to_save_once(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    assert_eq!(app.saves.get(), 0, "drawing alone never saves");
    app.click("Matcha", cx);
    assert_eq!(app.saves.get(), 1);
    cx.update(|cx| {
        assert!(settings(cx).uses("matcha", Light) && settings(cx).uses("matcha", Dark));
        let matcha = shipped("matcha").colors(Dark).unwrap();
        assert_eq!(cx.theme().background, hsla(matcha.background));
        assert_eq!(cx.theme().button_primary, hsla(matcha.accent_fill));
    });
    // Choosing it again is not a change.
    app.click("Matcha", cx);
    assert_eq!(app.saves.get(), 1);
}

#[gpui_kit::test]
fn a_circle_picks_for_light_or_dark_only(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    app.click("Use Matcha for light", cx);
    cx.update(|cx| assert_eq!(cx.theme().background, background("comfy", Dark)));
    app.click("Light", cx);
    cx.update(|cx| {
        assert_eq!(cx.theme().mode, ThemeMode::Light);
        assert_eq!(cx.theme().background, background("matcha", Light));
    });
}

#[gpui_kit::test]
fn the_keyboard_picks_a_theme(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    // System, Light.
    app.press("tab", cx);
    app.press("tab", cx);
    app.press("enter", cx);
    cx.update(|cx| assert_eq!(settings(cx).mode, Mode::Light));
}

#[gpui_kit::test]
fn the_browser_searches_every_shipped_theme(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    assert!(!app.shows("Zenburn", cx));
    app.click("Add theme", cx);
    app.fill("Search themes", "zenb", cx);
    app.click("Zenburn", cx);
    cx.update(|cx| {
        assert!(settings(cx).uses("zenburn", Dark));
        assert!(settings(cx).uses("comfy", Light), "it is dark only");
    });
    app.click("Close", cx);
    assert!(app.shows("Zenburn", cx));
}

#[gpui_kit::test]
fn a_code_or_json_adds_a_theme_and_a_wrong_one_is_explained(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    app.click("Add theme", cx);
    app.click("Import", cx);
    let add = |text: &str, then: &str, cx: &mut TestAppContext| {
        let field = match text.starts_with('{') {
            true => "Theme JSON",
            false => "Theme code or link",
        };
        app.fill("Theme code or link", "", cx);
        app.fill(field, text, cx);
        app.click("Import theme", cx);
        assert!(app.shows(then, cx), "never saw {then:?}");
    };
    let wrong = "That isn't a theme code, link or JSON. Codes are 5 or 8 letters without vowels, like SHJLK or KQMX-HTZR.";
    add("hello", wrong, cx);
    app.click("Back", cx);
    app.click("Import", cx);
    assert!(!app.shows(wrong, cx), "it was about what was typed then");
    let refused = "Unsupported theme version. Choose a ThemeSpace version 1 JSON file.";
    add("{}", refused, cx);
    assert_eq!(app.saves.get(), 0, "a refused theme changes nothing");
    let code = cx.update(|cx| settings(cx).code("dracula").unwrap().to_lowercase());
    // A code doesn't say what it is, so it shows before the app wears it.
    add(&code, "Dracula", cx);
    assert_eq!(app.saves.get(), 0);
    app.click("Choose another", cx);
    add(&code, "Dracula", cx);
    app.click("Add", cx);
    assert!(app.shows("Now using Dracula.", cx));
    cx.update(|cx| assert!(settings(cx).uses("dracula", Dark)));
    app.click("Add theme", cx);
    app.click("Import", cx);
    app.fill("Theme JSON", "", cx);
    let mut mine = shipped("nord").clone();
    mine.id = "mine".to_owned();
    mine.name = "My own".to_owned();
    add(&mine.to_json(), "Trying My own", cx);
    app.click("Keep", cx);
    assert!(app.shows("Now using My own.", cx));
    cx.update(|cx| assert_eq!(settings(cx).added()[0].theme, mine));
    let saves = app.saves.get();
    app.click("Remove My own", cx);
    assert_eq!(app.saves.get(), saves, "opening the menu chooses nothing");
    assert_eq!(
        cx.update(|cx| settings(cx).added().len()),
        1,
        "it asks first"
    );
    app.click("Remove theme", cx);
    cx.update(|cx| assert!(settings(cx).added().is_empty()));
    assert!(!app.shows("My own", cx));
}

#[gpui_kit::test]
fn a_theme_can_be_made_and_changed(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    app.click("Create theme", cx);
    app.fill("Name", "", cx);
    app.click("Save theme", cx);
    assert!(app.shows("Give the theme a name.", cx));
    assert_eq!(app.saves.get(), 0);
    app.fill("Name", "Ember", cx);
    app.fill("Background code", "#102030", cx);
    app.click("Save theme", cx);
    assert!(app.shows("Saved Ember.", cx));
    let made = hsla(themespace_gpui::themespace::Color::hex(0x10_20_30));
    cx.update(|cx| assert_eq!(cx.theme().background, made));
    app.click("Edit Ember", cx);
    app.fill("Background code", "#405060", cx);
    let saves = app.saves.get();
    let changing = hsla(themespace_gpui::themespace::Color::hex(0x40_50_60));
    cx.update(|cx| assert_eq!(cx.theme().background, changing, "worn while it's made"));
    app.click("Cancel", cx);
    cx.update(|cx| assert_eq!(cx.theme().background, made));
    assert_eq!(app.saves.get(), saves);
}

/// A file in the temporary folder, empty to start with.
fn temp_file(name: &str) -> std::path::PathBuf {
    let name = format!("themespace-gpui-{}-{name}", std::process::id());
    let file = std::env::temp_dir().join(name);
    let _ = std::fs::remove_file(&file);
    file
}

impl App {
    fn disabled(&self, label: &str, cx: &mut TestAppContext) -> bool {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.find_by_label(label).disabled() == Some(true)
        })
        .unwrap()
    }
    fn make(&self, name: &str, cx: &mut TestAppContext) {
        self.click("Create theme", cx);
        self.fill("Name", name, cx);
        self.click("Save theme", cx);
        assert!(self.shows(&format!("Saved {name}."), cx));
    }
}

#[gpui_kit::test]
fn every_theme_made_here_goes_out_and_comes_back_in_one_file(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    app.click("Export or import themes", cx);
    assert!(app.disabled("Export your themes", cx), "nothing to export");
    app.press("escape", cx);
    for name in ["Ember", "Ash"] {
        app.make(name, cx);
    }
    let made = cx.update(|cx| settings(cx).added().to_vec());
    let file = temp_file("themes.json");
    app.click("Export or import themes", cx);
    app.click("Export your themes", cx);
    assert!(cx.did_prompt_for_new_path());
    let kept = file.clone();
    cx.simulate_new_path_selection(move |_| Some(kept));
    cx.run_until_parked();
    let name = file.file_name().unwrap().to_string_lossy().into_owned();
    assert!(app.shows(&format!("Saved your 2 themes to {name}."), cx));
    let saved = std::fs::read_to_string(&file).unwrap();
    assert_eq!(saved, cx.update(|cx| settings(cx).export()));

    cx.update(|cx| apply(Settings::default(), cx));
    app.click("Export or import themes", cx);
    app.click("Import themes", cx);
    let kept = file.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![kept]));
    cx.run_until_parked();
    assert!(app.shows("Added 2 themes.", cx));
    cx.update(|cx| {
        assert_eq!(settings(cx).added(), made);
        assert_eq!(
            settings(cx).theme(Dark).id,
            "comfy",
            "nothing in use changes"
        );
    });
    std::fs::remove_file(file).unwrap();
}

#[gpui_kit::test]
fn a_theme_file_can_be_chosen(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    app.click("Add theme", cx);
    app.click("Import", cx);
    let file = temp_file("theme.json");
    std::fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
    let choose = |cx: &mut TestAppContext| {
        app.click("Choose file", cx);
        let kept = file.clone();
        cx.simulate_path_prompt_response(move |_| Some(vec![kept]));
        cx.run_until_parked();
    };
    choose(cx);
    assert!(app.shows(
        "That file isn't a theme. Choose a ThemeSpace JSON file.",
        cx
    ));
    std::fs::write(&file, shipped("nord").to_json()).unwrap();
    choose(cx);
    assert!(app.shows("Trying Nord", cx));
    std::fs::remove_file(file).unwrap();
}

#[gpui_kit::test]
fn every_colour_can_be_changed(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    app.click("Customize Matcha as new theme", cx);
    assert!(!app.shows("Keywords code", cx));
    app.click("Advanced", cx);
    // Far down the list.
    app.scroll_over("Background code", 3000., cx);
    app.fill("Keywords code", "#ff00ff", cx);
    app.click("Save theme", cx);
    cx.update(|cx| {
        let mine = &settings(cx).added()[0].theme;
        assert_eq!(mine.name, "Matcha copy");
        let keyword = mine.colors(Dark).unwrap().syntax_keyword;
        assert_eq!(keyword.to_string(), "#ff00ff");
    });
}

fn name_id(name: &str) -> gpui_kit::SharedString {
    format!("themespace-{name}-name").into()
}

/// On a page without the panel, with the editor open.
fn elsewhere(cx: &mut TestAppContext) -> App {
    let app = open(Mode::Dark, cx);
    app.host(cx, |host| host.floats = true);
    app.click("Create theme", cx);
    app.host(cx, |host| host.settings = false);
    app
}

fn named(id: &str, name: &str) -> Theme {
    let mut theme = shipped(id).clone();
    theme.id = name.to_lowercase();
    theme.name = name.to_owned();
    theme
}

/// Pastes a theme's JSON, which the app wears at once.
fn try_json(app: &App, theme: &Theme, cx: &mut TestAppContext) {
    app.click("Add theme", cx);
    app.click("Import", cx);
    app.fill("Theme JSON", &theme.to_json(), cx);
    app.click("Import theme", cx);
}

fn wears(theme: &Theme, appearance: Appearance, cx: &mut TestAppContext) -> bool {
    let expected = hsla(theme.colors(appearance).unwrap().background);
    cx.update(|cx| cx.theme().background == expected)
}

#[gpui_kit::test]
fn pasted_json_is_worn_and_saved_only_when_kept(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    app.host(cx, |host| host.floats = true);
    let before = cx.update(|cx| settings(cx).clone());
    let ember = named("zenburn", "Ember");
    try_json(&app, &ember, cx);
    assert!(app.shows("Trying Ember", cx) && !app.shows("Theme JSON", cx));
    assert!(wears(&ember, Dark, cx));
    assert_eq!(cx.update(|cx| settings(cx).clone()), before);
    // It stays on other pages, and the keyboard is on it.
    app.host(cx, |host| host.settings = false);
    assert!(app.shows("Trying Ember", cx) && wears(&ember, Dark, cx));
    app.press("tab", cx);
    app.press("enter", cx);
    assert!(!app.shows("Trying Ember", cx));
    assert!(wears(shipped("comfy"), Dark, cx));
    assert_eq!(cx.update(|cx| settings(cx).clone()), before);
    assert_eq!(app.saves.get(), 0);

    app.host(cx, |host| host.settings = true);
    try_json(&app, &ember, cx);
    app.click("Keep", cx);
    assert!(app.shows("Now using Ember.", cx) && wears(&ember, Dark, cx));
    assert_eq!(app.saves.get(), 1);
    cx.update(|cx| {
        assert_eq!(settings(cx).added()[0].theme, ember);
        assert!(settings(cx).uses("ember", Dark));
    });
}

/// Its only half shows, and keeping it keeps exactly that.
#[gpui_kit::test]
fn a_dark_theme_turns_a_light_app_dark_while_its_tried(cx: &mut TestAppContext) {
    let app = open(Mode::Light, cx);
    let ember = named("zenburn", "Ember");
    try_json(&app, &ember, cx);
    assert!(wears(&ember, Dark, cx));
    assert_eq!(cx.update(|cx| settings(cx).mode), Mode::Light);
    app.click("Go back", cx);
    assert!(wears(shipped("comfy"), Light, cx));
    try_json(&app, &ember, cx);
    app.click("Keep", cx);
    assert_eq!(cx.update(|cx| settings(cx).mode), Mode::Dark);
    assert!(wears(&ember, Dark, cx));
}

#[gpui_kit::test]
fn using_or_making_another_theme_ends_the_trying(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    let ember = named("zenburn", "Ember");
    try_json(&app, &ember, cx);
    // Even the one that's already in use.
    app.click("Comfy", cx);
    assert!(!app.shows("Trying Ember", cx) && wears(shipped("comfy"), Dark, cx));
    try_json(&app, &ember, cx);
    app.click("Create theme", cx);
    assert!(!app.shows("Trying Ember", cx) && wears(shipped("comfy"), Dark, cx));
    // A theme being made isn't lost to one being tried.
    app.click("Minimize", cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    cx.run_until_parked();
    try_json(&app, &ember, cx);
    assert!(app.shows("Save or close the theme you're making first.", cx));
    assert!(!app.shows("Trying Ember", cx) && app.shows("Open theme editor", cx));
    assert!(cx.update(|cx| settings(cx).added().is_empty()));
}

/// The app may change its settings itself, which mustn't end the trying unseen.
#[gpui_kit::test]
fn a_tried_theme_stays_on_when_the_app_changes_something(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    let ember = named("zenburn", "Ember");
    try_json(&app, &ember, cx);
    cx.update(|cx| apply(Settings::default(), cx));
    cx.run_until_parked();
    assert!(app.shows("Trying Ember", cx) && wears(&ember, Dark, cx));
}

#[gpui_kit::test]
fn the_editor_stays_while_people_look_at_other_pages(cx: &mut TestAppContext) {
    let app = elsewhere(cx);
    assert!(!app.shows("System", cx));
    let (close, save) = (app.bounds("Close", cx), app.bounds("Save theme", cx));
    assert!(
        close.right() > px(700.) && save.bottom() > px(1150.),
        "{save:?}"
    );
    app.fill("Background code", "#102030", cx);
    let made = hsla(themespace_gpui::themespace::Color::hex(0x10_20_30));
    cx.update(|cx| assert_eq!(cx.theme().background, made));
    app.click("Elsewhere", cx);
    assert_eq!(
        app.host.read_with(cx, |h, _| h.pressed.get()),
        1,
        "the app goes on working"
    );
    app.fill("Name", "Ember", cx);
    app.click("Save theme", cx);
    assert_eq!(app.saves.get(), 1);
    cx.update(|cx| {
        assert_eq!(settings(cx).added()[0].theme.name, "Ember");
        assert_eq!(cx.theme().background, made);
    });
    assert!(!app.shows("Close", cx));
}

#[gpui_kit::test]
fn the_editor_can_fill_the_window_or_be_moved(cx: &mut TestAppContext) {
    let app = elsewhere(cx);
    let before = app.bounds("Close", cx);
    app.click("Expand", cx);
    assert!(app.bounds("Close", cx).top() < px(60.));
    assert!(app.shows("New note", cx) || app.shows("Back to the corner", cx));
    app.click("Back to the corner", cx);
    assert_eq!(app.bounds("Close", cx), before);

    // Dragged by its title, between the name and the buttons.
    let grip = point(before.left() - px(200.), before.center().y);
    app.drag(grip, grip - point(px(200.), px(90.)), cx);
    let moved = app.bounds("Close", cx);
    assert_eq!(before.origin - moved.origin, point(px(200.), px(90.)));
    // It keeps its place from the corner, and never leaves the window.
    cx.simulate_window_resize(app.window, size(px(700.), px(1000.)));
    cx.run_until_parked();
    let after = app.bounds("Close", cx);
    assert_eq!(moved.origin - after.origin, point(px(60.), px(200.)));
    cx.simulate_window_resize(app.window, size(px(420.), px(600.)));
    cx.run_until_parked();
    assert!(app.bounds("Minimize", cx).left() > px(0.));
}

#[gpui_kit::test]
fn it_can_be_minimized_to_a_circle_that_grows_back(cx: &mut TestAppContext) {
    let app = elsewhere(cx);
    let settle = |cx: &mut TestAppContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
    };
    let before = app.bounds("Close", cx);
    let grip = point(before.left() - px(200.), before.center().y);
    app.drag(grip, grip - point(px(200.), px(90.)), cx);
    let moved = app.bounds("Close", cx);

    app.click("Minimize", cx);
    settle(cx);
    assert!(!app.shows("Close", cx) && !app.shows("Name", cx));
    let circle = app.bounds("Open theme editor", cx);
    let window = cx
        .update_window(app.window, |_, window, _| window.viewport_size())
        .unwrap();
    assert_eq!(circle.size, size(px(56.), px(56.)));
    assert_eq!(
        circle.bottom_right(),
        point(window.width - px(16.), window.height - px(16.))
    );
    // The first press shows the buttons, the second opens it.
    app.click("Open theme editor", cx);
    settle(cx);
    assert!(app.shows("Close", cx) && !app.shows("Name", cx));
    app.click("Open theme editor", cx);
    settle(cx);
    assert_eq!(app.bounds("Close", cx), moved);

    // With less motion it's there at once.
    cx.update(|cx| cx.set_reduce_motion(true));
    app.click("Minimize", cx);
    assert_eq!(app.bounds("Open theme editor", cx), circle);
}

#[gpui_kit::test]
fn a_tap_stretches_the_circle_and_one_elsewhere_closes_it(cx: &mut TestAppContext) {
    let app = elsewhere(cx);
    let settle = |cx: &mut TestAppContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
    };
    let id = Cell::new(0);
    let tap = |at: Point<Pixels>, cx: &mut TestAppContext| {
        id.set(id.get() + 1);
        for phase in [gpui_kit::TouchPhase::Started, gpui_kit::TouchPhase::Ended] {
            cx.update_window(app.window, |_, window, cx| {
                window.render_frame(cx);
                window.dispatch_event(
                    gpui_kit::PlatformInput::Touch(gpui_kit::TouchEvent {
                        id: gpui_kit::TouchId(id.get()),
                        phase,
                        position: at,
                        predicted_position: None,
                        force: None,
                    }),
                    cx,
                );
            })
            .unwrap();
            cx.run_until_parked();
        }
        app.shows("Close", cx);
        settle(cx);
    };
    app.click("Minimize", cx);
    settle(cx);
    let brush = app.bounds("Open theme editor", cx).center();
    tap(brush, cx);
    assert!(app.shows("Close", cx) && !app.shows("Name", cx));
    let all = match cfg!(feature = "inspect") {
        true => vec!["Open", "Inspect", "Expand", "Close"],
        false => vec!["Open", "Expand", "Close"],
    };
    assert_eq!(app.named(cx), all);
    tap(point(px(300.), px(500.)), cx);
    assert!(!app.shows("Close", cx), "a tap elsewhere closes it");
    tap(brush, cx);
    // The name works like its button.
    let name = cx
        .update_window(app.window, |_, window, cx| {
            window.render_frame(cx);
            window.find_all(name_id("Expand"))[0].bounds()
        })
        .unwrap();
    assert!(name.right() < app.bounds("Expand", cx).left());
    tap(name.center(), cx);
    assert!(app.shows("Back to the corner", cx));
    app.click("Minimize", cx);
    settle(cx);
    tap(brush, cx);
    tap(brush, cx);
    assert!(app.shows("Name", cx), "a second tap opens the editor");
}

#[gpui_kit::test]
fn the_circle_stretches_under_the_pointer_to_show_its_buttons(cx: &mut TestAppContext) {
    let app = elsewhere(cx);
    let settle = |cx: &mut TestAppContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
    };
    let away = point(px(300.), px(300.));
    app.click("Minimize", cx);
    app.point_at(away, cx);
    settle(cx);
    assert!(!app.shows("Expand", cx) && !app.shows("Close", cx));
    let brush = app.bounds("Open theme editor", cx);

    app.point_at(brush.center(), cx);
    assert!(app.shows("Open theme editor", cx));
    settle(cx);
    let close = app.bounds("Close", cx);
    assert_eq!(
        app.bounds("Open theme editor", cx),
        brush,
        "the brush stays put"
    );
    // The pointer can reach the furthest button without it closing.
    app.point_at(close.center(), cx);
    settle(cx);
    assert_eq!(app.bounds("Close", cx), close);
    assert_eq!(app.named(cx), ["Close"], "only what's under the pointer");

    app.point_at(away, cx);
    app.shows("Close", cx);
    settle(cx);
    assert!(!app.shows("Close", cx), "it closes when the pointer leaves");

    app.point_at(brush.center(), cx);
    app.shows("Close", cx);
    settle(cx);
    app.click("Expand", cx);
    assert!(app.shows("Back to the corner", cx));
}

#[gpui_kit::test]
fn the_keyboard_reaches_the_minimized_buttons(cx: &mut TestAppContext) {
    let app = elsewhere(cx);
    cx.update(|cx| cx.set_reduce_motion(true));
    app.click("Minimize", cx);
    assert!(!app.shows("Close", cx));
    let mut tabs = 0;
    while !app.shows("Close", cx) {
        tabs += 1;
        assert!(tabs < 20, "the circle never took the focus");
        app.press("tab", cx);
    }
    // Open and maybe Inspect, then Expand.
    for _ in 0..if cfg!(feature = "inspect") { 3 } else { 2 } {
        app.press("tab", cx);
    }
    assert!(app.shows("Close", cx));
    app.press("enter", cx);
    assert!(app.shows("Back to the corner", cx));
}

#[cfg(feature = "inspect")]
#[gpui_kit::test]
fn a_colour_can_be_found_by_clicking_the_app(cx: &mut TestAppContext) {
    let app = elsewhere(cx);
    let click_at = |at: Point<Pixels>, cx: &mut TestAppContext| {
        app.point_at(at, cx);
        app.drag(at, at, cx);
    };
    let pressed = |cx: &TestAppContext| app.host.read_with(cx, |host, _| host.pressed.get());
    let beside = |bounds: Bounds<Pixels>, x: f32| point(bounds.left() + px(x), bounds.center().y);

    app.click("Inspect", cx);
    assert!(app.shows("Click something to find its color", cx));
    // Something the theme doesn't decide leaves them choosing.
    let own = app.bounds("Its own", cx);
    app.point_at(beside(own, 4.), cx);
    assert!(app.shows("Not from the theme", cx));
    click_at(beside(own, 4.), cx);
    assert!(app.shows("Stop inspecting", cx));

    let wrong = app.bounds("Went wrong", cx);
    click_at(beside(wrong, 4.), cx);
    assert_eq!(app.inspecting(cx), "Error · 1 use");
    assert!(!app.shows("Keywords", cx), "one of the eight");

    app.click("Inspect", cx);
    let button = app.bounds("Elsewhere", cx);
    click_at(beside(button, 0.5), cx);
    let found = app.inspecting(cx);
    assert!(found.starts_with("Borders · "), "{found}");
    assert!(app.shows("Keywords", cx), "not one of the eight");
    let row = app.bounds("Borders", cx);
    let (top, bottom) = (app.bounds("Minimize", cx), app.bounds("Save theme", cx));
    assert!(
        row.top() > top.bottom() + px(20.) && row.bottom() < bottom.top() - px(40.),
        "{row:?}"
    );
    app.click("Inspect", cx);
    click_at(point(px(200.), px(500.)), cx);
    let found = app.inspecting(cx);
    assert!(found.starts_with("Background · "), "{found}");
    assert_eq!(pressed(cx), 0, "the app never saw those clicks");
    click_at(button.center(), cx);
    assert_eq!(pressed(cx), 1, "and sees them again now");

    // A colour's name shows where it's used, and Escape stops choosing.
    app.click("Background", cx);
    assert_eq!(app.inspecting(cx), "");
    app.click("Background", cx);
    assert_eq!(app.inspecting(cx), found);
    app.click("Inspect", cx);
    app.press("escape", cx);
    assert!(app.shows("Inspect", cx) && app.shows("Save theme", cx));
}

#[cfg(feature = "inspect")]
#[gpui_kit::test]
fn a_colour_can_be_found_while_the_editor_is_minimized(cx: &mut TestAppContext) {
    let app = elsewhere(cx);
    cx.update(|cx| cx.set_reduce_motion(true));
    app.click("Minimize", cx);
    app.point_at(app.bounds("Open theme editor", cx).center(), cx);
    app.click("Inspect", cx);
    let wrong = app.bounds("Went wrong", cx);
    let wrong = point(wrong.left() + px(4.), wrong.center().y);
    app.point_at(wrong, cx);
    assert!(app.shows("Error", cx), "what's under the pointer");
    assert!(app.shows("Stop inspecting", cx), "it stays stretched");
    app.drag(wrong, wrong, cx);
    assert_eq!(app.inspecting(cx), "Error · 1 use");
    assert!(app.shows("Save theme", cx), "the editor is back");

    // A full page leaves nothing to point at, so it goes back to the corner.
    app.click("Expand", cx);
    app.click("Inspect", cx);
    assert!(app.shows("Expand", cx) && app.shows("Stop inspecting", cx));
}

#[cfg(feature = "files")]
#[gpui_kit::test]
fn a_picture_gives_a_theme_its_colours(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    app.click("Create theme", cx);
    let file = temp_file("picture.png");
    let choose = |cx: &mut TestAppContext| {
        app.click("Choose image", cx);
        let kept = file.clone();
        cx.simulate_path_prompt_response(move |_| Some(vec![kept]));
        cx.run_until_parked();
    };
    std::fs::write(&file, b"not a picture").unwrap();
    choose(cx);
    assert!(app.shows(
        "This image could not be read. Choose a PNG, JPG, WebP or GIF.",
        cx
    ));
    image::RgbImage::from_pixel(600, 400, image::Rgb([20u8, 22, 30]))
        .save(&file)
        .unwrap();
    choose(cx);
    let page = hsla(themespace_gpui::themespace::Color {
        r: 20,
        g: 22,
        b: 30,
    });
    cx.update(|cx| assert_eq!(cx.theme().background, page));
    app.click("Save theme", cx);
    cx.update(|cx| assert!(settings(cx).added()[0].theme.palette(Light).is_some()));
    std::fs::remove_file(file).unwrap();
}

#[gpui_kit::test]
fn dragging_a_slider_changes_the_app_and_reset_puts_it_back(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    assert!(!app.shows("Text size", cx), "the sliders start folded away");
    app.click("Interface", cx);
    cx.update_window(app.window, |_, window, cx| {
        window.render_frame(cx);
        let text_size = window.find_all("slider-bar-container")[0].bounds();
        window.drag(text_size.center(), text_size.top_right(), cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(settings(cx).changes.size, Some(22.0));
        assert_eq!(cx.theme().font_size, px(22.));
    });
    assert!(app.saves.get() > 0);
    app.click("Reset text size", cx);
    cx.update(|cx| assert_eq!(cx.theme().font_size, px(14.)));
}

#[gpui_kit::test]
fn parts_can_be_left_out(cx: &mut TestAppContext) {
    let app = open(Mode::Dark, cx);
    app.panel.update(cx, |panel, cx| {
        panel.library = false;
        cx.notify();
    });
    assert!(!app.shows("Add theme", cx) && !app.shows("Share Matcha", cx));
    assert!(app.shows("Matcha", cx));
    app.panel.update(cx, |panel, cx| {
        panel.themes = false;
        cx.notify();
    });
    assert!(!app.shows("Matcha", cx));
    assert!(app.shows("System", cx));
}

#[gpui_kit::test]
fn sizes_and_glass_reach_the_kit(cx: &mut TestAppContext) {
    open(Mode::Dark, cx);
    cx.update(|cx| {
        let mut next = settings(cx).clone();
        next.changes.size = Some(18.0);
        next.changes.code_size = Some(11.0);
        next.changes.glass = Some(40.0);
        apply(next, cx);
        assert_eq!(cx.theme().font_size, px(18.));
        assert_eq!(cx.theme().mono_font_size, px(11.));
        assert!((cx.theme().popover.a - 0.4).abs() < 0.01);
        assert_eq!(cx.theme().background.a, 1.0, "only menus and dialogs");
    });
}

#[test]
fn fonts_are_used_only_when_installed() {
    let mut theme = Theme::all()[0].clone();
    theme.fonts.body = Some("Inter".to_owned());
    let font = |installed: &[String]| {
        theme_config(&theme, Appearance::Dark, installed)
            .font_family
            .map(|f| f.to_string())
    };
    assert_eq!(font(&[]), None);
    assert_eq!(font(&["Inter".to_owned()]).as_deref(), Some("Inter"));
}

#[cfg(feature = "online")]
mod online {
    use std::{
        io::{BufRead as _, BufReader, Read as _, Write as _},
        net::TcpListener,
        thread,
        time::Duration,
    };

    use super::*;
    use themespace_gpui::themespace::{Pasted, upload_link};

    /// A stand-in for themespace.app that answers once for each path, in order.
    fn server(answers: &'static [(&str, bool)]) -> (String, thread::JoinHandle<()>) {
        let mut theme = shipped("nord").clone();
        theme.id = "shared".to_owned();
        theme.name = "Shared one".to_owned();
        let entry = format!(r#"{{"code":"BBBBBBBC","theme":{}}}"#, theme.to_json());
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let answering = thread::spawn(move || {
            for (expected, known) in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let first = lines.next().unwrap().unwrap();
                while !lines.next().unwrap().unwrap().is_empty() {}
                assert_eq!(first.split(' ').nth(1), Some(*expected));
                let found = if *known { entry.as_str() } else { "" };
                let (status, body) = match expected.starts_with("/api/themes") {
                    true => (200, format!(r#"{{"themes":[{found}]}}"#)),
                    false if *known => (200, entry.clone()),
                    false => (404, "{}".to_owned()),
                };
                write!(
                    stream,
                    "HTTP/1.1 {status} x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        (address, answering)
    }

    fn connect(app: &App, address: String, cx: &mut TestAppContext) {
        app.panel.update(cx, |panel, _| panel.server = address);
    }

    #[gpui_kit::test]
    fn explore_adds_a_published_theme_with_its_code(cx: &mut TestAppContext) {
        let (address, answering) = server(&[("/api/themes", true), ("/api/themes?q=zz", false)]);
        let app = open(Mode::Dark, cx);
        connect(&app, address, cx);
        app.click("Add theme", cx);
        app.click("Explore", cx);
        app.click("Use Shared one for dark", cx);
        cx.update(|cx| {
            let settings = settings(cx);
            assert!(settings.uses("shared", Dark) && !settings.uses("shared", Light));
            assert_eq!(settings.code("shared"), Some("BBBBBBBC"));
        });
        app.click("Search themes", cx);
        // Two letters, one question: it waits for typing to rest.
        app.press("z", cx);
        app.press("z", cx);
        cx.executor().advance_clock(Duration::from_millis(400));
        cx.run_until_parked();
        assert!(!app.shows_in("themespace-add", "Shared one", cx));
        answering.join().unwrap();
    }

    #[gpui_kit::test]
    fn a_code_is_looked_up_and_a_missing_one_explained(cx: &mut TestAppContext) {
        let (address, answering) = server(&[
            ("/api/codes/BBBBBBBD", false),
            ("/api/codes/BBBBBBBC", true),
        ]);
        let app = open(Mode::Dark, cx);
        connect(&app, address, cx);
        app.click("Add theme", cx);
        app.click("Import", cx);
        app.fill("Theme code or link", "BBBB-BBBD", cx);
        app.press("enter", cx);
        assert!(app.shows("No shared theme has the code BBBB-BBBD.", cx));
        app.fill("Theme code or link", "bbbb-bbbc", cx);
        app.click("Import theme", cx);
        app.click("Add", cx);
        assert!(app.shows("Now using Shared one.", cx));
        cx.update(|cx| assert!(settings(cx).uses("shared", Light)));
        answering.join().unwrap();
    }

    /// Gives each path its answer once, in order, and checks the token sent with it.
    fn script(
        answers: Vec<(&'static str, Option<&'static str>, u16, String)>,
    ) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let here = address.clone();
        let answering = thread::spawn(move || {
            for (path, token, status, body) in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut head = String::new();
                while !head.ends_with("\r\n\r\n") {
                    reader.read_line(&mut head).unwrap();
                }
                let field = |name: &str| {
                    let line = |l: &str| {
                        l.split_once(": ")
                            .map(|(k, v)| (k.to_owned(), v.to_owned()))
                    };
                    let mut fields = head.lines().filter_map(line);
                    fields
                        .find(|(k, _)| k.eq_ignore_ascii_case(name))
                        .map(|f| f.1)
                };
                let length = field("content-length").map_or(0, |l| l.parse().unwrap());
                reader.read_exact(&mut vec![0; length]).unwrap();
                assert_eq!(head.split(' ').nth(1), Some(path));
                let expected = token.map(|t| format!("Bearer {t}"));
                assert_eq!(field("authorization"), expected, "{path}");
                let body = body.replace("SERVER", &here);
                write!(
                    stream,
                    "HTTP/1.1 {status} x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        (address, answering)
    }
    const CODE: &str = r#"{"device_code":"d","user_code":"ABCDEFGH","verification_uri_complete":"SERVER/device?user_code=ABCDEFGH","expires_in":600,"interval":5}"#;

    fn login_file(name: &str) -> std::path::PathBuf {
        let name = format!("themespace-gpui-{}-{name}.json", std::process::id());
        let file = std::env::temp_dir().join(name);
        let _ = std::fs::remove_file(&file);
        file
    }

    #[gpui_kit::test]
    fn signing_in_opens_a_private_code(cx: &mut TestAppContext) {
        let mut theme = shipped("nord").clone();
        theme.id = "shared".to_owned();
        theme.name = "Shared one".to_owned();
        let entry = format!(r#"{{"code":"KQMXHTZR","theme":{}}}"#, theme.to_json());
        let (private, token) = ("/api/codes/KQMXHTZR", "/api/auth/device/token");
        let (address, answering) = script(vec![
            (private, None, 404, "{}".to_owned()),
            ("/api/auth/device/code", None, 200, CODE.to_owned()),
            (
                token,
                None,
                400,
                r#"{"error":"authorization_pending"}"#.to_owned(),
            ),
            (token, None, 200, r#"{"access_token":"secret"}"#.to_owned()),
            (
                "/api/session",
                Some("secret"),
                200,
                r#"{"user":{"id":"a","displayName":"Ada"}}"#.to_owned(),
            ),
            (private, Some("secret"), 200, entry),
            (
                "/api/session",
                Some("secret"),
                200,
                r#"{"ok":true}"#.to_owned(),
            ),
        ]);
        let app = open(Mode::Dark, cx);
        connect(&app, address.clone(), cx);
        let file = login_file("signs-in");
        let kept = file.clone();
        app.panel
            .update(cx, |panel, _| panel.login_file = Some(kept));
        app.click("Add theme", cx);
        app.click("Import", cx);
        app.fill("Theme code or link", "kqmx-htzr", cx);
        app.click("Import theme", cx);
        assert!(app.shows("If it's one of your private themes, sign in to add it.", cx));
        app.click("Sign in", cx);
        assert!(app.shows("ABCD-EFGH", cx));
        let page = format!("{address}/device?user_code=ABCDEFGH");
        assert_eq!(cx.opened_url(), Some(page));
        for _ in 0..2 {
            assert!(app.shows("ABCD-EFGH", cx), "until it's approved");
            cx.executor().advance_clock(Duration::from_secs(5));
            cx.run_until_parked();
        }
        app.click("Try it", cx);
        assert_eq!(app.saves.get(), 0);
        app.click("Keep", cx);
        assert!(app.shows("Now using Shared one.", cx));
        cx.update(|cx| assert_eq!(settings(cx).code("shared"), Some("KQMXHTZR")));
        assert!(file.exists());
        app.click("Add theme", cx);
        assert!(app.shows("Signed in as Ada", cx));
        app.click("Sign out", cx);
        assert!(!app.shows("Sign out", cx) && !file.exists());
        answering.join().unwrap();
    }

    #[gpui_kit::test]
    fn a_sign_in_can_be_cancelled_or_have_ended(cx: &mut TestAppContext) {
        let private = "/api/codes/KQMXHTZR";
        let (address, answering) = script(vec![
            (private, Some("old"), 404, "{}".to_owned()),
            (
                "/api/session",
                Some("old"),
                200,
                r#"{"user":null}"#.to_owned(),
            ),
            // Forgetting it here tells the server too.
            (
                "/api/session",
                Some("old"),
                200,
                r#"{"ok":true}"#.to_owned(),
            ),
            ("/api/auth/device/code", None, 200, CODE.to_owned()),
        ]);
        let file = login_file("ended");
        let saved = format!(r#"{{"server":"{address}","token":"old"}}"#);
        std::fs::write(&file, saved).unwrap();
        let app = open(Mode::Dark, cx);
        connect(&app, address, cx);
        app.panel
            .update(cx, |panel, _| panel.login_file = Some(file));
        app.click("Add theme", cx);
        assert!(app.shows("Sign out", cx));
        app.click("Import", cx);
        app.fill("Theme code or link", "kqmx-htzr", cx);
        app.click("Import theme", cx);
        assert!(app.shows("Your ThemeSpace sign-in ended.", cx));
        app.click("Sign in", cx);
        assert!(app.shows("ABCD-EFGH", cx));
        app.click("Cancel", cx);
        // It would be asked about by now, and nobody would answer.
        cx.executor().advance_clock(Duration::from_secs(6));
        cx.run_until_parked();
        assert!(!app.shows("ABCD-EFGH", cx));
        answering.join().unwrap();
    }

    #[gpui_kit::test]
    fn signing_in_is_in_the_account_menu(cx: &mut TestAppContext) {
        let token = "/api/auth/device/token";
        let mut theme = shipped("nord").clone();
        theme.id = "private-one".to_owned();
        theme.name = "Secret one".to_owned();
        let library = format!(
            r#"{{"owner":"a","items":[{{"kind":"theme","item":{},"sharing":{{"code":"KQMXHTZR","access":"private"}}}}]}}"#,
            theme.to_json()
        );
        let (address, answering) = script(vec![
            ("/api/auth/device/code", None, 200, CODE.to_owned()),
            (
                token,
                None,
                400,
                r#"{"error":"authorization_pending"}"#.to_owned(),
            ),
            (token, None, 200, r#"{"access_token":"secret"}"#.to_owned()),
            (
                "/api/session",
                Some("secret"),
                200,
                r#"{"user":{"id":"a","displayName":"Ada"}}"#.to_owned(),
            ),
            ("/api/library", Some("secret"), 200, library),
            (
                "/api/session",
                Some("secret"),
                200,
                r#"{"ok":true}"#.to_owned(),
            ),
        ]);
        let app = open(Mode::Dark, cx);
        connect(&app, address, cx);
        let file = login_file("menu");
        let kept = file.clone();
        app.panel
            .update(cx, |panel, _| panel.login_file = Some(kept));
        assert!(!app.shows("Sign in", cx), "no row of its own");
        app.click("Account", cx);
        app.click("Sign in to ThemeSpace", cx);
        assert!(app.shows("ABCD-EFGH", cx), "shown on the panel");
        for _ in 0..2 {
            cx.executor().advance_clock(Duration::from_secs(5));
            cx.run_until_parked();
        }
        assert!(file.exists() && !app.shows("ABCD-EFGH", cx));
        app.click("Account", cx);
        app.click("Themes in your account", cx);
        assert!(app.shows("Secret one", cx));
        assert!(app.shows("Signed in as Ada", cx));
        app.click("Close", cx);
        app.click("Account", cx);
        app.click("Sign out", cx);
        app.click("Account", cx);
        assert!(app.shows("Sign in to ThemeSpace", cx) && !app.shows("Sign out", cx));
        answering.join().unwrap();
        assert!(!file.exists());
    }

    #[gpui_kit::test]
    fn the_sign_in_link_can_be_copied_when_no_browser_opens(cx: &mut TestAppContext) {
        let (address, answering) =
            script(vec![("/api/auth/device/code", None, 200, CODE.to_owned())]);
        let app = open(Mode::Dark, cx);
        connect(&app, address.clone(), cx);
        app.panel
            .update(cx, |panel, _| panel.login_file = Some(login_file("copied")));
        app.click("Account", cx);
        app.click("Sign in to ThemeSpace", cx);
        app.click("Copy link", cx);
        let page = format!("{address}/device?user_code=ABCDEFGH");
        assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()), Some(page));
        assert!(app.shows("Copied", cx));
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        assert!(app.shows("Copy link", cx), "for a moment");
        answering.join().unwrap();
    }

    #[gpui_kit::test]
    fn a_made_theme_stays_here_until_it_is_uploaded(cx: &mut TestAppContext) {
        let app = open(Mode::Dark, cx);
        let address = "http://127.0.0.1:1";
        app.make("Ember", cx);
        app.click("Share Ember", cx);
        assert!(!app.shows("Copy link", cx), "it has no page yet");
        app.click("Upload to ThemeSpace", cx);
        let page = cx.opened_url().expect("a page opened");
        assert!(page.starts_with(&format!("{address}/#share=")));
        let theme = cx.update(|cx| settings(cx).added()[0].theme.clone());
        assert_eq!(Pasted::read(&page).unwrap(), Pasted::Theme(Box::new(theme)));
        assert!(app.shows("Opened Ember on ThemeSpace. Save or publish it there.", cx));
    }

    #[gpui_kit::test]
    fn a_link_that_was_copied_can_be_imported(cx: &mut TestAppContext) {
        let id = "0b5f7c1e-5d0c-4c0e-9f43-8f9f5a3c2d10";
        let mut theme = shipped("nord").clone();
        theme.id = "shared".to_owned();
        theme.name = "Shared one".to_owned();
        let entry = format!(r#"{{"code":"BBBBBBBC","theme":{}}}"#, theme.to_json());
        let published = format!("/api/themes/{id}");
        let (address, answering) = script(vec![(published.leak(), None, 200, entry)]);
        let app = open(Mode::Dark, cx);
        connect(&app, address.clone(), cx);
        app.click("Share Orchid", cx);
        app.click("Copy link", cx);
        let link = cx.read_from_clipboard().and_then(|c| c.text()).unwrap();
        let code = cx.update(|cx| settings(cx).code("orchid").unwrap().to_owned());
        assert_eq!(link, format!("{address}/themes/{code}"));
        assert!(app.shows("Copied a link to Orchid.", cx));
        // Only the ID is used: nobody's link can make the app ask elsewhere.
        let other = format!("https://example.com/themes/{id}");
        for (link, name) in [(link.as_str(), "Orchid"), (other.as_str(), "Shared one")] {
            app.click("Add theme", cx);
            app.click("Import", cx);
            app.fill("Theme code or link", link, cx);
            app.click("Import theme", cx);
            app.click("Try it", cx);
            assert!(app.shows(&format!("Trying {name}"), cx), "{name}");
            app.click("Keep", cx);
            assert!(app.shows(&format!("Now using {name}."), cx), "{name}");
        }
        answering.join().unwrap();
    }

    #[gpui_kit::test]
    fn explore_says_when_it_cannot_connect(cx: &mut TestAppContext) {
        let app = open(Mode::Dark, cx);
        app.click("Add theme", cx);
        app.click("Explore", cx);
        let problem = "Couldn't reach ThemeSpace. Check your connection and try again.";
        assert!(app.shows(problem, cx));
        assert!(app.shows("Try again", cx));
    }

    #[gpui_kit::test]
    fn an_app_can_stay_offline(cx: &mut TestAppContext) {
        let app = open(Mode::Dark, cx);
        app.panel.update(cx, |panel, _| panel.online = false);
        app.click("Add theme", cx);
        for online in ["Explore", "Mine", "Sign in"] {
            assert!(!app.shows(online, cx), "{online}");
        }
        app.click("Added", cx);
        assert!(app.shows("Nothing added yet", cx));
        app.click("Import", cx);
        app.fill("Theme code or link", "kqmx-htzr", cx);
        app.click("Import theme", cx);
        assert!(app.shows("This app has no theme with the code KQMX-HTZR.", cx));
        let link = "https://themespace.app/themes/0b5f7c1e-5d0c-4c0e-9f43-8f9f5a3c2d10";
        app.fill("Theme code or link", link, cx);
        app.click("Import theme", cx);
        let offline =
            "This app is offline, so it can't open this link. Use the theme's JSON instead.";
        assert!(app.shows(offline, cx));
        // This link carries the theme, so it needs nobody.
        let mut mine = shipped("nord").clone();
        mine.name = "Carried".to_owned();
        let link = upload_link("https://themespace.app", &mine);
        app.fill("Theme code or link", &link, cx);
        app.click("Import theme", cx);
        app.click("Add", cx);
        assert!(app.shows("Now using Carried.", cx));
        app.click("Copy Carried as JSON", cx);
        assert!(app.shows("Copied Carried as JSON.", cx));
    }
}

/// A folder to share through, and another app in it.
struct Elsewhere {
    folder: std::path::PathBuf,
    hub: Hub,
    settings: Settings,
}

impl Elsewhere {
    fn new(name: &str) -> Self {
        let folder = format!("themespace-gpui-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let _ = std::fs::remove_dir_all(&folder);
        // Any program that's there will do.
        let mut hub = Hub::of_program(&folder, "Paint", env!("CARGO_MANIFEST_DIR"));
        let mut settings = Settings::default();
        hub.share(&mut settings).unwrap();
        Self {
            folder,
            hub,
            settings,
        }
    }
    fn sync(&mut self) {
        self.hub.sync(&mut self.settings).unwrap();
    }
    fn meet(&self, app: &App, cx: &mut TestAppContext) {
        app.panel.update(cx, |panel, cx| {
            panel.hub = Some(self.folder.clone());
            cx.notify();
        });
    }
}

impl Drop for Elsewhere {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Until the app has looked at the folder again.
fn wait(cx: &mut TestAppContext) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
}

fn called(id: &str, name: &str) -> Theme {
    let mut theme = shipped(id).clone();
    theme.id = name.to_lowercase();
    theme.name = name.to_owned();
    theme
}

/// The app changes its settings without the panel.
fn alter(cx: &mut TestAppContext, edit: impl FnOnce(&mut Settings)) {
    cx.update(|cx| {
        let mut next = settings(cx).clone();
        edit(&mut next);
        apply(next, cx);
    });
}

#[gpui_kit::test]
fn an_app_shares_its_themes_once_someone_turns_it_on(cx: &mut TestAppContext) {
    let mut other = Elsewhere::new("share");
    other.settings.insert(called("nord", "Theirs"), None);
    other.sync();
    let app = open(Mode::Dark, cx);
    assert!(!app.shows("Other apps", cx), "without a folder");
    other.meet(&app, cx);
    alter(cx, |s| {
        s.insert(called("nord", "Mine"), None);
    });
    app.click("Other apps", cx);
    assert!(!app.shows("Group with Paint", cx));
    cx.update(|cx| assert!(settings(cx).find("theirs").is_none()));
    let saves = app.saves.get();
    app.click("Share themes", cx);
    assert_eq!(app.saves.get(), saves + 1, "it asks to save");
    cx.update(|cx| assert!(settings(cx).find("theirs").is_some()));
    other.sync();
    assert!(other.settings.find("mine").is_some());

    // One made here, and one removed there.
    app.click("Create theme", cx);
    app.click("Save theme", cx);
    other.sync();
    assert!(other.settings.find("my-theme").is_some());
    other.settings.remove("mine");
    other.sync();
    wait(cx);
    cx.update(|cx| assert!(settings(cx).find("mine").is_none()));

    app.click("Share themes", cx);
    cx.update(|cx| {
        assert!(!settings(cx).is_shared());
        assert!(settings(cx).find("theirs").is_some());
    });
    other.sync();
    assert!(other.hub.places().is_empty());
}

#[gpui_kit::test]
fn a_change_that_waits_in_the_hub_is_worn_and_not_saved(cx: &mut TestAppContext) {
    let mut other = Elsewhere::new("waiting");
    let app = open(Mode::Dark, cx);
    other.meet(&app, cx);
    app.click("Other apps", cx);
    app.click("Share themes", cx);
    let own = cx.update(|cx| cx.theme().background);
    let (before, saves) = (cx.update(|cx| settings(cx).clone()), app.saves.get());
    let board = other.hub.board().unwrap();
    let this = board.apps.iter().find(|app| app.name != "Paint").unwrap();
    let pairs = |id: &str| {
        let theme = shipped(id).clone();
        let pair = Pair {
            light: theme.clone(),
            dark: theme,
        };
        [(this.program.clone(), pair)].into()
    };
    let waiting = other.hub.wait().unwrap();
    waiting.show(&pairs("nord")).unwrap();
    wait(cx);
    cx.update(|cx| assert_eq!(cx.theme().background, background("nord", Dark)));

    // A page without the panel wears it too, and goes back.
    app.host(cx, |host| host.settings = false);
    waiting.show(&pairs("dracula")).unwrap();
    wait(cx);
    cx.update(|cx| assert_eq!(cx.theme().background, background("dracula", Dark)));
    drop(waiting);
    wait(cx);
    cx.update(|cx| {
        assert_eq!(cx.theme().background, own);
        assert_eq!(*settings(cx), before);
    });
    assert_eq!(app.saves.get(), saves);

    // Once accepted, it's the app's own.
    let waiting = other.hub.wait().unwrap();
    waiting.show(&pairs("nord")).unwrap();
    wait(cx);
    let change = Change::Wear(pairs("nord"));
    other.hub.change(&mut other.settings, &change).unwrap();
    drop(waiting);
    wait(cx);
    cx.update(|cx| {
        assert_eq!(cx.theme().background, background("nord", Dark));
        assert_eq!(settings(cx).theme(Dark).id, "nord");
    });
    assert_eq!(app.saves.get(), saves + 1);
}

#[gpui_kit::test]
fn a_grouped_app_changes_theme_with_the_others_on_any_page(cx: &mut TestAppContext) {
    let mut other = Elsewhere::new("group");
    other.settings.choose("dracula");
    other.sync();
    let app = open(Mode::Dark, cx);
    other.meet(&app, cx);
    app.click("Other apps", cx);
    app.click("Share themes", cx);
    cx.update(|cx| assert_ne!(cx.theme().background, background("dracula", Dark)));
    app.click("Group with Paint", cx);
    cx.update(|cx| assert_eq!(cx.theme().background, background("dracula", Dark)));
    assert!(app.shows("Leave group", cx));
    other.sync();
    assert!(other.settings.is_grouped());

    app.click("Orchid", cx);
    other.sync();
    assert_eq!(other.settings.theme(Dark).id, "orchid");

    // The app has a theme menu of its own too.
    alter(cx, |s| s.choose("matcha"));
    other.sync();
    assert_eq!(other.settings.theme(Dark).id, "matcha");

    // On a page without the panel, and with nobody touching the app.
    app.host(cx, |host| host.settings = false);
    let saves = app.saves.get();
    other.settings.choose("dracula");
    other.sync();
    wait(cx);
    cx.update(|cx| assert_eq!(cx.theme().background, background("dracula", Dark)));
    assert_eq!(app.saves.get(), saves + 1);
    wait(cx);
    assert_eq!(app.saves.get(), saves + 1, "only once");

    // Both change while apart: this one before it looks again.
    app.host(cx, |host| host.settings = true);
    other.settings.choose("nord");
    other.sync();
    alter(cx, |s| s.choose("gruvbox"));
    cx.update(|cx| {
        assert!(!settings(cx).is_grouped());
        assert_eq!(settings(cx).theme(Dark).id, "gruvbox");
    });
    let why =
        "This app and its group changed theme while apart. It kept its own, and left the group.";
    assert!(app.shows(why, cx));
    app.click("Group with Paint", cx);
    cx.update(|cx| assert_eq!(settings(cx).theme(Dark).id, "nord"));
    app.click("Leave group", cx);
    cx.update(|cx| {
        assert!(!settings(cx).is_grouped());
        assert_eq!(settings(cx).theme(Dark).id, "nord");
    });
    assert!(app.shows("Group with Paint", cx));
}

#[gpui_kit::test]
fn an_app_that_shared_before_still_does_when_it_opens(cx: &mut TestAppContext) {
    let mut other = Elsewhere::new("again");
    let app = open(Mode::Dark, cx);
    other.meet(&app, cx);
    // As saved the last time it ran.
    let mut before = Settings::default();
    Hub::new(&other.folder, "This").share(&mut before).unwrap();
    other.settings.insert(called("nord", "Theirs"), None);
    other.sync();
    cx.update(|cx| apply(before, cx));
    cx.update(|cx| assert!(settings(cx).find("theirs").is_some()));
}

#[gpui_kit::test]
fn a_theme_changed_in_two_apps_can_stay_as_it_is_here(cx: &mut TestAppContext) {
    settle("Keep this app's", "mine", cx);
}

#[gpui_kit::test]
fn a_theme_changed_in_two_apps_can_become_the_other_ones(cx: &mut TestAppContext) {
    settle("Use the other app's", "theirs", cx);
}

fn settle(answer: &str, kept: &str, cx: &mut TestAppContext) {
    let mut other = Elsewhere::new(answer);
    other.settings.insert(called("nord", "Rose"), None);
    other.sync();
    let app = open(Mode::Dark, cx);
    other.meet(&app, cx);
    app.click("Other apps", cx);
    app.click("Share themes", cx);
    app.click("Other apps", cx);
    assert!(!app.shows("Share themes", cx));
    let change = |settings: &mut Settings, description: &str| {
        let mut theme = settings.find("rose").unwrap().clone();
        theme.description = description.to_owned();
        settings.insert(theme, None);
    };
    change(&mut other.settings, "theirs");
    other.sync();
    alter(cx, |s| change(s, "mine"));
    // It opens by itself to ask.
    app.click(answer, cx);
    other.sync();
    assert_eq!(other.settings.find("rose").unwrap().description, kept);
    cx.update(|cx| assert_eq!(settings(cx).find("rose").unwrap().description, kept));
    assert!(!app.shows(answer, cx));
}
