use std::fs;

use eframe::egui::{Event, Modifiers, PointerButton};
use egui_kittest::{
    Harness,
    kittest::{NodeT as _, Queryable as _},
};
use themespace::Theme;

use super::*;
use crate::Args;

mod account;
mod everything;
mod history;
mod looks;
mod menu;
use crate::follow::tests::{computer, opens};
use looks::group;

const MINE: &str = "font-size = 12\n";

/// Other apps in a folder of their own, and the hub's window on them.
struct Desk {
    folder: tempfile::TempDir,
    apps: Vec<(&'static str, Hub, Settings)>,
}

impl Desk {
    fn new(apps: &[(&'static str, &str)]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let apps = apps.iter().map(|(name, theme)| {
            let mut hub = Self::hub(&folder, name);
            let mut settings = Settings::default();
            settings.choose(theme);
            hub.share(&mut settings).unwrap();
            (*name, hub, settings)
        });
        Self {
            apps: apps.collect(),
            folder,
        }
    }

    fn hub(folder: &tempfile::TempDir, name: &str) -> Hub {
        let program = folder.path().join(name);
        fs::write(&program, "").unwrap();
        let shared = folder.path().join("shared");
        Hub::of_program(&shared, name, program.to_str().unwrap())
    }

    fn window(&self) -> Window {
        self.window_of("http://127.0.0.1:1")
    }

    /// With this website. It never opens a browser.
    fn window_of(&self, server: &str) -> Window {
        let hub = Self::hub(&self.folder, "Hub");
        let mut window = Window::new(hub, self.computer(&[]), server).unwrap();
        window.account.browse = |_| {};
        window.start = |_| Ok(());
        window
    }

    /// With these programs, besides the ones it has.
    fn computer(&self, programs: &[&str]) -> System {
        let mut system = computer(self.folder.path(), programs);
        // Pictures are better with the logos of the apps here.
        if std::env::var_os("SHOTS").is_some() {
            system.data.extend(System::here().unwrap().data);
        }
        system
    }

    /// Ghostty's settings.
    fn ghostty(&self) -> String {
        let file = self.computer(&[]).config.join("ghostty/config");
        fs::read_to_string(file).unwrap()
    }

    fn ghostty_colors(&self) -> Vec<String> {
        let themes = self.computer(&[]).config.join("ghostty/themes");
        let files = fs::read_dir(themes).unwrap();
        let mut all: Vec<_> = files
            .map(|file| fs::read_to_string(file.unwrap().path()).unwrap())
            .collect();
        all.sort();
        all
    }

    fn with_ghostty(self) -> Self {
        let system = self.computer(&["ghostty"]);
        system::write(&system.config.join("ghostty/config"), MINE).unwrap();
        self
    }

    fn open(&self, width: f32) -> Harness<'static, Window> {
        self.open_at(vec2(width, 750.0))
    }

    fn open_at(&self, size: egui::Vec2) -> Harness<'static, Window> {
        Self::show(self.window(), size)
    }

    fn show(mut window: Window, size: egui::Vec2) -> Harness<'static, Window> {
        window.now.settings.mode = Mode::Dark;
        let mut started = false;
        let mut h = Harness::builder()
            .with_size(size)
            .with_max_steps(60)
            .build_ui_state(
                move |ui, window: &mut Window| {
                    if !started {
                        fonts(ui.ctx());
                        started = true;
                    }
                    window.notice(ui.ctx());
                    window.show(ui);
                },
                window,
            );
        h.run();
        h
    }

    /// The app looks at the folder, and says what it wears.
    fn wears(&mut self, name: &str) -> String {
        let (_, hub, settings) = self.apps.iter_mut().find(|(n, ..)| *n == name).unwrap();
        hub.sync(settings).unwrap();
        settings.theme(Appearance::Dark).id.clone()
    }

    /// What the app shows on its light and dark side, saved or not.
    fn shows(&mut self, name: &str) -> [String; 2] {
        let (_, hub, settings) = self.apps.iter_mut().find(|(n, ..)| *n == name).unwrap();
        hub.sync(settings).unwrap();
        let shown = hub.waiting(settings).map(|pair| pair.on(settings));
        let shown = shown.as_ref().unwrap_or(settings);
        [Appearance::Light, Appearance::Dark].map(|a| shown.theme(a).id.clone())
    }

    fn choose(&mut self, name: &str, theme: &str) {
        let (_, hub, settings) = self.apps.iter_mut().find(|(n, ..)| *n == name).unwrap();
        settings.choose(theme);
        hub.sync(settings).unwrap();
    }
}

fn click(h: &mut Harness<'_, Window>, label: &str) {
    h.get_by_label(label).click();
    h.run();
}

/// Waits until every app's settings are changed.
fn settled(h: &mut Harness<'_, Window>) {
    while h.state().keeper.is_busy() {
        thread::sleep(Duration::from_millis(5));
        h.step();
    }
    h.run();
}

fn says(h: &Harness<'_, Window>, label: &str) -> bool {
    h.query_all_by_label_contains(label).next().is_some()
}

fn undo(h: &mut Harness<'_, Window>) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
}

/// Opens Themes, with a group or app to set themes for.
fn set_for(h: &mut Harness<'_, Window>, title: &str) {
    click(h, "Themes");
    if h.query_by_label("Who is it for?").is_none() && h.query_by_label("Hide").is_none() {
        click(h, "Set for a group");
    }
    click(h, &format!("For {title}"));
}

fn search(h: &mut Harness<'_, Window>, text: &str) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::F);
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    match text {
        "" => h.key_press(Key::Delete),
        _ => h.event(Event::Text(text.to_owned())),
    }
    h.run();
}

fn copied(h: &Harness<'_, Window>) -> Option<String> {
    h.output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
}

fn button(h: &mut Harness<'_, Window>, at: Pos2, pressed: bool) {
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
    h.step();
}

/// Takes hold of something and holds it over a point.
fn hold(h: &mut Harness<'_, Window>, label: &str, to: Pos2) {
    let from = h.get_by_label(label).rect().center();
    h.event(Event::PointerMoved(from));
    h.step();
    button(h, from, true);
    for i in 1..=4 {
        h.event(Event::PointerMoved(from.lerp(to, i as f32 / 4.0)));
        h.step();
    }
}

fn drag(h: &mut Harness<'_, Window>, label: &str, to: Pos2) {
    hold(h, label, to);
    button(h, to, false);
    h.run();
}

/// Leaves the name of a new group as it is.
fn keep_name(h: &mut Harness<'_, Window>) {
    h.key_press(Key::Escape);
    h.run();
}

fn over(h: &Harness<'_, Window>, label: &str) -> Pos2 {
    h.get_by_label(label).rect().center()
}

#[test]
fn dropping_one_app_on_another_groups_them() {
    let mut desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Notes, on its own", to);
    assert!(says(&h, "Notes and Paint change theme together now."));
    assert_eq!(desk.wears("Notes"), "nord");
    assert_eq!(desk.wears("Paint"), "nord");

    // Now it's in the group, dragging it off takes it out where it's dropped.
    drag(&mut h, "Notes, in Notes and Paint", pos2(900.0, 600.0));
    assert!(says(&h, "Notes, on its own") && says(&h, "Paint, on its own"));
    let at = over(&h, "Notes, on its own");
    assert!(at.distance(pos2(900.0, 600.0)) < 60.0, "{at}");
    assert_eq!(desk.wears("Notes"), "nord");

    // Both steps go back, and the first gives Notes its own theme.
    click(&mut h, "Undo");
    assert!(says(&h, "Notes, in Notes and Paint"));
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
    assert!(says(&h, "Notes, on its own"));
    assert_eq!(desk.wears("Notes"), "dracula");
    assert_eq!(desk.wears("Paint"), "nord");
}

#[test]
fn a_group_grows_and_moves_as_one() {
    let mut desk = Desk::new(&[("Mail", "matcha"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Notes, on its own", to);
    let to = over(&h, "Paint, in Notes and Paint");
    drag(&mut h, "Mail, on its own", to);
    assert!(says(
        &h,
        "Mail joined Notes and Paint, and wears the same theme."
    ));
    assert_eq!(desk.wears("Mail"), "nord");
    let all = "Group: Mail, Notes and 1 more";
    let before = over(&h, all);
    drag(&mut h, all, before + vec2(-220.0, 220.0));
    let after = over(&h, all);
    assert!((after - before - vec2(-220.0, 220.0)).length() < 24.0);
    assert_eq!(h.state().board.groups.len(), 1);

    // It's still there after closing and opening.
    drop(h);
    let h = desk.open(1100.0);
    assert_eq!(over(&h, all), after);
}

#[test]
fn escape_and_dropping_it_where_it_was_change_nothing() {
    let desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let (from, to) = (over(&h, "Notes, on its own"), over(&h, "Paint, on its own"));
    hold(&mut h, "Notes, on its own", to);
    h.key_press(Key::Escape);
    h.step();
    button(&mut h, to, false);
    h.run();
    assert!(h.state().board.groups.is_empty());
    drag(&mut h, "Notes, on its own", from);
    assert_eq!(over(&h, "Notes, on its own"), from);
    assert!(h.state().undo.is_empty());
}

#[test]
fn undo_beside_a_note_undoes_what_the_note_says() {
    let desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    drag(&mut h, "Notes, on its own", pos2(700.0, 500.0));
    assert!(h.query_by_label("Undo").is_none());
    click(&mut h, "Tidy up");
    assert!(says(&h, "Tidied up."));
    drag(&mut h, "Notes, on its own", pos2(700.0, 500.0));
    assert!(h.query_by_label("Undo").is_none());
}

#[test]
fn everything_works_without_dragging() {
    let mut desk = Desk::new(&[("Mail", "matcha"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    h.get_by_label("Notes, on its own").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    click(&mut h, "Group with");
    click(&mut h, "Paint");
    keep_name(&mut h);
    assert_eq!(desk.wears("Notes"), "nord");

    click(&mut h, "Group: Notes and Paint");
    click(&mut h, "Rename");
    h.event(Event::Text("Writing".to_owned()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(says(&h, "Group: Writing"));
    let (_, hub, settings) = &mut desk.apps[1];
    hub.sync(settings).unwrap();
    assert_eq!(hub.places()[0].name, "Writing");

    click(&mut h, "Mail, on its own");
    click(&mut h, "Group with");
    click(&mut h, "Writing");
    assert_eq!(desk.wears("Mail"), "nord");
    click(&mut h, "Mail, in Writing");
    click(&mut h, "Take out of its group");
    assert!(says(&h, "Mail, on its own"));

    let before = over(&h, "Mail, on its own");
    h.get_by_label("Mail, on its own").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(over(&h, "Mail, on its own").y > before.y);

    click(&mut h, "Group: Writing");
    click(&mut h, "Split up");
    assert!(h.state().board.groups.is_empty());
    click(&mut h, "Undo");
    assert!(says(&h, "Group: Writing"));
}

#[test]
fn a_long_menu_shows_its_last_app_over_the_note() {
    let names = ["B", "C", "D", "E", "F", "G", "H", "I", "Y", "Z"];
    let mut desk = Desk::new(&names.map(|name| (name, "nord")));
    desk.choose("Z", "matcha");
    let mut h = desk.open(1100.0);
    click(&mut h, "Tidy up");
    click(&mut h, "B, on its own");
    click(&mut h, "Group with");
    click(&mut h, "Z");
    assert_eq!(desk.wears("B"), "matcha");
}

#[test]
fn what_an_app_changes_shows_and_is_never_undone() {
    let mut desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Notes, on its own", to);
    // Following isn't a change of its own.
    desk.wears("Notes");
    h.run();
    assert_eq!(h.state().undo.len(), 1);
    desk.choose("Paint", "matcha");
    h.run();
    assert_eq!(
        h.state().board.groups[0].wears.as_ref().unwrap().dark.id,
        "matcha"
    );
    assert!(h.state().undo.is_empty());
    assert!(h.query_by_label("Undo").is_none());

    let mut late = Desk::hub(&desk.folder, "Late");
    late.share(&mut Settings::default()).unwrap();
    h.run();
    assert!(says(&h, "Late, on its own"));
}

#[test]
fn the_hub_wears_what_its_group_does_and_can_have_its_own_again() {
    let mut desk = Desk::new(&[("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let fill = |h: &Harness<'_, Window>| h.ctx.global_style().visuals.panel_fill;
    let own = fill(&h);
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Hub, on its own", to);
    let nord = Theme::all()
        .iter()
        .find(|t| t.id == "nord")
        .unwrap()
        .colors(Appearance::Dark);
    assert_eq!(fill(&h), themespace_egui::color32(nord.unwrap().background));

    click(&mut h, "Settings");
    assert!(h.query_by_label("Use the hub's own colors").is_none());
    click(&mut h, "Board");
    click(&mut h, "Hub, in Hub and Paint");
    click(&mut h, "Take out of its group");
    click(&mut h, "Settings");
    click(&mut h, "Use the hub's own colors");
    assert_eq!(fill(&h), own);
    assert_eq!(desk.wears("Paint"), "nord");
}

#[test]
fn light_and_dark_are_the_hubs_own() {
    let desk = Desk::new(&[("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let dark = h.ctx.global_style().visuals.panel_fill;
    click(&mut h, "Dark hub");
    assert_ne!(h.ctx.global_style().visuals.panel_fill, dark);
    assert!(h.state().now.settings.mode == Mode::Light);
    click(&mut h, "Settings");
    click(&mut h, "Same as this computer");
    drop(h);
    assert!(desk.window().now.settings.mode == Mode::System);
}

#[test]
fn a_narrow_window_has_rows_and_still_groups() {
    let mut desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(420.0);
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Notes, on its own", to);
    assert_eq!(desk.wears("Notes"), "nord");
    drag(&mut h, "Notes, in Notes and Paint", pos2(300.0, 720.0));
    assert!(says(&h, "Notes, on its own"));
}

#[test]
fn what_it_remembers_is_never_lost_to_damage() {
    let desk = Desk::new(&[]);
    let file = desk.computer(&[]).config.join("themespace/hub.json");
    drop(desk.window());
    fs::write(&file, "{ broken").unwrap();
    assert!(Window::new(Desk::hub(&desk.folder, "Hub"), desk.computer(&[]), "").is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "{ broken");
}

#[test]
fn a_theme_waits_on_the_apps_until_it_is_accepted() {
    let mut desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let before = desk.shows("Notes");
    set_for(&mut h, "Notes");
    search(&mut h, "gruvbox");
    click(&mut h, "Gruvbox, light and dark mode");
    assert_eq!(desk.shows("Notes"), ["gruvbox"; 2]);
    assert_eq!(desk.wears("Notes"), "dracula", "not saved");
    assert_eq!(desk.wears("Paint"), "nord");
    assert!(says(&h, "Reject both changes to Notes"));

    // It's there on every page, and only one change for each.
    click(&mut h, "Settings");
    assert!(says(&h, "Accept both changes to Notes"));
    click(&mut h, "Themes");
    search(&mut h, "nord");
    click(&mut h, "Nord, light mode only");
    assert_eq!(desk.shows("Notes"), ["nord", "gruvbox"]);
    assert!(h.query_by_label("Accept all").is_none());

    click(&mut h, "Reject both changes to Notes");
    assert_eq!(desk.shows("Notes"), before);
    click(&mut h, "Undo");
    assert_eq!(desk.shows("Notes"), ["nord", "gruvbox"]);
    click(&mut h, "Accept both changes to Notes");
    assert!(says(&h, "Notes now wears Nord / Gruvbox."));
    assert!(!says(&h, "Accept"));
    assert_eq!(desk.wears("Notes"), "gruvbox");
    click(&mut h, "Undo");
    assert_eq!(desk.shows("Notes"), before);
    assert_eq!(desk.wears("Notes"), "dracula");
}

#[test]
fn light_and_dark_are_accepted_apart() {
    let mut desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let saved = |desk: &Desk| {
        let board = Desk::hub(&desk.folder, "Hub").board().unwrap();
        let wears = board.apps.iter().find(|app| app.name == "Notes").unwrap();
        let pair = wears.wears.clone().unwrap();
        [pair.light.id.clone(), pair.dark.id.clone()]
    };
    let old = saved(&desk);
    set_for(&mut h, "Notes");
    search(&mut h, "gruvbox");
    click(&mut h, "Gruvbox, light and dark mode");

    click(&mut h, "Accept the light change to Notes");
    assert!(says(&h, "Notes now wears Gruvbox in light mode."));
    assert_eq!(saved(&desk), ["gruvbox", &old[1]]);
    assert_eq!(desk.shows("Notes"), ["gruvbox"; 2], "dark still waits");
    assert!(!says(&h, "the light change to Notes"));
    assert!(!says(&h, "Accept both"));

    // Undoing it takes light back, and leaves dark waiting.
    click(&mut h, "Undo");
    assert_eq!(saved(&desk), old);
    assert_eq!(desk.shows("Notes"), [&old[0], "gruvbox"]);
    assert!(!says(&h, "the light change to Notes"));

    click(&mut h, "Accept the dark change to Notes");
    assert_eq!(saved(&desk), [&old[0], "gruvbox"]);
    assert!(!says(&h, "Accept"));

    search(&mut h, "matcha");
    click(&mut h, "Matcha, light and dark mode");
    click(&mut h, "Reject the dark change to Notes");
    assert!(says(&h, "Notes is back in Gruvbox in dark mode."));
    assert_eq!(desk.shows("Notes"), ["matcha", "gruvbox"]);
    click(&mut h, "Undo");
    assert_eq!(desk.shows("Notes"), ["matcha"; 2]);
    click(&mut h, "Reject the light change to Notes");
    click(&mut h, "Reject the dark change to Notes");
    assert_eq!(desk.shows("Notes"), [&old[0], "gruvbox"]);
    assert!(!says(&h, "Accept"));
}

#[test]
fn undo_goes_through_what_waits_and_then_what_was_saved() {
    let mut desk = Desk::new(&[("Mail", "matcha"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    set_for(&mut h, "Mail");
    search(&mut h, "gruvbox");
    click(&mut h, "Gruvbox, light and dark mode");
    click(&mut h, "Accept both changes to Mail");
    click(&mut h, "For Notes");
    click(&mut h, "Gruvbox, light and dark mode");
    click(&mut h, "For Paint");
    click(&mut h, "Gruvbox, light and dark mode");
    assert_eq!(desk.shows("Paint"), ["gruvbox"; 2]);
    undo(&mut h);
    assert_eq!(desk.shows("Paint")[1], "nord");
    assert_eq!(desk.shows("Notes"), ["gruvbox"; 2]);
    undo(&mut h);
    assert_eq!(desk.shows("Notes")[1], "dracula");
    assert_eq!(desk.wears("Mail"), "gruvbox");
    undo(&mut h);
    assert_eq!(desk.wears("Mail"), "matcha");

    // Accept all is one step, and undoing something saved leaves the rest waiting.
    click(&mut h, "Gruvbox, light and dark mode");
    click(&mut h, "For Notes");
    click(&mut h, "Gruvbox, light and dark mode");
    click(&mut h, "Accept all");
    assert_eq!(
        (desk.wears("Notes"), desk.wears("Paint")),
        ("gruvbox".into(), "gruvbox".into())
    );
    undo(&mut h);
    assert_eq!(
        (desk.wears("Notes"), desk.wears("Paint")),
        ("dracula".into(), "nord".into())
    );

    click(&mut h, "Gruvbox, light and dark mode");
    click(&mut h, "Board");
    drag(&mut h, "Paint, on its own", pos2(760.0, 420.0));
    undo(&mut h);
    assert_eq!(desk.shows("Notes"), ["gruvbox"; 2]);
}

#[test]
fn closing_the_hub_rejects_what_waits() {
    let mut desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Notes, on its own", to);
    keep_name(&mut h);
    click(&mut h, "Group: Notes and Paint");
    click(&mut h, "Change theme…");
    search(&mut h, "argonaut");
    click(&mut h, "Argonaut, for the mode it has");
    assert_eq!(desk.shows("Notes")[1], "argonaut");
    assert_eq!(desk.shows("Paint")[1], "argonaut");
    drop(h);
    assert_eq!(desk.shows("Notes")[1], "nord");
    let h = desk.open(1100.0);
    assert!(!says(&h, "Accept"));
}

#[test]
fn an_app_that_changes_theme_itself_is_not_overruled() {
    let mut desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    set_for(&mut h, "Notes");
    search(&mut h, "gruvbox");
    click(&mut h, "Gruvbox, light and dark mode");
    desk.choose("Notes", "matcha");
    h.run();
    assert!(says(&h, "Notes changed theme by itself"));
    assert!(!says(&h, "Accept"));
    assert_eq!(desk.shows("Notes")[1], "matcha");
}

#[test]
fn what_waits_for_an_app_stays_with_the_group_made_on_it() {
    let mut desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    set_for(&mut h, "Paint");
    search(&mut h, "gruvbox");
    click(&mut h, "Gruvbox, light and dark mode");
    click(&mut h, "Board");
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Notes, on its own", to);
    assert_eq!(desk.shows("Notes"), ["gruvbox"; 2]);
    click(&mut h, "Reject both changes to Notes and Paint");
    assert_eq!(desk.shows("Notes")[1], "nord");
}

#[test]
fn a_preview_is_only_on_the_hub() {
    let mut desk = Desk::new(&[("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let fill = |h: &Harness<'_, Window>| h.ctx.global_style().visuals.panel_fill;
    let own = fill(&h);
    let saved = h.state().now.clone();
    click(&mut h, "Themes");
    search(&mut h, "gruvbox");
    click(&mut h, "Preview Gruvbox");
    assert!(says(&h, "Previewing Gruvbox. Only the hub wears it."));
    assert_ne!(fill(&h), own);
    assert_eq!(desk.shows("Paint")[1], "nord");
    click(&mut h, "Stop previewing Gruvbox");
    assert_eq!(fill(&h), own);
    assert!(h.state().now == saved);

    // From its page and the bar, it can go on an app.
    click(&mut h, "Open Gruvbox, light and dark mode");
    click(&mut h, "Preview");
    h.get_all_by_label("Put on").next().unwrap().click();
    h.run();
    click(&mut h, "Paint");
    assert_eq!(desk.shows("Paint"), ["gruvbox"; 2]);
    click(&mut h, "Stop");
    assert_eq!(fill(&h), own);
    click(&mut h, "All themes");
    assert!(says(&h, "Search themes"));

    // One with a single mode shows that one.
    search(&mut h, "argonaut");
    click(&mut h, "Dark hub");
    click(&mut h, "Preview Argonaut");
    assert!(h.state().outfit().mode == Mode::Dark);
    click(&mut h, "Dark hub");
    assert!(h.state().now.settings.mode == Mode::Light);
}

#[test]
fn the_library_finds_and_copies_themes() {
    let desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    click(&mut h, "Themes");
    assert!(says(&h, "Open Dracula") && says(&h, "Open Nord"));
    search(&mut h, "zzz");
    click(&mut h, "Show all themes");
    click(&mut h, "Yours");
    assert!(!says(&h, "Open "));
    click(&mut h, "In use");
    assert!(says(&h, "Open Dracula") && !says(&h, "Open Gruvbox"));
    click(&mut h, "All");
    search(&mut h, "purple");
    assert!(says(&h, "Open Dracula"));
    search(&mut h, "nord");
    let nord = h
        .query_all_by_label_contains("Copy the code of Nord,")
        .next();
    nord.unwrap().click();
    h.step();
    let code = Settings::default().code("nord").unwrap().to_owned();
    assert_eq!(copied(&h), Some(code.clone()));
    h.run();
    click(&mut h, "Open Nord, light and dark mode");
    h.get_by_label("Copy a link to Nord").click();
    h.step();
    assert_eq!(
        copied(&h),
        Some(format!("https://themespace.app/themes/{code}"))
    );
}

#[test]
fn a_second_hub_says_why_it_cannot_change_themes() {
    let mut desk = Desk::new(&[("Notes", "dracula"), ("Paint", "nord")]);
    let (mut first, mut second) = (desk.open(1100.0), desk.open(1100.0));
    for h in [&mut first, &mut second] {
        set_for(h, "Notes");
        search(h, "gruvbox");
        click(h, "Gruvbox, light and dark mode");
    }
    assert!(says(&second, "Another hub window has changes waiting."));
    assert!(!says(&second, "Accept both"));
    drop(first);
    assert_eq!(desk.shows("Notes")[1], "dracula");
}

#[test]
fn an_app_added_changes_only_once_a_theme_is_accepted() {
    let desk = Desk::new(&[("Notes", "nord")]).with_ghostty();
    let mut h = desk.open(1100.0);
    click(&mut h, "Add apps");
    assert!(says(&h, "Changes its theme in ~/.config/ghostty/config"));
    click(&mut h, "Add Ghostty");
    assert!(says(&h, "It keeps its own theme until you give it one."));
    assert!(h.query_by_label("Add Ghostty").is_none());
    settled(&mut h);
    assert_eq!(desk.ghostty(), MINE);

    click(&mut h, "Change Ghostty's theme");
    search(&mut h, "dracula");
    click(&mut h, "Dracula, light and dark mode");
    assert!(says(&h, "Accept the change to Ghostty"));
    settled(&mut h);
    assert_eq!(desk.ghostty(), MINE);
    click(&mut h, "Accept the change to Ghostty");
    settled(&mut h);
    assert!(
        desk.ghostty()
            .contains("theme = light:themespace-hub-light")
    );

    undo(&mut h);
    settled(&mut h);
    assert_eq!(desk.ghostty(), MINE);
    undo(&mut h);
    click(&mut h, "Apps");
    assert!(says(&h, "Add Ghostty"));
}

#[test]
fn an_added_app_follows_its_group_and_gets_its_own_theme_back() {
    let mut desk = Desk::new(&[("Notes", "nord")]).with_ghostty();
    let mut h = desk.open(1100.0);
    click(&mut h, "Apps");
    click(&mut h, "Add Ghostty");
    click(&mut h, "Board");
    // It has no theme to give, so it takes theirs though it was dropped on.
    let to = over(&h, "Ghostty, on its own");
    drag(&mut h, "Notes, on its own", to);
    settled(&mut h);
    assert_eq!(desk.wears("Notes"), "nord");
    let theme = desk.computer(&[]).config;
    let theme = theme.join("ghostty/themes/themespace-hub-dark");
    let nord = fs::read_to_string(&theme).unwrap();
    desk.choose("Notes", "dracula");
    h.run();
    settled(&mut h);
    assert_ne!(fs::read_to_string(&theme).unwrap(), nord);

    // It catches up with what changed while the hub was closed.
    drop(h);
    desk.choose("Notes", "nord");
    let mut h = desk.open(1100.0);
    settled(&mut h);
    assert_eq!(fs::read_to_string(&theme).unwrap(), nord);

    click(&mut h, "Ghostty, in Ghostty and Notes");
    click(&mut h, "Use its own theme");
    settled(&mut h);
    assert_eq!(desk.ghostty(), MINE);
    assert!(says(&h, "Ghostty, on its own") && !theme.exists());
    undo(&mut h);
    settled(&mut h);
    assert_eq!(fs::read_to_string(&theme).unwrap(), nord);
    click(&mut h, "Ghostty, in Ghostty and Notes");
    click(&mut h, "Take off the hub");
    settled(&mut h);
    assert_eq!(desk.ghostty(), MINE);
    assert!(!says(&h, "Ghostty, "));
}

#[test]
fn one_that_cannot_be_changed_says_why_and_can_be_tried_again() {
    let desk = Desk::new(&[("Notes", "nord")]);
    let system = desk.computer(&["code"]);
    let stop = desk.folder.path().join("bin/code-fails");
    fs::write(&stop, "").unwrap();
    let mut h = desk.open(1100.0);
    click(&mut h, "Apps");
    click(&mut h, "Add VS Code");
    click(&mut h, "Board");
    click(&mut h, "VS Code, on its own");
    click(&mut h, "Group with");
    click(&mut h, "Notes");
    keep_name(&mut h);
    settled(&mut h);
    assert!(says(&h, "Couldn't change VS Code.") && says(&h, "no luck"));
    let settings = system.config.join("Code/User/settings.json");
    assert!(!settings.exists());
    fs::remove_file(stop).unwrap();
    click(&mut h, "VS Code, in Notes and VS Code");
    click(&mut h, "Try again");
    settled(&mut h);
    assert!(
        fs::read_to_string(settings)
            .unwrap()
            .contains("ThemeSpace Dark")
    );
    assert!(h.state().keeper.problems.is_empty());
}

/// VS Code in a group with Notes, both in Nord, and its settings.
fn with_code(desk: &Desk, width: f32, grouped: bool) -> (Harness<'static, Window>, PathBuf) {
    let system = desk.computer(&["code"]);
    crate::picks::tests::installed(&system);
    let settings = system.config.join("Code/User/settings.json");
    let mut h = desk.open(width);
    let ctx = h.ctx.clone();
    let app = || "vscode".to_owned();
    h.state_mut().act(&ctx, Act::Add("vscode"));
    if grouped {
        let notes = h.state().board.apps.iter().find(|app| app.name == "Notes");
        let with = notes.unwrap().program.clone();
        h.state_mut().act(&ctx, Act::Group { app: app(), with });
        h.state_mut().naming = None;
    } else {
        let nord = Theme::all().iter().find(|t| t.id == "nord").unwrap();
        let theme = Box::new(nord.clone());
        let put_on = Act::PutOn {
            id: app(),
            theme,
            mode: None,
        };
        h.state_mut().act(&ctx, put_on);
        h.state_mut().act(&ctx, Act::Accept(vec![app()], None));
    }
    settled(&mut h);
    assert!(
        fs::read_to_string(&settings)
            .unwrap()
            .contains("ThemeSpace Dark")
    );
    (h, settings)
}

/// Someone picks a theme for dark mode in VS Code.
fn pick(h: &mut Harness<'_, Window>, settings: &Path, name: &str) {
    let mut now: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(settings).unwrap()).unwrap();
    now["workbench.preferredDarkColorTheme"] = name.into();
    fs::write(settings, now.to_string()).unwrap();
    thread::sleep(crate::follow::SETTLING);
    h.state_mut().keeper.look_now();
    h.run();
    settled(h);
}

fn wears(h: &Harness<'_, Window>, app: &str) -> Option<[String; 2]> {
    let board = &h.state().board;
    let app = board.apps.iter().find(|each| each.name == app).unwrap();
    let pair = app.wears.as_ref()?;
    Some([pair.light.id.clone(), pair.dark.id.clone()])
}

/// With `SHOTS`, also pictures.
#[test]
fn a_theme_picked_inside_an_app_can_be_for_its_whole_group() {
    let desk = Desk::new(&[("Notes", "nord")]);
    let (mut h, settings) = with_code(&desk, 1100.0, true);
    pick(&mut h, &settings, "Dracula Theme");
    assert!(says(&h, "VS Code picked Dracula Theme") && says(&h, "Use it for the whole group?"));
    if let Some(out) = std::env::var_os("SHOTS") {
        let picture = h.render().unwrap();
        picture.save(PathBuf::from(out).join("picked.png")).unwrap();
    }
    assert!(h.state().toast.is_none());
    // Nothing is written until then.
    assert_eq!(wears(&h, "Notes").unwrap(), ["nord", "nord"]);
    let text = fs::read_to_string(&settings).unwrap();
    assert!(text.contains("Dracula Theme"));
    click(&mut h, "Use for all");
    settled(&mut h);
    assert_eq!(wears(&h, "Notes").unwrap(), ["nord", "dracula"]);
    assert_eq!(wears(&h, "VS Code"), wears(&h, "Notes"));
    let text = fs::read_to_string(&settings).unwrap();
    assert!(text.contains("ThemeSpace Dark"));
    h.state_mut().keeper.look_now();
    h.run();
    assert!(!says(&h, "picked") && h.state().changes.pairs.is_empty());
}

#[test]
fn an_app_can_keep_the_theme_picked_in_it_to_itself() {
    let desk = Desk::new(&[("Notes", "nord")]);
    let (mut h, settings) = with_code(&desk, 1100.0, true);
    pick(&mut h, &settings, "Deep");
    click(&mut h, "Only VS Code");
    settled(&mut h);
    assert!(says(&h, "VS Code keeps Deep, on its own."));
    assert_eq!(wears(&h, "VS Code"), None);
    assert_eq!(wears(&h, "Notes").unwrap(), ["nord", "nord"]);
    assert!(h.state().board.groups.is_empty());
    let left = "{\n  \"workbench.colorTheme\": \"Deep\"\n}\n";
    let now: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    assert_eq!(
        now,
        serde_json::from_str::<serde_json::Value>(left).unwrap()
    );

    undo(&mut h);
    settled(&mut h);
    assert_eq!(wears(&h, "VS Code").unwrap(), ["nord", "nord"]);
    let text = fs::read_to_string(&settings).unwrap();
    assert!(text.contains("ThemeSpace Dark"));
}

#[test]
fn nobody_is_asked_about_a_pick_that_s_for_no_one_else() {
    for (grouped, name, why) in [
        (false, "Deep", "The hub leaves it alone now."),
        (
            true,
            "Gone",
            "The hub can't read its colors, so it left its group.",
        ),
        (true, "Day", "It's a light theme, picked for dark mode"),
        (true, "", "VS Code picked its default theme."),
    ] {
        let desk = Desk::new(&[("Notes", "nord")]);
        let (mut h, settings) = with_code(&desk, 1100.0, grouped);
        pick(&mut h, &settings, name);
        assert!(says(&h, why), "{name}");
        assert!(h.state().changes.pairs.is_empty());
        assert_eq!(wears(&h, "VS Code"), None);
        assert_eq!(wears(&h, "Notes").unwrap(), ["nord", "nord"]);
        let text = fs::read_to_string(&settings).unwrap_or_default();
        assert!(!text.contains("ThemeSpace") && text.contains(name));
    }
}

#[test]
fn a_pick_waits_for_a_change_that_waits_already_and_goes_when_it_s_taken_back() {
    let desk = Desk::new(&[("Notes", "nord")]);
    let (mut h, settings) = with_code(&desk, 1100.0, true);
    let id = h.state().board.groups[0].id.clone();
    let gruvbox = Theme::all().iter().find(|t| t.id == "gruvbox").unwrap();
    let put_on = Act::PutOn {
        id: id.clone(),
        theme: Box::new(gruvbox.clone()),
        mode: None,
    };
    let ctx = h.ctx.clone();
    h.state_mut().act(&ctx, put_on);
    pick(&mut h, &settings, "Deep");
    assert!(!says(&h, "picked"));
    h.state_mut().act(&ctx, Act::Reject(vec![id], None));
    h.run();
    assert!(says(&h, "VS Code picked Deep"));
    // Another one, the group's own by its real name, and the hub's again.
    pick(&mut h, &settings, "Dracula Theme");
    assert!(says(&h, "VS Code picked Dracula Theme") && !says(&h, "picked Deep"));
    pick(&mut h, &settings, "ThemeSpace Dark");
    assert!(!says(&h, "picked") && h.state().changes.pairs.is_empty());
    assert_eq!(wears(&h, "VS Code").unwrap(), ["nord", "nord"]);
}

#[test]
fn a_pick_beside_another_change_is_answered_with_it() {
    for (answer, code, alone) in [
        ("Reject all", None, "nord"),
        ("Accept all", Some("deep-001122"), "gruvbox"),
    ] {
        let desk = Desk::new(&[("Notes", "nord"), ("Mail", "nord")]);
        let (mut h, settings) = with_code(&desk, 1100.0, true);
        pick(&mut h, &settings, "Deep");
        let mail = h.state().board.apps.iter().find(|app| app.name == "Mail");
        let gruvbox = Theme::all().iter().find(|t| t.id == "gruvbox").unwrap();
        let put_on = Act::PutOn {
            id: mail.unwrap().program.clone(),
            theme: Box::new(gruvbox.clone()),
            mode: None,
        };
        let ctx = h.ctx.clone();
        h.state_mut().act(&ctx, put_on);
        h.run();
        assert!(says(&h, "3 changes") && says(&h, "VS Code picked Deep"));
        click(&mut h, answer);
        settled(&mut h);
        assert!(h.state().changes.pairs.is_empty() && !says(&h, "picked"));
        let dark = |app: &str| wears(&h, app).map(|[_, dark]| dark);
        assert_eq!(dark("VS Code").as_deref(), code, "{answer}");
        assert_eq!(dark("Notes").as_deref(), code.or(Some("nord")));
        assert_eq!(dark("Mail").as_deref(), Some(alone));
        let text = fs::read_to_string(&settings).unwrap();
        assert_eq!(text.contains("ThemeSpace Dark"), code.is_some());
    }
}

/// What the panel in VS Code has on, for light and dark, by name.
fn in_panel(settings: &Path) -> (PathBuf, serde_json::Value) {
    let file = "globalStorage/themespace.themespace/settings.json";
    let file = settings.with_file_name(file);
    let text = fs::read_to_string(&file).unwrap();
    (file, serde_json::from_str(&text).unwrap())
}

/// Someone picks a theme for dark mode in ThemeSpace's panel in VS Code.
fn pick_in_panel(settings: &Path, id: &str) {
    let (file, mut now) = in_panel(settings);
    let theme = Theme::all().iter().find(|t| t.id == id).unwrap();
    now["dark"] = serde_json::to_value(theme).unwrap();
    fs::write(file, now.to_string()).unwrap();
}

fn looks(h: &mut Harness<'_, Window>) {
    h.state_mut().keeper.look_now();
    h.run();
    settled(h);
}

#[test]
fn a_theme_picked_in_the_panel_is_for_the_whole_group_and_nobody_is_asked() {
    let desk = Desk::new(&[("Notes", "nord")]);
    let (mut h, settings) = with_code(&desk, 1100.0, true);
    // Something waits for them.
    let id = h.state().board.groups[0].id.clone();
    let gruvbox = Theme::all().iter().find(|t| t.id == "gruvbox").unwrap();
    let put_on = Act::PutOn {
        id,
        theme: Box::new(gruvbox.clone()),
        mode: None,
    };
    let ctx = h.ctx.clone();
    h.state_mut().act(&ctx, put_on);

    pick_in_panel(&settings, "dracula");
    looks(&mut h);
    assert_eq!(wears(&h, "Notes").unwrap(), ["nord", "dracula"]);
    assert_eq!(wears(&h, "VS Code"), wears(&h, "Notes"));
    assert!(says(&h, "picked in VS Code. What waited for it is gone."));
    assert!(h.state().changes.pairs.is_empty());

    // The way back, in the panel too.
    undo(&mut h);
    settled(&mut h);
    assert_eq!(wears(&h, "Notes").unwrap(), ["nord", "nord"]);
    assert_eq!(in_panel(&settings).1["dark"]["id"], "nord");
    assert_eq!(h.state().changes.pairs.len(), 1);
}

/// What an app's own ThemeSpace plugin runs, while the hub's window is open or not.
fn pick_in_plugin(desk: &Desk, app: &str, theme: &str, mode: Option<&str>) -> Result<(), Error> {
    let args = Args {
        rest: vec![theme.to_owned()],
        app: Some(vec![app.to_owned()]),
        mode: mode.map(str::to_owned),
        ..Args::default()
    };
    let system = desk.computer(&["ghostty", "nvim"]);
    pick::pick_in(&system, &Desk::hub(&desk.folder, "Plugin"), &args)
}

#[test]
fn a_theme_picked_in_an_apps_plugin_is_for_the_whole_group_and_can_be_undone() {
    let desk = Desk::new(&[("Notes", "nord")]).with_ghostty();
    let mut window = desk.window();
    window.system = desk.computer(&["ghostty", "nvim"]);
    let mut h = Desk::show(window, vec2(1100.0, 750.0));
    let ctx = h.ctx.clone();
    let apps = &h.state().board.apps;
    let notes = apps.iter().find(|app| app.name == "Notes").unwrap();
    let notes = notes.program.clone();
    for id in ["neovim", "ghostty"] {
        h.state_mut().act(&ctx, Act::Add(id));
        let (app, with) = (id.to_owned(), notes.clone());
        h.state_mut().act(&ctx, Act::Group { app, with });
        h.state_mut().naming = None;
    }
    settled(&mut h);
    assert!(desk.ghostty().contains("themespace-hub"));
    let nord = desk.ghostty_colors();
    // Something waits for them.
    let id = h.state().board.groups[0].id.clone();
    let gruvbox = Theme::all().iter().find(|t| t.id == "gruvbox").unwrap();
    let theme = Box::new(gruvbox.clone());
    let mode = None;
    h.state_mut().act(&ctx, Act::PutOn { id, theme, mode });

    pick_in_plugin(&desk, "neovim", "dracula", Some("dark")).unwrap();
    // It's on the other app before the hub hears of it.
    assert_ne!(desk.ghostty_colors(), nord);
    looks(&mut h);
    for app in ["Notes", "Neovim", "Ghostty"] {
        assert_eq!(wears(&h, app).unwrap(), ["nord", "dracula"], "{app}");
    }
    assert!(says(&h, "picked in Neovim. What waited for it is gone."));
    undo(&mut h);
    settled(&mut h);
    assert_eq!(wears(&h, "Notes").unwrap(), ["nord", "nord"]);
    assert_eq!(desk.ghostty_colors(), nord);
    assert_eq!(h.state().changes.pairs.len(), 1);

    // What can't be done changes nothing.
    for (app, theme) in [("neovim", "no-such-theme"), ("kitty", "dracula")] {
        assert!(pick_in_plugin(&desk, app, theme, None).is_err(), "{app}");
    }
    assert_eq!(desk.ghostty_colors(), nord);
    // One picked while the window was closed isn't told of later.
    drop(h);
    pick_in_plugin(&desk, "neovim", "dracula", None).unwrap();
    let h = desk.open(1100.0);
    assert_eq!(wears(&h, "Notes").unwrap(), ["dracula", "dracula"]);
    assert!(!says(&h, "picked in"));
}

/// The hub hears of the first when the panel has the second on already.
#[test]
fn the_last_of_two_quick_picks_in_the_panel_is_the_one_that_stays() {
    for second in ["gruvbox", "nord"] {
        let desk = Desk::new(&[("Notes", "nord")]);
        let (mut h, settings) = with_code(&desk, 1100.0, true);
        pick_in_panel(&settings, "dracula");
        h.state_mut().keeper.look_now();
        let ctx = h.ctx.clone();
        h.state_mut().keeper.look();
        let first = h.state_mut().hear_panels().unwrap();
        pick_in_panel(&settings, second);
        h.state_mut().act(&ctx, first);
        settled(&mut h);
        looks(&mut h);
        assert_eq!(in_panel(&settings).1["dark"]["id"], second);
        assert_eq!(wears(&h, "Notes").unwrap(), ["nord", second]);
        assert_eq!(wears(&h, "VS Code"), wears(&h, "Notes"));
    }
}

#[test]
fn a_pick_in_the_panel_while_the_hub_was_closed_counts_once_it_opens() {
    let desk = Desk::new(&[("Notes", "nord")]);
    let (h, settings) = with_code(&desk, 1100.0, true);
    drop(h);
    pick_in_panel(&settings, "dracula");
    desk.computer(&["code"]);
    let mut h = desk.open(1100.0);
    settled(&mut h);
    looks(&mut h);
    assert_eq!(wears(&h, "Notes").unwrap(), ["nord", "dracula"]);
    assert_eq!(in_panel(&settings).1["dark"]["id"], "dracula");
}

#[test]
fn the_panel_names_the_other_apps_while_the_hub_is_open() {
    let desk = Desk::new(&[("Notes", "nord")]);
    let (mut h, settings) = with_code(&desk, 1100.0, true);
    looks(&mut h);
    let file = settings.with_file_name("globalStorage/themespace.themespace/group.json");
    let said = |file: &Path| -> serde_json::Value {
        serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap()
    };
    assert_eq!(said(&file)["apps"], serde_json::json!(["Notes"]));
    assert_eq!(said(&file)["pid"], std::process::id());
    let ctx = h.ctx.clone();
    let out = Act::Out {
        app: "vscode".to_owned(),
        at: None,
    };
    h.state_mut().act(&ctx, out);
    looks(&mut h);
    assert!(!file.exists());
    undo(&mut h);
    looks(&mut h);
    assert!(file.exists());
    drop(h);
    assert!(!file.exists());
}

#[test]
fn a_pick_can_be_answered_in_a_narrow_window() {
    let desk = Desk::new(&[("Notes", "nord")]);
    let (mut h, settings) = with_code(&desk, 380.0, true);
    pick(&mut h, &settings, "Deep");
    if let Some(out) = std::env::var_os("SHOTS") {
        let picture = h.render().unwrap();
        picture
            .save(PathBuf::from(out).join("picked-narrow.png"))
            .unwrap();
    }
    click(&mut h, "Yes: VS Code's theme");
    settled(&mut h);
    assert_eq!(wears(&h, "Notes").unwrap(), ["nord", "deep-001122"]);
}

/// With `SHOTS`, also pictures.
#[test]
fn one_that_shows_nothing_until_a_restart_says_so_and_can_be_restarted() {
    let desk = Desk::new(&[("Notes", "nord")]);
    let system = desk.computer(&["gitcomet"]);
    let session = system.state.join("gitcomet/session.json");
    fs::create_dir_all(session.parent().unwrap()).unwrap();
    fs::write(&session, r#"{"version":6}"#).unwrap();
    let save = |h: &mut Harness<'static, Window>, name: &str| {
        if let Some(out) = std::env::var_os("SHOTS") {
            let picture = h.render().unwrap();
            picture.save(PathBuf::from(out).join(name)).unwrap();
        }
    };
    let mut h = desk.open(1100.0);
    click(&mut h, "Apps");
    click(&mut h, "Add GitComet");
    settled(&mut h);
    click(&mut h, "Details on GitComet");
    let is_faint = |h: &Harness<'_, Window>| {
        let button = h.get_by_label("Restart: GitComet");
        button.accesskit_node().is_disabled()
    };
    assert!(is_faint(&h) && says(&h, "Shows once it's restarted."));
    save(&mut h, "restart-faint.png");

    let open = opens(&system, 7, "gitcomet");
    let program = "gitcomet".to_owned();
    let nord = Theme::all().iter().find(|t| t.id == "nord").unwrap();
    let act = Act::PutOn {
        id: program,
        theme: Box::new(nord.clone()),
        mode: None,
    };
    let ctx = h.ctx.clone();
    h.state_mut().act(&ctx, act);
    h.run();
    click(&mut h, "Accept the change to GitComet");
    settled(&mut h);
    assert!(says(&h, "Nord. Not showing yet") && !is_faint(&h));
    save(&mut h, "restart.png");

    click(&mut h, "Board");
    click(&mut h, "GitComet, on its own");
    assert!(says(&h, "It's open in an older theme.") && !says(&h, "Open GitComet"));
    save(&mut h, "restart-menu.png");
    let kill = desk.folder.path().join("bin/kill");
    fs::write(&kill, format!("#!/bin/sh\nrm -r '{}'\n", open.display())).unwrap();
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    fs::set_permissions(&kill, mode).unwrap();
    click(&mut h, "Restart GitComet");
    settled(&mut h);
    assert!(!open.exists() && h.state().keeper.problems.is_empty());
    click(&mut h, "GitComet, on its own");
    assert!(says(&h, "Open GitComet") && !says(&h, "Restart GitComet"));
}

/// `SHOTS=<folder> cargo test -p themespace-cli pictures -- --ignored`
#[test]
#[ignore = "makes pictures to look at"]
fn pictures() {
    let out = PathBuf::from(std::env::var("SHOTS").unwrap());
    let mut save = |h: &mut Harness<'static, Window>, name: &str| {
        h.render()
            .unwrap()
            .save(out.join(format!("{name}.png")))
            .unwrap();
    };
    let first = Desk::new(&[]);
    save(&mut first.open(1100.0), "first");
    save(&mut first.open(400.0), "first-narrow");
    let desk = Desk::new(&[
        ("Atlas", "nord"),
        ("Fieldnote", "gruvbox"),
        ("Kettle", "matcha"),
        ("Ledger", "nord"),
        ("Marrow Mail", "orchid"),
        ("Notes for GPUI", "dracula"),
        ("Obsidian", "afterglow"),
        ("Paint", "tideline"),
        ("Sketchbook", "papertrail"),
        ("Terminal", "dracula"),
    ]);
    let mut h = desk.open(1100.0);
    save(&mut h, "alone");
    for (app, with) in [
        ("Atlas, on its own", "Ledger"),
        ("Notes for GPUI, on its own", "Terminal"),
        ("Kettle, on its own", "Notes for GPUI and Terminal"),
        ("Fieldnote, on its own", "Paint"),
    ] {
        group(&mut h, app, with);
    }
    click(&mut h, "Group: Atlas and Ledger");
    save(&mut h, "group-menu");
    click(&mut h, "Rename");
    h.event(Event::Text("Planning".to_owned()));
    h.run();
    save(&mut h, "naming");
    h.key_press(Key::Enter);
    h.run();
    click(&mut h, "Tidy up");
    save(&mut h, "many");
    let to = over(&h, "Paint, in Fieldnote and Paint");
    hold(&mut h, "Obsidian, on its own", to);
    save(&mut h, "over-a-group");
    h.event(Event::PointerMoved(pos2(800.0, 610.0)));
    h.run_steps(2);
    save(&mut h, "over-the-board");
    button(&mut h, pos2(800.0, 610.0), false);
    h.run();
    click(&mut h, "Obsidian, on its own");
    save(&mut h, "app-menu");
    click(&mut h, "Copy theme");
    click(&mut h, "Obsidian, on its own");
    click(&mut h, "Group with");
    save(&mut h, "app-menu-group");
    h.key_press(Key::Escape);
    h.run();
    click(&mut h, "Paint, in Fieldnote and Paint");
    save(&mut h, "app-menu-in-group");
    click(&mut h, "See history");
    save(&mut h, "history-of-one");
    click(&mut h, "Board");
    h.key_press(Key::Escape);
    h.run();
    themes_pictures(&mut h, &mut save);
    click(&mut h, "Board");
    click(&mut h, "Dark hub");
    save(&mut h, "many-light");
    group(&mut h, "Hub, on its own", "Planning");
    save(&mut h, "hub-in-nord");
    click(&mut h, "Settings");
    save(&mut h, "settings");
    drop(h);
    let mut h = desk.open(400.0);
    save(&mut h, "many-narrow");
    drop(h);
    let mut h = desk.open_at(vec2(400.0, 1200.0));
    set_for(&mut h, "Planning");
    save(&mut h, "themes-narrow");
    search(&mut h, "gruvbox");
    click(&mut h, "Gruvbox, light and dark mode");
    assert!(says(&h, "Accept both changes to Planning"));
    save(&mut h, "themes-narrow-change");
    click(&mut h, "Hide");
    click(&mut h, "Open Gruvbox, light and dark mode");
    save(&mut h, "theme-narrow");
}

/// `SHOTS=<folder> cargo test -p themespace-cli pictures -- --ignored`
#[test]
#[ignore = "makes pictures to look at"]
fn apps_pictures() {
    let out = PathBuf::from(std::env::var("SHOTS").unwrap());
    let save = |h: &mut Harness<'static, Window>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(out.join(format!("{name}.png"))).unwrap();
    };
    let desk = Desk::new(&[("Notes", "nord"), ("Paint", "orchid")]).with_ghostty();
    desk.computer(&[
        "code",
        "cursor",
        "codium",
        "bat",
        "tmux",
        "zed",
        "kitty",
        "alacritty",
        "foot",
        "wezterm",
        "zellij",
        "starship",
        "nvim",
        "hx",
        "btop",
        "lazygit",
        "rofi",
        "warp-terminal",
        "konsole",
        "subl",
        "vesktop",
    ]);
    save(
        &mut Desk::new(&[]).with_ghostty().open(1100.0),
        "apps-first",
    );
    let mut h = desk.open(1100.0);
    click(&mut h, "Apps");
    save(&mut h, "apps-found");
    for name in ["Ghostty", "tmux", "VS Code"] {
        click(&mut h, &format!("Add {name}"));
    }
    save(&mut h, "apps-added");
    click(&mut h, "Board");
    save(&mut h, "apps-board-own");
    group(&mut h, "Ghostty, on its own", "tmux");
    save(&mut h, "apps-own-group");
    let stop = desk.folder.path().join("bin/code-fails");
    fs::write(&stop, "").unwrap();
    click(&mut h, "VS Code, on its own");
    click(&mut h, "Group with");
    click(&mut h, "Notes");
    keep_name(&mut h);
    settled(&mut h);
    save(&mut h, "apps-problem");
    click(&mut h, "VS Code, in Notes and VS Code");
    save(&mut h, "apps-problem-menu");
    h.key_press(Key::Escape);
    h.run();
    click(&mut h, "Themes");
    save(&mut h, "apps-themes");
    set_for(&mut h, "Ghostty and tmux");
    save(&mut h, "apps-set");
    search(&mut h, "dracula");
    click(&mut h, "Dracula, light and dark mode");
    save(&mut h, "apps-waiting");
    click(&mut h, "Accept the change to Ghostty and tmux");
    settled(&mut h);
    click(&mut h, "Apps");
    click(&mut h, "Details on VS Code");
    save(&mut h, "apps-details-problem");
    click(&mut h, "Details on Ghostty");
    click(&mut h, "Dark hub");
    save(&mut h, "apps-details-light");
    fs::remove_file(&stop).unwrap();
    drop(h);
    let mut h = desk.open(400.0);
    click(&mut h, "Apps");
    click(&mut h, "Details on Ghostty");
    save(&mut h, "apps-narrow");
}

fn themes_pictures(
    h: &mut Harness<'static, Window>,
    save: &mut dyn FnMut(&mut Harness<'static, Window>, &str),
) {
    click(h, "Themes");
    save(h, "themes");
    set_for(h, "Marrow Mail");
    save(h, "themes-set");
    search(h, "gruvbox");
    click(h, "Gruvbox, light and dark mode");
    save(h, "themes-change");
    search(h, "blue");
    save(h, "themes-blue");
    click(h, "For Planning");
    search(h, "matcha");
    click(h, "Matcha, light mode only");
    search(h, "");
    save(h, "themes-changes");
    click(h, "Board");
    save(h, "board-changes");
    click(h, "Themes");
    click(h, "Hide");
    search(h, "gruvbox");
    click(h, "Open Gruvbox, light and dark mode");
    save(h, "theme");
    click(h, "Code");
    click(h, "Preview");
    save(h, "theme-preview");
    h.get_all_by_label("Put on").next().unwrap().click();
    h.run();
    save(h, "theme-put-on");
    h.key_press(Key::Escape);
    h.run();
    click(h, "Stop");
    click(h, "All themes");
    search(h, "argonaut");
    click(h, "Open Argonaut, dark mode only");
    save(h, "theme-dark-only");
    click(h, "Reject all");
    click(h, "Dark hub");
    click(h, "Themes");
    search(h, "");
    save(h, "themes-light");
    click(h, "Dark hub");
}
