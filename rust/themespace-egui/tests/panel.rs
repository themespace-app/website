use egui::TextStyle;
use egui_kittest::{
    Harness,
    kittest::{NodeT as _, Queryable as _},
};
use themespace_egui::{
    AppearancePanel, apply, color32,
    themespace::{
        Appearance::{self, Dark, Light},
        CONTROLS, Mode, Settings, Theme,
        hub::{Change, Hub, Pair},
    },
};

#[derive(Default)]
struct App {
    settings: Settings,
    panel: AppearancePanel,
    saves: usize,
    started: bool,
    hidden: bool,
    /// Calls `show_editor` after the page, which then also draws a page of its own.
    floats: bool,
    pressed: usize,
    drawn: egui::Color32,
}

fn harness(mode: Mode, height: f32) -> Harness<'static, App> {
    let mut app = App::default();
    app.settings.mode = mode;
    // Nor share anything with this computer's own apps.
    app.panel.hub = None;
    // Nothing in a test may reach the real ThemeSpace.
    #[cfg(feature = "online")]
    {
        app.panel.server = "http://127.0.0.1:1".to_owned();
        // Nor touch this computer's own sign-in.
        app.panel.login_file = None;
    }
    Harness::builder()
        .with_size(egui::vec2(860.0, height))
        // A window, a focused field and a theme each take a few to settle.
        .with_max_steps(10)
        .build_ui_state(
            |ui, app: &mut App| {
                if !app.started {
                    let mut fonts = egui::FontDefinitions::default();
                    let inter = include_bytes!("../examples/fonts/Inter.ttf");
                    let inter = egui::FontData::from_static(inter);
                    fonts.font_data.insert("Inter".to_owned(), inter.into());
                    let first = fonts.families.entry(egui::FontFamily::Proportional);
                    first.or_default().insert(0, "Inter".to_owned());
                    ui.ctx().set_fonts(fonts);
                    apply(ui.ctx(), &app.settings);
                    app.started = true;
                }
                egui::CentralPanel::default().show(ui, |ui| {
                    app.drawn = ui.visuals().panel_fill;
                    if !app.hidden && app.panel.show(ui, &mut app.settings) {
                        app.saves += 1;
                    }
                    if app.hidden && app.floats {
                        ui.label("Words on another page");
                        app.pressed += usize::from(ui.button("Elsewhere").clicked());
                        let bad = ui.visuals().error_fg_color;
                        ui.colored_label(bad, "Went wrong");
                        ui.colored_label(egui::Color32::from_rgb(1, 254, 3), "Its own");
                    }
                });
                if app.floats && app.panel.show_editor(ui, &mut app.settings) {
                    app.saves += 1;
                }
            },
            app,
        )
}

fn shipped(id: &str) -> &'static Theme {
    Theme::all().iter().find(|t| t.id == id).unwrap()
}

fn fill(h: &Harness<'_, App>) -> egui::Color32 {
    h.ctx.global_style().visuals.panel_fill
}

fn background(theme: &Theme, appearance: Appearance) -> egui::Color32 {
    color32(theme.colors(appearance).unwrap().background)
}

/// The one on top, when a window covers another.
fn press(h: &mut Harness<'_, App>, label: &str) {
    h.get_all_by_label(label).last().unwrap().click();
    h.run_steps(3);
}

fn click(h: &mut Harness<'_, App>, label: &str) {
    press(h, label);
    h.run();
}

fn says(h: &Harness<'_, App>, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

fn type_in(h: &mut Harness<'_, App>, label: &str, text: &str) {
    h.get_by_label(label).focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.key_press(egui::Key::Backspace);
    h.event(egui::Event::Paste(text.to_owned()));
    h.run();
}

#[test]
fn picking_a_theme_changes_the_app_and_asks_to_save_once() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.run();
    assert_eq!(h.state().saves, 0, "drawing alone never saves");
    click(&mut h, "Matcha");
    assert!(h.state().settings.uses("matcha", Light));
    assert!(h.state().settings.uses("matcha", Dark));
    assert_eq!(h.state().saves, 1);
    assert_eq!(fill(&h), background(shipped("matcha"), Dark));
}

#[test]
fn a_circle_picks_for_light_or_dark_only() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.run();
    click(&mut h, "Use Matcha for light");
    assert_eq!(fill(&h), background(shipped("comfy"), Dark));
    click(&mut h, "Light");
    assert_eq!(h.state().settings.mode, Mode::Light);
    assert_eq!(fill(&h), background(shipped("matcha"), Light));
}

/// egui hands out its style when a frame starts, so a theme applied during one
/// shows in the next. Nobody should have to move the mouse to see it.
#[test]
fn a_theme_applied_by_the_app_is_drawn_without_waiting_for_input() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.run();
    h.state_mut().settings.choose("nord");
    h.state_mut().started = false;
    h.run();
    assert_eq!(h.state().drawn, background(shipped("nord"), Dark));
}

#[test]
fn sizes_and_glass_reach_the_style() {
    let mut settings = Settings::default();
    settings.changes.size = Some(18.0);
    settings.changes.code_size = Some(11.0);
    settings.changes.glass = Some(40.0);
    let ctx = egui::Context::default();
    apply(&ctx, &settings);
    let style = ctx.style_of(egui::Theme::Dark);
    assert_eq!(style.text_styles[&TextStyle::Body].size, 18.0);
    assert_eq!(style.text_styles[&TextStyle::Monospace].size, 11.0);
    assert_eq!(style.visuals.window_fill.a(), 102);
    assert_eq!(style.visuals.panel_fill.a(), 255, "only menus and windows");
    settings.changes.glass = None;
    apply(&ctx, &settings);
    assert_eq!(ctx.style_of(egui::Theme::Dark).visuals.window_fill.a(), 255);
}

#[test]
fn a_moved_slider_can_be_put_back() {
    let mut h = harness(Mode::Dark, 1200.0);
    CONTROLS[0].set(&mut h.state_mut().settings, 18.0);
    h.run();
    assert!(!says(&h, "Reset text size"), "closed at first");
    click(&mut h, "Interface");
    click(&mut h, "Reset text size");
    assert_eq!(h.state().settings, {
        let mut plain = Settings::default();
        plain.mode = Mode::Dark;
        plain
    });
    assert!(h.query_by_label("Reset text size").is_none());
}

#[test]
fn the_browser_searches_every_shipped_theme() {
    let mut h = harness(Mode::Dark, 1600.0);
    h.run();
    assert!(h.query_by_label("Zenburn").is_none());
    click(&mut h, "Add theme");
    type_in(&mut h, "Search themes", "zenb");
    click(&mut h, "Zenburn");
    assert!(h.state().settings.uses("zenburn", Dark));
    assert!(h.state().settings.uses("comfy", Light), "it is dark only");
    click(&mut h, "Close");
    h.get_by_label("Zenburn");
}

#[test]
fn a_code_or_json_adds_a_theme_and_a_wrong_one_is_explained() {
    let mut h = harness(Mode::Dark, 1600.0);
    h.run();
    click(&mut h, "Add theme");
    click(&mut h, "Import");
    let add = |h: &mut Harness<'_, App>, text: &str| {
        let label = if text.starts_with('{') {
            "Theme JSON"
        } else {
            "Theme code or link"
        };
        type_in(h, "Theme code or link", "");
        type_in(h, label, text);
        click(h, "Import theme");
    };
    add(&mut h, "hello");
    h.get_by_label(
        "That isn't a theme code, link or JSON. Codes are 5 or 8 letters without vowels, like SHJLK or KQMX-HTZR.",
    );
    click(&mut h, "Back");
    click(&mut h, "Import");
    assert!(h.query_by_label_contains("isn't a theme code").is_none());
    add(&mut h, "{}");
    h.get_by_label("Unsupported theme version. Choose a ThemeSpace version 1 JSON file.");
    assert_eq!(h.state().settings.added(), []);
    assert_eq!(h.state().saves, 0, "{:?}", h.state().settings.changes);
    let code = h.state().settings.code("dracula").unwrap().to_owned();
    add(&mut h, &code.to_lowercase());
    // A code doesn't say what it is, so it shows before the app wears it.
    assert!(h.query_by_label_contains("By ").is_some() && h.state().saves == 0);
    click(&mut h, "Choose another");
    add(&mut h, &code);
    click(&mut h, "Add");
    h.get_by_label("Now using Dracula.");
    assert!(h.state().settings.uses("dracula", Dark));
    click(&mut h, "Add theme");
    click(&mut h, "Import");
    let mut mine = shipped("nord").clone();
    mine.id = "mine".to_owned();
    mine.name = "My own".to_owned();
    add(&mut h, &mine.to_json());
    click(&mut h, "Keep");
    h.get_by_label("Now using My own.");
    assert_eq!(h.state().settings.added()[0].theme, mine);
    click(&mut h, "Remove My own");
    assert_eq!(h.state().settings.added().len(), 1, "it asks first");
    click(&mut h, "Remove theme");
    assert!(h.state().settings.added().is_empty());
}

#[test]
fn a_theme_can_be_made_and_changed() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.run();
    click(&mut h, "Create theme");
    type_in(&mut h, "Name", "");
    click(&mut h, "Save theme");
    h.get_by_label("Give the theme a name.");
    assert_eq!(h.state().saves, 0);
    type_in(&mut h, "Name", "Ember");
    type_in(&mut h, "Background code", "#102030");
    click(&mut h, "Save theme");
    h.get_by_label("Saved Ember.");
    assert_eq!(fill(&h), egui::Color32::from_rgb(0x10, 0x20, 0x30));
    click(&mut h, "Edit Ember");
    type_in(&mut h, "Background code", "#405060");
    let saves = h.state().saves;
    assert_eq!(fill(&h), egui::Color32::from_rgb(0x40, 0x50, 0x60));
    click(&mut h, "Cancel");
    assert_eq!(fill(&h), egui::Color32::from_rgb(0x10, 0x20, 0x30));
    assert_eq!(h.state().saves, saves);
}

#[test]
fn every_theme_made_here_goes_out_and_comes_back_in_one_file() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.run();
    click(&mut h, "Export or import themes");
    assert!(
        h.get_by_label("Export your themes")
            .accesskit_node()
            .is_disabled(),
        "nothing to export"
    );
    h.key_press(egui::Key::Escape);
    h.run();
    for name in ["Ember", "Ash"] {
        click(&mut h, "Create theme");
        type_in(&mut h, "Name", name);
        click(&mut h, "Save theme");
    }
    let made = h.state().settings.added().to_vec();
    let file = h.state().settings.export();
    // Without the file window it's copied instead.
    #[cfg(not(feature = "files"))]
    {
        click(&mut h, "Export or import themes");
        h.get_by_label("Export your themes").click();
        let mut copied = None;
        for _ in 0..3 {
            h.step();
            let commands = &h.output().platform_output.commands;
            copied = copied.or_else(|| {
                commands.iter().find_map(|c| match c {
                    egui::OutputCommand::CopyText(text) => Some(text.clone()),
                    _ => None,
                })
            });
        }
        assert_eq!(copied.as_deref(), Some(file.as_str()));
        h.run();
        h.get_by_label("Copied your 2 themes as JSON.");
    }

    h.state_mut().settings = Settings::default();
    h.run();
    click(&mut h, "Add theme");
    click(&mut h, "Import");
    type_in(&mut h, "Theme JSON", &file);
    click(&mut h, "Import theme");
    h.get_by_label("Added 2 themes.");
    assert_eq!(h.state().settings.added(), made);
    assert_eq!(
        h.state().settings.theme(Dark).id,
        "comfy",
        "nothing in use changes"
    );
}

#[test]
fn every_colour_can_be_changed() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.run();
    click(&mut h, "Customize Matcha as new theme");
    assert!(!says(&h, "Keywords code"));
    click(&mut h, "Advanced");
    type_in(&mut h, "Keywords code", "#ff00ff");
    click(&mut h, "Save theme");
    let mine = &h.state().settings.added()[0].theme;
    assert_eq!(mine.name, "Matcha copy");
    let keyword = mine.colors(Dark).unwrap().syntax_keyword;
    assert_eq!(keyword.to_string(), "#ff00ff");
}

#[test]
fn a_colour_can_be_picked_by_eye() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.run();
    click(&mut h, "Create theme");
    click(&mut h, "Background color");
    let hue = h.get_by_label("Hue").rect();
    click(&mut h, "Shade");
    let middle = fill(&h);
    assert_ne!(middle, background(shipped("comfy"), Dark));
    // Green is a third of the way along.
    let green = hue.left_center() + egui::vec2(hue.width() / 3.0, 0.0);
    h.drag_at(green);
    h.drop_at(green);
    h.run();
    let [r, g, b, _] = fill(&h).to_array();
    assert!(g > r && g > b, "{r} {g} {b}");
    assert!(says(&h, "Hue"), "picking leaves it open");
}

/// Nobody should be left with colours they never chose.
#[test]
fn the_app_gets_its_theme_back_when_the_panel_goes_away() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.run();
    let before = fill(&h);
    click(&mut h, "Create theme");
    type_in(&mut h, "Background code", "#102030");
    assert_ne!(fill(&h), before);
    h.state_mut().hidden = true;
    h.run();
    assert_eq!(fill(&h), before);
    // It's still there to go on with.
    h.state_mut().hidden = false;
    h.run();
    assert_eq!(fill(&h), egui::Color32::from_rgb(0x10, 0x20, 0x30));
    assert_eq!(h.state().saves, 0);
}

/// Pastes a theme's JSON, which the app wears at once.
fn tells(h: &Harness<'_, App>, part: &str) -> bool {
    h.query_all_by_label_contains(part).next().is_some()
}

/// A folder to share through, and another app in it.
struct Elsewhere {
    folder: std::path::PathBuf,
    hub: Hub,
    settings: Settings,
}

impl Elsewhere {
    fn new(name: &str) -> Self {
        let folder = format!("themespace-egui-{}-{name}", std::process::id());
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
}

impl Drop for Elsewhere {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

#[test]
fn an_app_shares_its_themes_once_someone_turns_it_on() {
    let mut other = Elsewhere::new("share");
    other.settings.insert(named("nord", "Theirs"), None);
    other.sync();
    let mut h = harness(Mode::Dark, 1400.0);
    assert!(h.query_by_label("Other apps").is_none(), "without a folder");
    h.state_mut().panel.hub = Some(other.folder.clone());
    h.state_mut().settings.insert(named("nord", "Mine"), None);
    h.run();
    click(&mut h, "Other apps");
    assert!(h.query_by_label("Group with Paint").is_none());
    assert!(h.state().settings.find("theirs").is_none());
    let saves = h.state().saves;
    click(&mut h, "Share themes");
    assert_eq!(h.state().saves, saves + 1, "it asks to save");
    assert!(h.state().settings.find("theirs").is_some());
    assert!(says(&h, "Sharing themes with Paint"));
    other.sync();
    assert!(other.settings.find("mine").is_some());

    // One made here, and one removed there.
    click(&mut h, "Create theme");
    click(&mut h, "Save theme");
    other.sync();
    assert!(other.settings.find("my-theme").is_some());
    other.settings.remove("mine");
    other.sync();
    h.run();
    assert!(h.state().settings.find("mine").is_none());

    click(&mut h, "Share themes");
    assert!(!h.state().settings.is_shared());
    assert!(h.state().settings.find("theirs").is_some());
    other.sync();
    assert!(other.hub.places().is_empty());
}

#[test]
fn a_change_that_waits_in_the_hub_is_worn_and_not_saved() {
    let mut other = Elsewhere::new("waiting");
    let mut h = harness(Mode::Dark, 1400.0);
    h.state_mut().panel.hub = Some(other.folder.clone());
    h.state_mut().floats = true;
    h.run();
    click(&mut h, "Other apps");
    click(&mut h, "Share themes");
    let own = fill(&h);
    let (before, saves) = (h.state().settings.clone(), h.state().saves);
    let board = other.hub.board().unwrap();
    let app = board.apps.iter().find(|app| app.name != "Paint").unwrap();
    let pairs = |id: &str| {
        let theme = shipped(id).clone();
        let pair = Pair {
            light: theme.clone(),
            dark: theme,
        };
        [(app.program.clone(), pair)].into()
    };
    let waiting = other.hub.wait().unwrap();
    waiting.show(&pairs("nord")).unwrap();
    h.run();
    assert_eq!(fill(&h), background(shipped("nord"), Dark));
    assert!(says(&h, "Trying Nord from the hub. It isn't saved yet."));

    // A page without the panel wears it too, and goes back.
    h.state_mut().hidden = true;
    h.run();
    assert_eq!(fill(&h), background(shipped("nord"), Dark));
    waiting.show(&pairs("dracula")).unwrap();
    h.run();
    assert_eq!(fill(&h), background(shipped("dracula"), Dark));
    drop(waiting);
    h.run();
    assert_eq!(fill(&h), own);
    assert_eq!(h.state().settings, before);
    assert_eq!(h.state().saves, saves);

    // Once accepted, it's the app's own.
    let waiting = other.hub.wait().unwrap();
    waiting.show(&pairs("nord")).unwrap();
    h.run();
    let change = Change::Wear(pairs("nord"));
    other.hub.change(&mut other.settings, &change).unwrap();
    drop(waiting);
    h.run();
    assert_eq!(fill(&h), background(shipped("nord"), Dark));
    assert_eq!(h.state().settings.theme(Dark).id, "nord");
    assert_eq!(h.state().saves, saves + 1);
}

#[test]
fn a_grouped_app_changes_theme_with_the_others_on_any_page() {
    let mut other = Elsewhere::new("group");
    other.settings.choose("dracula");
    other.sync();
    let mut h = harness(Mode::Dark, 1400.0);
    h.state_mut().panel.hub = Some(other.folder.clone());
    h.state_mut().floats = true;
    h.run();
    click(&mut h, "Other apps");
    click(&mut h, "Share themes");
    assert_ne!(fill(&h), background(shipped("dracula"), Dark));
    click(&mut h, "Group with Paint");
    assert_eq!(fill(&h), background(shipped("dracula"), Dark));
    assert!(says(&h, "Grouped with Paint"));
    other.sync();
    assert!(other.settings.is_grouped());

    click(&mut h, "Orchid");
    other.sync();
    assert_eq!(other.settings.theme(Dark).id, "orchid");

    // The app has a theme menu of its own too.
    h.state_mut().settings.choose("matcha");
    h.run();
    other.sync();
    assert_eq!(other.settings.theme(Dark).id, "matcha");

    // On a page without the panel, and with nobody touching the app.
    h.state_mut().hidden = true;
    h.run();
    let saves = h.state().saves;
    other.settings.choose("dracula");
    other.sync();
    let woken = || h.ctx.has_requested_repaint();
    let mut waited = 0;
    while !woken() && waited < 100 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        waited += 1;
    }
    assert!(woken(), "another app's change wakes this one");
    h.run();
    assert_eq!(fill(&h), background(shipped("dracula"), Dark));
    assert_eq!(h.state().saves, saves + 1);

    // Both change while apart: this one before it looks again.
    h.state_mut().hidden = false;
    h.run();
    other.settings.choose("nord");
    other.sync();
    h.state_mut().settings.choose("gruvbox");
    h.run();
    assert!(!h.state().settings.is_grouped());
    assert_eq!(h.state().settings.theme(Dark).id, "gruvbox");
    assert!(tells(&h, "left the group"));
    click(&mut h, "Group with Paint");
    assert_eq!(h.state().settings.theme(Dark).id, "nord");
    click(&mut h, "Leave group");
    assert!(!h.state().settings.is_grouped());
    assert_eq!(h.state().settings.theme(Dark).id, "nord");
    assert!(says(&h, "Sharing themes with Paint"));
}

#[test]
fn a_theme_changed_in_two_apps_asks_which_to_keep() {
    for (answer, mine) in [("Keep this app's", true), ("Use the other app's", false)] {
        let mut other = Elsewhere::new(answer);
        other.settings.insert(named("nord", "Rose"), None);
        other.sync();
        let mut h = harness(Mode::Dark, 1400.0);
        h.state_mut().panel.hub = Some(other.folder.clone());
        h.run();
        click(&mut h, "Other apps");
        click(&mut h, "Share themes");
        click(&mut h, "Other apps");
        let change = |settings: &mut Settings, description: &str| {
            let mut theme = settings.find("rose").unwrap().clone();
            theme.description = description.to_owned();
            settings.insert(theme, None);
        };
        change(&mut other.settings, "theirs");
        other.sync();
        change(&mut h.state_mut().settings, "mine");
        h.run();
        assert!(tells(&h, "Rose was changed in two apps"));
        click(&mut h, answer);
        other.sync();
        let kept = if mine { "mine" } else { "theirs" };
        for settings in [&h.state().settings, &other.settings] {
            assert_eq!(settings.find("rose").unwrap().description, kept);
        }
        assert!(h.query_by_label(answer).is_none());
    }
}

fn try_json(h: &mut Harness<'_, App>, theme: &Theme) {
    press(h, "Add theme");
    press(h, "Import");
    type_in(h, "Theme JSON", &theme.to_json());
    click(h, "Import theme");
}

fn named(id: &str, name: &str) -> Theme {
    let mut theme = shipped(id).clone();
    theme.id = name.to_lowercase();
    theme.name = name.to_owned();
    theme
}

#[test]
fn pasted_json_is_worn_and_saved_only_when_kept() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.state_mut().floats = true;
    h.run();
    let before = h.state().settings.clone();
    let ember = named("zenburn", "Ember");
    try_json(&mut h, &ember);
    assert!(says(&h, "Trying Ember") && !says(&h, "Import a theme"));
    assert_eq!(fill(&h), background(&ember, Dark));
    assert!(h.state().settings == before && h.state().saves == 0);
    // It stays on other pages, and the keyboard is on it.
    h.state_mut().hidden = true;
    h.run();
    assert_eq!(h.state().drawn, background(&ember, Dark));
    h.key_press(egui::Key::Tab);
    h.run();
    assert!(h.get_by_label("Go back").is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(!says(&h, "Trying Ember"));
    assert_eq!(fill(&h), background(shipped("comfy"), Dark));
    assert!(h.state().settings == before && h.state().saves == 0);

    h.state_mut().hidden = false;
    h.run();
    try_json(&mut h, &ember);
    click(&mut h, "Keep");
    h.get_by_label("Now using Ember.");
    assert_eq!(h.state().settings.added()[0].theme, ember);
    assert!(h.state().settings.uses("ember", Dark) && h.state().saves == 1);
    assert_eq!(fill(&h), background(&ember, Dark));
}

/// Its only half shows, and keeping it keeps exactly that.
#[test]
fn a_dark_theme_turns_a_light_app_dark_while_its_tried() {
    let mut h = harness(Mode::Light, 1200.0);
    h.run();
    let ember = named("zenburn", "Ember");
    assert!(ember.palette(Light).is_none());
    try_json(&mut h, &ember);
    assert_eq!(fill(&h), background(&ember, Dark));
    assert_eq!(h.state().settings.mode, Mode::Light);
    click(&mut h, "Go back");
    assert_eq!(fill(&h), background(shipped("comfy"), Light));
    try_json(&mut h, &ember);
    click(&mut h, "Keep");
    assert_eq!(h.state().settings.mode, Mode::Dark);
    assert_eq!(fill(&h), background(&ember, Dark));
}

#[test]
fn using_or_making_another_theme_ends_the_trying() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.run();
    let ember = named("zenburn", "Ember");
    try_json(&mut h, &ember);
    click(&mut h, "Matcha");
    assert!(!says(&h, "Trying Ember"));
    assert_eq!(fill(&h), background(shipped("matcha"), Dark));
    try_json(&mut h, &ember);
    click(&mut h, "Create theme");
    assert!(!says(&h, "Trying Ember"));
    assert_eq!(fill(&h), background(shipped("matcha"), Dark));
    // A theme being made isn't lost to one being tried.
    try_json(&mut h, &ember);
    assert!(says(&h, "Save or close the theme you're making first."));
    assert!(!says(&h, "Trying Ember") && says(&h, "Save theme"));
    assert!(h.state().settings.added().is_empty());
}

/// On a page without the panel, with the editor open.
fn elsewhere() -> Harness<'static, App> {
    let mut h = harness(Mode::Dark, 900.0);
    h.state_mut().floats = true;
    h.run();
    click(&mut h, "Create theme");
    h.state_mut().hidden = true;
    h.run();
    h
}

#[test]
fn the_editor_stays_while_people_look_at_other_pages() {
    let mut h = elsewhere();
    assert!(!says(&h, "Color scheme"));
    let close = h.get_by_label("Close").rect();
    let save = h.get_by_label("Save theme").rect();
    assert!(close.right() > 800.0 && save.bottom() > 840.0, "{save}");
    type_in(&mut h, "Background code", "#102030");
    let made = egui::Color32::from_rgb(0x10, 0x20, 0x30);
    assert_eq!(h.state().drawn, made);
    click(&mut h, "Elsewhere");
    assert_eq!(h.state().pressed, 1, "the app goes on working");
    type_in(&mut h, "Name", "Ember");
    click(&mut h, "Save theme");
    assert_eq!(h.state().saves, 1);
    assert_eq!(h.state().settings.added()[0].theme.name, "Ember");
    assert!(!says(&h, "Close"));
    assert_eq!(h.state().drawn, made);
}

#[test]
fn the_editor_can_fill_the_window_or_be_moved() {
    let mut h = elsewhere();
    let before = h.get_by_label("Close").rect();
    click(&mut h, "Expand");
    h.get_by_label("Sample");
    assert!(h.get_by_label("Close").rect().top() < 60.0);
    click(&mut h, "Back to the corner");
    assert_eq!(h.get_by_label("Close").rect(), before);

    // Picking while it's minimized opens the list at what was picked.
    click(&mut h, "Minimize");
    let brush = h.get_by_label("Open theme editor").rect().center();
    h.hover_at(brush);
    h.run();
    click(&mut h, "Inspect");
    assert!(says(&h, "Stop inspecting") && !says(&h, "Name"));
    let words = h.get_by_label("Words on another page").rect();
    h.drag_at(words.left_center() + egui::vec2(3.0, 0.0));
    h.drop_at(words.left_center() + egui::vec2(3.0, 0.0));
    h.run();
    let (row, bar) = (h.get_by_label("Text").rect(), h.get_by_label("Minimize"));
    assert!(row.top() > bar.rect().bottom() + 20.0, "{row}");
    click(&mut h, "Text");

    let grip = h.get_by_label("Create theme").rect().center();
    h.drag_at(grip);
    h.run_steps(1);
    h.hover_at(grip - egui::vec2(200.0, 90.0));
    h.run_steps(1);
    h.drop_at(grip - egui::vec2(200.0, 90.0));
    h.run();
    let moved = h.get_by_label("Close").rect();
    assert_eq!(before.min - moved.min, egui::vec2(200.0, 90.0));
    // It keeps its place from the corner, and never leaves the window.
    h.set_size(egui::vec2(760.0, 800.0));
    h.run();
    let after = h.get_by_label("Close").rect();
    assert_eq!(moved.min - after.min, egui::vec2(100.0, 100.0));
    h.set_size(egui::vec2(420.0, 600.0));
    h.run();
    assert!(h.get_by_label("Create theme").rect().left() > 0.0);
}

#[test]
fn minimized_it_is_a_circle_that_stretches_under_the_pointer() {
    let mut h = elsewhere();
    let grip = h.get_by_label("Create theme").rect().center();
    h.drag_at(grip);
    h.run_steps(1);
    h.hover_at(grip - egui::vec2(200.0, 90.0));
    h.run_steps(1);
    h.drop_at(grip - egui::vec2(200.0, 90.0));
    h.run();
    let moved = h.get_by_label("Close").rect();
    click(&mut h, "Minimize");
    h.hover_at(egui::pos2(300.0, 300.0));
    h.run();
    assert!(!says(&h, "Close") && !says(&h, "Name"));
    let brush = h.get_by_label("Open theme editor").rect();
    assert_eq!(brush.size(), egui::vec2(56.0, 56.0));
    assert_eq!(brush.max, egui::pos2(860.0, 900.0) - egui::vec2(16.0, 16.0));

    h.hover_at(brush.center());
    h.run();
    let close = h.get_by_label("Close").rect();
    assert!(close.bottom() < brush.top());
    assert_eq!(h.get_by_label("Open theme editor").rect(), brush);
    // The pointer can reach the furthest button without it closing.
    h.hover_at(close.center());
    h.run();
    assert_eq!(h.get_by_label("Close").rect(), close);
    h.hover_at(egui::pos2(300.0, 300.0));
    h.run();
    assert!(!says(&h, "Close"), "it closes when the pointer leaves");

    // Clicking the brush under a resting pointer opens it where it was.
    h.hover_at(brush.center());
    h.run();
    click_at(&mut h, brush.center());
    assert_eq!(h.get_by_label("Close").rect(), moved);
    click(&mut h, "Minimize");
    h.hover_at(brush.center());
    h.run();
    click(&mut h, "Expand");
    h.get_by_label("Sample");
}

/// Presses and lets go, with the pointer already there.
fn click_at(h: &mut Harness<'_, App>, at: egui::Pos2) {
    h.drag_at(at);
    h.run_steps(1);
    h.drop_at(at);
    h.run();
}

/// What a finger does: the pointer arrives, presses, lets go and is gone.
fn tap(h: &mut Harness<'_, App>, at: egui::Pos2) {
    // Both in one frame, which queued events don't do.
    h.input_mut().events.extend([
        egui::Event::PointerMoved(at),
        egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
    ]);
    h.run_steps(1);
    h.drop_at(at);
    h.run();
}

#[test]
fn a_tap_stretches_the_circle_and_one_elsewhere_closes_it() {
    let mut h = elsewhere();
    click(&mut h, "Minimize");
    h.event(egui::Event::PointerGone);
    h.run();
    let brush = h.get_by_label("Open theme editor").rect().center();
    tap(&mut h, brush);
    assert!(says(&h, "Close") && !says(&h, "Name"));
    tap(&mut h, egui::pos2(300.0, 500.0));
    assert!(!says(&h, "Close"), "a tap elsewhere closes it");
    tap(&mut h, brush);
    // The name beside a button works like it.
    let beside = h.get_by_label("Expand").rect().left_center() - egui::vec2(40.0, 0.0);
    tap(&mut h, beside);
    h.get_by_label("Sample");
    click(&mut h, "Minimize");
    h.event(egui::Event::PointerGone);
    h.run();
    tap(&mut h, brush);
    tap(&mut h, brush);
    assert!(says(&h, "Name"), "a second tap opens the editor");
}

#[test]
fn the_keyboard_reaches_the_minimized_buttons() {
    let mut h = elsewhere();
    click(&mut h, "Minimize");
    h.event(egui::Event::PointerGone);
    h.run();
    h.get_by_label("Open theme editor").focus();
    h.run();
    h.get_by_label("Close");
    // Open, Inspect, then Expand.
    for _ in 0..3 {
        h.key_press(egui::Key::Tab);
        h.run();
    }
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label("Sample");
}

#[test]
fn a_colour_can_be_found_by_clicking_the_app() {
    let mut h = elsewhere();
    let point = |h: &mut Harness<'_, App>, at: egui::Pos2| {
        h.hover_at(at);
        h.run_steps(2);
        h.drag_at(at);
        h.run_steps(1);
        h.drop_at(at);
        h.run();
    };
    click(&mut h, "Inspect");
    // Something the theme doesn't decide leaves them choosing.
    let own = h.get_by_label("Its own").rect().center();
    point(&mut h, own);
    assert!(says(&h, "Stop inspecting"));
    let wrong = h.get_by_label("Went wrong").rect();
    point(&mut h, wrong.left_center() + egui::vec2(4.0, 0.0));
    h.get_by_label("Error · 1 use");
    assert!(!says(&h, "Keywords"), "one of the eight");
    click(&mut h, "Inspect");
    let button = h.get_by_label("Elsewhere").rect();
    point(&mut h, button.left_center() + egui::vec2(6.0, 0.0));
    assert!(h.query_by_label_contains("Background · ").is_some());
    click(&mut h, "Inspect");
    point(&mut h, button.left_center() + egui::vec2(0.5, 0.0));
    assert!(h.query_by_label_contains("Borders · ").is_some());
    assert!(says(&h, "Keywords"), "not one of the eight");
    let (row, save) = (
        h.get_by_label("Borders").rect(),
        h.get_by_label("Save theme").rect(),
    );
    let top = h.get_by_label("Minimize").rect().bottom();
    assert!(
        row.top() > top + 20.0 && row.bottom() < save.top() - 40.0,
        "{row}"
    );
    assert_eq!(h.state().pressed, 0, "the app never saw those clicks");
    point(&mut h, button.center());
    assert_eq!(h.state().pressed, 1, "and sees them again now");

    // A colour's name shows where it's used, and Escape only stops choosing.
    click(&mut h, "Borders");
    assert!(h.query_by_label_contains("Borders · ").is_none());
    click(&mut h, "Inspect");
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(says(&h, "Inspect") && says(&h, "Save theme"));
}

#[test]
fn it_works_without_windows() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.state_mut().panel.popup = false;
    h.run();
    click(&mut h, "Add theme");
    assert!(!says(&h, "Color scheme"));
    click(&mut h, "Import");
    click(&mut h, "Back");
    click(&mut h, "Back");
    click(&mut h, "Create theme");
    assert!(!says(&h, "Color scheme"));
    click(&mut h, "Cancel");
    h.get_by_label("Color scheme");
}

#[cfg(feature = "files")]
mod files {
    use super::*;
    use std::{path::Path, sync::Arc};

    #[derive(Debug)]
    struct Dropped(Vec<u8>);
    impl egui::DroppedFile for Dropped {
        fn path(&self) -> &Path {
            Path::new("dropped")
        }
        fn bytes(&self) -> Result<Vec<u8>, String> {
            Ok(self.0.clone())
        }
    }

    fn drop_file(h: &mut Harness<'_, App>, bytes: Vec<u8>) {
        h.input_mut().dropped_files = vec![Arc::new(Dropped(bytes))];
        h.step();
        h.input_mut().dropped_files.clear();
        h.run();
    }

    #[test]
    fn a_theme_file_can_be_dropped() {
        let mut h = harness(Mode::Dark, 1200.0);
        h.run();
        let nord = shipped("nord").to_json().into_bytes();
        drop_file(&mut h, nord.clone());
        assert!(h.state().settings.added().is_empty(), "only when importing");
        click(&mut h, "Add theme");
        click(&mut h, "Import");
        drop_file(&mut h, vec![0xff, 0xfe, 0x00]);
        h.get_by_label("That file isn't a theme. Choose a ThemeSpace JSON file.");
        drop_file(&mut h, nord);
        h.get_by_label("Trying Nord");
    }

    #[test]
    fn a_picture_gives_a_theme_its_colours() {
        let mut h = harness(Mode::Dark, 1200.0);
        h.run();
        click(&mut h, "Create theme");
        drop_file(&mut h, b"not a picture".to_vec());
        assert!(h.query_by_label_contains("could not be read").is_some());
        let page = image::Rgb([20u8, 22, 30]);
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(600, 400, page)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        drop_file(&mut h, png.into_inner());
        assert_eq!(fill(&h), egui::Color32::from_rgb(20, 22, 30));
        click(&mut h, "Save theme");
        assert!(h.state().settings.added()[0].theme.palette(Light).is_some());
    }
}

#[test]
fn parts_can_be_left_out() {
    let mut h = harness(Mode::Dark, 1200.0);
    h.state_mut().panel.library = false;
    h.run();
    assert!(h.query_by_label("Add theme").is_none());
    assert!(h.query_by_label("Share Matcha").is_none());
    h.get_by_label("Matcha");
    h.state_mut().panel.themes = false;
    h.run();
    assert!(h.query_by_label("Matcha").is_none());
    h.get_by_label("System");
}

#[cfg(feature = "online")]
mod online {
    use std::{
        io::{BufRead as _, BufReader, Read as _, Write as _},
        net::TcpListener,
        sync::{Arc, Mutex},
        thread,
        time::Duration,
    };

    use super::*;
    use themespace_egui::themespace::{Pasted, upload_link};

    /// A stand-in for themespace.app that knows one published theme, and a private
    /// one. Someone approves a sign-in the second time it's asked about.
    pub fn server() -> (String, Arc<Mutex<Vec<String>>>) {
        let mut theme = shipped("nord").clone();
        theme.id = "shared".to_owned();
        theme.name = "Shared one".to_owned();
        theme.author = "Ada".to_owned();
        let entry = format!(r#"{{"code":"BBBBBBBC","theme":{}}}"#, theme.to_json());
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let (log, here) = (asked.clone(), address.clone());
        thread::spawn(move || {
            let mut answers = 0;
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut head = String::new();
                while !head.ends_with("\r\n\r\n") {
                    reader.read_line(&mut head).unwrap();
                }
                let first = head.lines().next().unwrap().to_owned();
                let head = head.to_ascii_lowercase();
                let length = head.split("content-length: ").nth(1);
                let length = length.map_or(0, |l| l.lines().next().unwrap().parse().unwrap());
                reader.read_exact(&mut vec![0; length]).unwrap();
                let signed_in = head.contains("authorization: bearer secret");
                let path = first.split(' ').nth(1).unwrap().to_owned();
                let (status, body) = match path.as_str() {
                    "/api/codes/BBBBBBBC" => (200, entry.clone()),
                    "/api/codes/KQMXHTZR" if signed_in => (
                        200,
                        entry.replace(
                            "\"code\":\"BBBBBBBC\"",
                            r#""access":"private","code":"KQMXHTZR""#,
                        ),
                    ),
                    "/api/auth/device/code" => (
                        200,
                        format!(
                            r#"{{"device_code":"d","user_code":"ABCDEFGH","verification_uri_complete":"{here}/device?user_code=ABCDEFGH","expires_in":600,"interval":0}}"#
                        ),
                    ),
                    "/api/auth/device/token" => {
                        answers += 1;
                        match answers {
                            1 => (400, r#"{"error":"authorization_pending"}"#.to_owned()),
                            _ => (200, r#"{"access_token":"secret"}"#.to_owned()),
                        }
                    }
                    "/api/session" if signed_in => {
                        (200, r#"{"user":{"id":"a","displayName":"Ada"}}"#.to_owned())
                    }
                    "/api/session" => (200, r#"{"user":null}"#.to_owned()),
                    "/api/themes" => (200, format!(r#"{{"themes":[{entry}]}}"#)),
                    "/api/themes/0b5f7c1e-5d0c-4c0e-9f43-8f9f5a3c2d10" => (200, entry.clone()),
                    "/api/library" if signed_in => {
                        let item = |code: &str, name: &str, access: &str| {
                            let theme = theme.to_json().replace("Shared one", name);
                            let theme = theme.replace("\"shared\"", &format!("\"{access}-one\""));
                            format!(
                                r#"{{"kind":"theme","item":{theme},"sharing":{{"code":"{code}","access":"{access}"}}}}"#
                            )
                        };
                        let private = item("KQMXHTZR", "Secret one", "private");
                        let public = item("KQMXHTZS", "Open one", "public");
                        (
                            200,
                            format!(r#"{{"owner":"a","items":[{private},{public}]}}"#),
                        )
                    }
                    "/api/library" => (401, "{}".to_owned()),
                    path if path.starts_with("/api/themes?") => {
                        (200, r#"{"themes":[]}"#.to_owned())
                    }
                    _ => (404, "{}".to_owned()),
                };
                log.lock().unwrap().push(path);
                write!(
                    stream,
                    "HTTP/1.1 {status} x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        (address, asked)
    }

    /// Gives out a code to approve, once.
    pub fn waiting_server() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let here = address.clone();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            while !lines.next().unwrap().unwrap().is_empty() {}
            let body = format!(
                r#"{{"device_code":"d","user_code":"WDJBMJHT","verification_uri_complete":"{here}/device","expires_in":600,"interval":5}}"#
            );
            write!(
                stream,
                "HTTP/1.1 200 x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        address
    }

    /// Draws until the words are on screen; answers come from another thread.
    pub fn wait_for(h: &mut Harness<'_, App>, label: &str) {
        for _ in 0..200 {
            h.run_steps(2);
            if says(h, label) {
                // A window that grew moves to the middle again.
                h.run_steps(2);
                return;
            }
            thread::sleep(Duration::from_millis(25));
        }
        panic!("never saw {label:?}");
    }

    #[test]
    fn explore_adds_a_published_theme_with_its_code() {
        let (address, asked) = server();
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address;
        h.run();
        assert!(asked.lock().unwrap().is_empty(), "nothing is asked early");
        click(&mut h, "Add theme");
        assert!(says(&h, "Dracula"));
        click(&mut h, "Mine");
        assert!(asked.lock().unwrap().is_empty(), "nor on opening it");
        press(&mut h, "Explore");
        wait_for(&mut h, "Shared one");
        assert!(!says(&h, "Dracula"));
        press(&mut h, "Use Shared one for dark");
        let settings = &h.state().settings;
        assert!(settings.uses("shared", Dark) && !settings.uses("shared", Light));
        assert_eq!(settings.code("shared"), Some("BBBBBBBC"));
        h.get_by_label("Search themes").focus();
        h.run_steps(2);
        h.event(egui::Event::Text("zz".to_owned()));
        h.run_steps(2);
        wait_for(&mut h, "No themes found");
        assert_eq!(*asked.lock().unwrap(), ["/api/themes", "/api/themes?q=zz"]);
    }

    #[test]
    fn a_code_is_looked_up_and_a_missing_one_explained() {
        let (address, asked) = server();
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address;
        h.run();
        press(&mut h, "Add theme");
        press(&mut h, "Import");
        let mut add = |code: &str, then: &str| {
            h.get_by_label("Theme code or link").focus();
            h.run_steps(2);
            h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
            h.event(egui::Event::Paste(code.to_owned()));
            // The error above it goes, so the window moves.
            h.run_steps(4);
            press(&mut h, "Import theme");
            wait_for(&mut h, then);
        };
        add("BBBB-BBBD", "No shared theme has the code BBBB-BBBD.");
        add("bbbb-bbbc", "By Ada");
        press(&mut h, "Add");
        h.run();
        h.get_by_label("Now using Shared one.");
        assert!(h.state().settings.uses("shared", Light));
        assert_eq!(
            *asked.lock().unwrap(),
            ["/api/codes/BBBBBBBD", "/api/codes/BBBBBBBC"]
        );
    }

    fn copied(h: &Harness<'_, App>) -> String {
        let commands = h.output().platform_output.commands.iter();
        let mut texts = commands.filter_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        });
        texts.next().unwrap_or_default()
    }

    /// Presses a button in a menu and says what it put on the clipboard.
    fn copies(h: &mut Harness<'_, App>, label: &str) -> String {
        h.get_by_label(label).click();
        for _ in 0..3 {
            h.step();
            if !copied(h).is_empty() {
                return copied(h);
            }
        }
        panic!("nothing copied");
    }

    #[test]
    fn a_link_that_was_copied_can_be_imported() {
        let (address, asked) = server();
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address.clone();
        h.run();
        click(&mut h, "Share Orchid");
        let link = copies(&mut h, "Copy link");
        let code = h.state().settings.code("orchid").unwrap();
        assert_eq!(link, format!("{address}/themes/{code}"));
        for (link, name) in [
            (link.as_str(), "Orchid"),
            // Only the ID is used: nobody's link can make the app ask elsewhere.
            (
                "https://example.com/themes/0b5f7c1e-5d0c-4c0e-9f43-8f9f5a3c2d10",
                "Shared one",
            ),
        ] {
            click(&mut h, "Add theme");
            click(&mut h, "Import");
            type_in(&mut h, "Theme code or link", link);
            press(&mut h, "Import theme");
            wait_for(&mut h, "Try it");
            click(&mut h, "Try it");
            h.get_by_label(&format!("Trying {name}"));
            click(&mut h, "Keep");
            h.get_by_label(&format!("Now using {name}."));
        }
        assert_eq!(
            *asked.lock().unwrap(),
            ["/api/themes/0b5f7c1e-5d0c-4c0e-9f43-8f9f5a3c2d10"]
        );
    }

    #[test]
    fn a_made_theme_stays_here_until_it_is_uploaded() {
        let (address, asked) = server();
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address.clone();
        h.run();
        click(&mut h, "Create theme");
        type_in(&mut h, "Name", "Ember");
        click(&mut h, "Save theme");
        click(&mut h, "Share Ember");
        assert!(!says(&h, "Copy link"), "it has no page yet");
        h.get_by_label("Upload to ThemeSpace").click();
        let mut page = None;
        for _ in 0..3 {
            h.step();
            for command in &h.output().platform_output.commands {
                if let egui::OutputCommand::OpenUrl(open) = command {
                    page = Some(open.url.clone());
                }
            }
        }
        let page = page.expect("a page opened");
        assert!(page.starts_with(&format!("{address}/#share=")));
        let theme = h.state().settings.added()[0].theme.clone();
        let read = Pasted::read(&page).unwrap();
        assert_eq!(read, Pasted::Theme(Box::new(theme)));
        h.run();
        h.get_by_label("Opened Ember on ThemeSpace. Save or publish it there.");
        assert!(asked.lock().unwrap().is_empty(), "the app sent nothing");
    }

    #[test]
    fn mine_has_the_accounts_themes_after_signing_in() {
        let (address, asked) = server();
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address.clone();
        h.state_mut().panel.login_file = Some(login_file("mine"));
        h.run();
        click(&mut h, "Add theme");
        click(&mut h, "Mine");
        h.get_by_label("Sign in to see your ThemeSpace themes.");
        press(&mut h, "Sign in");
        wait_for(&mut h, "Secret one");
        assert!(says(&h, "Open one") && says(&h, "Signed in as Ada"));
        // Nobody else could open the private one's page.
        press(&mut h, "Share Secret one");
        assert!(says(&h, "Copy theme code") && !says(&h, "Copy link"));
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        press(&mut h, "Secret one");
        assert_eq!(
            h.state().settings.code("private-one"),
            Some("KQMXHTZR"),
            "kept here, with its code"
        );
        assert!(h.state().settings.added()[0].private);
        assert_eq!(h.query_all_by_label("Use Secret one for dark").count(), 2);
        press(&mut h, "Sign out");
        wait_for(&mut h, "Sign in");
        assert!(!says(&h, "Open one"));
        assert!(says(&h, "Secret one"), "what was used stays");
        let asked = asked.lock().unwrap();
        assert_eq!(asked.iter().filter(|a| *a == "/api/library").count(), 1);
    }

    fn login_file(name: &str) -> std::path::PathBuf {
        let name = format!("themespace-egui-{}-{name}.json", std::process::id());
        let file = std::env::temp_dir().join(name);
        let _ = std::fs::remove_file(&file);
        file
    }

    #[test]
    fn signing_in_opens_a_private_code() {
        let (address, asked) = server();
        let file = login_file("signs-in");
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address.clone();
        h.state_mut().panel.login_file = Some(file.clone());
        h.run();
        press(&mut h, "Add theme");
        press(&mut h, "Import");
        type_in(&mut h, "Theme code or link", "kqmx-htzr");
        press(&mut h, "Import theme");
        wait_for(
            &mut h,
            "If it's one of your private themes, sign in to add it.",
        );
        h.get_by_label("No shared theme has the code KQMX-HTZR.");
        press(&mut h, "Sign in");
        wait_for(&mut h, "Try it");
        press(&mut h, "Try it");
        assert_eq!(h.state().saves, 0);
        press(&mut h, "Keep");
        assert_eq!(h.state().settings.code("shared"), Some("KQMXHTZR"));
        assert!(h.state().settings.added()[0].private);
        assert!(h.state().saves > 0);
        let expected = [
            "/api/codes/KQMXHTZR",
            "/api/auth/device/code",
            "/api/auth/device/token",
            "/api/auth/device/token",
            "/api/session",
            "/api/codes/KQMXHTZR",
        ];
        assert_eq!(*asked.lock().unwrap(), expected);

        // It's remembered, and a missing code doesn't ask to sign in again.
        press(&mut h, "Add theme");
        assert!(says(&h, "Signed in as Ada"));
        press(&mut h, "Sign out");
        assert!(h.query_by_label("Sign out").is_none());
        for _ in 0..100 {
            if !file.exists() {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        panic!("still signed in");
    }

    #[test]
    fn signing_in_is_in_the_account_menu() {
        let (address, asked) = server();
        let file = login_file("panel");
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address;
        h.state_mut().panel.login_file = Some(file.clone());
        h.run();
        assert!(!says(&h, "Sign in"), "no row of its own");
        press(&mut h, "Account");
        assert!(asked.lock().unwrap().is_empty(), "showing it asks nothing");
        press(&mut h, "Sign in to ThemeSpace");
        for _ in 0..200 {
            h.run_steps(2);
            if file.exists() && !says(&h, "Waiting for approval…") {
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        h.run();
        press(&mut h, "Account");
        h.get_by_label("Signed in as Ada");
        press(&mut h, "Themes in your account");
        wait_for(&mut h, "Secret one");
        press(&mut h, "Close");
        // Another app signs out while this page isn't open.
        h.state_mut().hidden = true;
        h.run_steps(3);
        std::fs::remove_file(&file).unwrap();
        h.state_mut().hidden = false;
        h.run_steps(3);
        press(&mut h, "Account");
        assert!(says(&h, "Sign in to ThemeSpace") && !says(&h, "Sign out"));
    }

    #[test]
    fn the_sign_in_link_can_be_copied_when_no_browser_opens() {
        let address = waiting_server();
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address.clone();
        h.state_mut().panel.login_file = Some(login_file("copied"));
        h.run();
        press(&mut h, "Account");
        press(&mut h, "Sign in to ThemeSpace");
        wait_for(&mut h, "WDJB-MJHT");
        assert_eq!(copies(&mut h, "Copy link"), format!("{address}/device"));
        h.run_steps(2);
        h.get_by_label("Copied");
    }

    #[test]
    fn a_sign_in_can_be_cancelled_or_have_ended() {
        let (address, asked) = server();
        let file = login_file("ended");
        let saved = format!(r#"{{"server":"{address}","token":"old"}}"#);
        std::fs::write(&file, saved).unwrap();
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address;
        h.state_mut().panel.login_file = Some(file);
        h.run();
        press(&mut h, "Add theme");
        assert!(says(&h, "Signed in to ThemeSpace"));
        press(&mut h, "Import");
        type_in(&mut h, "Theme code or link", "kqmx-htzr");
        press(&mut h, "Import theme");
        wait_for(&mut h, "Your ThemeSpace sign-in ended.");
        h.state_mut().panel.server = "http://127.0.0.1:1".to_owned();
        press(&mut h, "Sign in");
        wait_for(
            &mut h,
            "Couldn't reach ThemeSpace. Check your connection and try again.",
        );
        // It takes the connection and never answers.
        let silent = TcpListener::bind("127.0.0.1:0").unwrap();
        h.state_mut().panel.server = server().0;
        type_in(&mut h, "Theme code or link", "kqmx-htzs");
        press(&mut h, "Import theme");
        wait_for(&mut h, "Sign in");
        h.state_mut().panel.server = format!("http://{}", silent.local_addr().unwrap());
        press(&mut h, "Sign in");
        press(&mut h, "Cancel");
        assert!(!says(&h, "Getting a code from ThemeSpace…"));
        assert!(h.state().saves == 0 && says(&h, "Import a theme"));
        assert_eq!(
            asked.lock().unwrap()[..2],
            ["/api/codes/KQMXHTZR", "/api/session"]
        );
    }

    #[test]
    fn explore_says_when_it_cannot_connect() {
        let mut h = harness(Mode::Dark, 1200.0);
        h.run();
        click(&mut h, "Add theme");
        type_in(&mut h, "Search themes", "dracula");
        assert!(says(&h, "Dracula"));
        press(&mut h, "Search ThemeSpace for “dracula”");
        wait_for(
            &mut h,
            "Couldn't reach ThemeSpace. Check your connection and try again.",
        );
        h.get_by_label("Try again");
    }

    #[test]
    fn an_app_can_stay_offline() {
        let (address, asked) = server();
        let mut h = harness(Mode::Dark, 1200.0);
        h.state_mut().panel.server = address;
        h.state_mut().panel.online = false;
        h.run();
        press(&mut h, "Add theme");
        for online in ["Explore", "Mine", "Sign in"] {
            assert!(!says(&h, online), "{online}");
        }
        click(&mut h, "Added");
        h.get_by_label("Nothing added yet");
        press(&mut h, "Import");
        type_in(&mut h, "Theme code or link", "kqmx-htzr");
        press(&mut h, "Import theme");
        assert!(says(&h, "This app has no theme with the code KQMX-HTZR."));
        let link = "https://themespace.app/themes/0b5f7c1e-5d0c-4c0e-9f43-8f9f5a3c2d10";
        type_in(&mut h, "Theme code or link", link);
        press(&mut h, "Import theme");
        assert!(h.query_by_label_contains("This app is offline").is_some());
        // This link carries the theme, so it needs nobody.
        let mut mine = shipped("nord").clone();
        mine.name = "Carried".to_owned();
        let link = upload_link("https://themespace.app", &mine);
        type_in(&mut h, "Theme code or link", &link);
        click(&mut h, "Import theme");
        click(&mut h, "Add");
        h.get_by_label("Now using Carried.");
        click(&mut h, "Copy Carried as JSON");
        h.get_by_label("Copied Carried as JSON.");
        assert!(asked.lock().unwrap().is_empty());
    }
}

/// `SHOTS=<folder> cargo test -p themespace-egui --features online pictures -- --ignored`
#[test]
#[cfg(feature = "online")]
#[ignore = "writes pictures to look at"]
fn pictures() {
    let dir = std::path::PathBuf::from(std::env::var("SHOTS").expect("set SHOTS"));
    let save = |h: &mut Harness<'_, App>, name: &str| {
        let shot = h.render().expect("render");
        shot.save(dir.join(format!("egui-{name}.png"))).unwrap();
    };
    let start = |mode| {
        let mut h = harness(mode, 1180.0);
        let settings = &mut h.state_mut().settings;
        settings.choose("afterglow");
        settings.choose_for("tideline", Light);
        let mut mine = shipped("sakura").clone();
        mine.id = "mine".to_owned();
        mine.name = "My blossom".to_owned();
        settings.insert(mine, None);
        CONTROLS[2].set(settings, 120.0);
        h.state_mut().started = false;
        h.run();
        h
    };
    for (name, mode) in [("dark", Mode::Dark), ("light", Mode::Light)] {
        let mut h = start(mode);
        save(&mut h, name);
        click(&mut h, "Interface");
        save(&mut h, &format!("{name}-interface"));
        click(&mut h, "Interface");
        let mut other = Elsewhere::new(name);
        other.settings.insert(named("nord", "Rose"), None);
        other.sync();
        h.state_mut().panel.hub = Some(other.folder.clone());
        h.run();
        click(&mut h, "Other apps");
        save(&mut h, &format!("{name}-other-apps-off"));
        click(&mut h, "Share themes");
        save(&mut h, &format!("{name}-other-apps"));
        click(&mut h, "Group with Paint");
        save(&mut h, &format!("{name}-other-apps-grouped"));
        for (settings, text) in [
            (&mut other.settings, "theirs"),
            (&mut h.state_mut().settings, "mine"),
        ] {
            let mut theme = settings.find("rose").unwrap().clone();
            theme.description = text.to_owned();
            settings.insert(theme, None);
        }
        other.sync();
        h.run();
        save(&mut h, &format!("{name}-other-apps-clash"));
        click(&mut h, "Use the other app's");
        h.state_mut().settings.remove("rose");
        click(&mut h, "Share themes");
        click(&mut h, "Other apps");
        h.state_mut().panel.hub = None;
        h.run();
        click(&mut h, "Share Orchid");
        save(&mut h, &format!("{name}-share"));
        click(&mut h, "Copy as JSON");
        click(&mut h, "Share My blossom");
        save(&mut h, &format!("{name}-share-own"));
        click(&mut h, "Copy as JSON");
        click(&mut h, "Remove My blossom");
        save(&mut h, &format!("{name}-remove"));
        h.key_press(egui::Key::Escape);
        h.run();
        click(&mut h, "Add theme");
        save(&mut h, &format!("{name}-all"));
        click(&mut h, "Mine");
        save(&mut h, &format!("{name}-mine"));
        click(&mut h, "Import");
        save(&mut h, &format!("{name}-import"));
        type_in(&mut h, "Theme code or link", "hello");
        click(&mut h, "Import theme");
        save(&mut h, &format!("{name}-wrong"));
        let code = h.state().settings.code("nord").unwrap().to_owned();
        type_in(&mut h, "Theme code or link", &code);
        click(&mut h, "Import theme");
        save(&mut h, &format!("{name}-found"));
        click(&mut h, "Try it");
        save(&mut h, &format!("{name}-trying"));
        click(&mut h, "Go back");
        click(&mut h, "Create theme");
        save(&mut h, &format!("{name}-create"));
        click(&mut h, "Advanced");
        save(&mut h, &format!("{name}-advanced"));
        click(&mut h, "Accent color");
        save(&mut h, &format!("{name}-color"));
        h.key_press(egui::Key::Escape);
        h.run();
        click(&mut h, "Expand");
        save(&mut h, &format!("{name}-full"));
        click(&mut h, "Minimize");
        save(&mut h, &format!("{name}-minimized"));
        let brush = h.get_by_label("Open theme editor").rect().center();
        tap(&mut h, brush);
        save(&mut h, &format!("{name}-tapped"));
        h.hover_at(brush);
        h.run();
        click(&mut h, "Inspect");
        let tile = h.get_by_label("Matcha").rect();
        h.hover_at(tile.center_bottom() - egui::vec2(0.0, 8.0));
        h.run();
        save(&mut h, &format!("{name}-inspect"));
        h.drag_at(tile.center_bottom() - egui::vec2(0.0, 8.0));
        h.drop_at(tile.center_bottom() - egui::vec2(0.0, 8.0));
        h.run();
        save(&mut h, &format!("{name}-picked"));
    }
    let mut h = harness(Mode::Dark, 700.0);
    h.run();
    click(&mut h, "Add theme");
    click(&mut h, "Mine");
    save(&mut h, "mine-empty");
    let mut h = start(Mode::Dark);
    h.set_size(egui::vec2(420.0, 900.0));
    h.run();
    save(&mut h, "narrow");
    let long = named(
        "nord",
        "A name that goes on for much longer than the window is wide",
    );
    try_json(&mut h, &long);
    save(&mut h, "narrow-trying");
    click(&mut h, "Go back");
    click(&mut h, "Add theme");
    save(&mut h, "narrow-all");
    click(&mut h, "Close");
    click(&mut h, "Create theme");
    save(&mut h, "narrow-corner");
    click(&mut h, "Expand");
    save(&mut h, "narrow-full");
    click(&mut h, "Close");
    h.state_mut().panel.popup = false;
    click(&mut h, "Create theme");
    save(&mut h, "narrow-create");
    #[cfg(feature = "online")]
    {
        // It takes the connection and never answers.
        let mut h = harness(Mode::Dark, 700.0);
        let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = silent.local_addr().unwrap();
        h.state_mut().panel.server = format!("http://{address}");
        h.run();
        press(&mut h, "Add theme");
        press(&mut h, "Explore");
        save(&mut h, "explore-loading");
        drop(silent);
        online::wait_for(&mut h, "Try again");
        save(&mut h, "explore-failed");
        h.state_mut().panel.server = online::server().0;
        press(&mut h, "Try again");
        online::wait_for(&mut h, "Shared one");
        save(&mut h, "explore");
        let mut h = start(Mode::Dark);
        h.state_mut().panel.server = online::server().0;
        let file = dir.join(format!("login-mine-{}.json", std::process::id()));
        h.state_mut().panel.login_file = Some(file.clone());
        h.run();
        press(&mut h, "Account");
        save(&mut h, "account-offer");
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        click(&mut h, "Add theme");
        type_in(&mut h, "Search themes", "tokyo");
        save(&mut h, "search");
        type_in(&mut h, "Search themes", "");
        click(&mut h, "Mine");
        save(&mut h, "mine-offer");
        press(&mut h, "Sign in");
        online::wait_for(&mut h, "Open one");
        save(&mut h, "mine-account");
        press(&mut h, "Share Open one");
        save(&mut h, "mine-account-share");
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        press(&mut h, "Close");
        press(&mut h, "Account");
        save(&mut h, "account");
        let _ = std::fs::remove_file(&file);
        for (name, mode) in [("dark", Mode::Dark), ("light", Mode::Light)] {
            let mut h = start(mode);
            let address = online::server().0;
            let file = dir.join(format!("login-{}.json", std::process::id()));
            h.state_mut().panel.server = address.clone();
            h.state_mut().panel.login_file = Some(file.clone());
            press(&mut h, "Add theme");
            press(&mut h, "Import");
            type_in(&mut h, "Theme code or link", "kqmx-htzr");
            press(&mut h, "Import theme");
            online::wait_for(&mut h, "Sign in");
            save(&mut h, &format!("{name}-private"));
            h.state_mut().panel.server = online::waiting_server();
            press(&mut h, "Sign in");
            online::wait_for(&mut h, "WDJB-MJHT");
            save(&mut h, &format!("{name}-signing-in"));
            press(&mut h, "Cancel");
            h.state_mut().panel.server = address.clone();
            let saved = format!(r#"{{"server":"{address}","token":"old","name":"Ada"}}"#);
            std::fs::write(&file, saved).unwrap();
            press(&mut h, "Close");
            press(&mut h, "Add theme");
            save(&mut h, &format!("{name}-signed-in"));
            std::fs::remove_file(&file).unwrap();
        }
    }
}
