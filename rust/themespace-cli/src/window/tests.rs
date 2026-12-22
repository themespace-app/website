use std::fs;

use eframe::egui::{Event, Modifiers, PointerButton};
use egui_kittest::{Harness, kittest::Queryable as _};
use themespace::Theme;

use super::*;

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
        let file = self.folder.path().join("config/hub.json");
        Window::new(Self::hub(&self.folder, "Hub"), file).unwrap()
    }

    fn open(&self, width: f32) -> Harness<'static, Window> {
        let mut window = self.window();
        window.now.settings.mode = Mode::Dark;
        let mut started = false;
        let mut h = Harness::builder()
            .with_size(vec2(width, 750.0))
            .with_max_steps(60)
            .build_ui_state(
                move |ui, window: &mut Window| {
                    if !started {
                        fonts(ui.ctx());
                        started = true;
                    }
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

fn says(h: &Harness<'_, Window>, label: &str) -> bool {
    h.query_all_by_label_contains(label).next().is_some()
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
    click(&mut h, "Paint");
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
    click(&mut h, "Writing");
    assert_eq!(desk.wears("Mail"), "nord");
    click(&mut h, "Mail, in Writing");
    click(&mut h, "Take out of its group");
    assert!(says(&h, "Mail, on its own"));

    click(&mut h, "Mail, on its own");
    let before = over(&h, "Mail, on its own");
    click(&mut h, "Move down");
    assert!(over(&h, "Mail, on its own").y > before.y);
    h.key_press(Key::Escape);
    h.run();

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
    assert_eq!(h.state().board.groups[0].dark.id, "matcha");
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
    let file = desk.folder.path().join("config/hub.json");
    drop(desk.window());
    fs::write(&file, "{ broken").unwrap();
    assert!(Window::new(Desk::hub(&desk.folder, "Hub"), file.clone()).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "{ broken");
}

/// `SHOTS=<folder> cargo test -p themespace-cli pictures -- --ignored`
#[test]
#[ignore = "makes pictures to look at"]
fn pictures() {
    let out = PathBuf::from(std::env::var("SHOTS").unwrap());
    let save = |h: &mut Harness<'_, Window>, name: &str| {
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
        click(&mut h, app);
        click(&mut h, with);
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
    h.key_press(Key::Escape);
    h.run();
    click(&mut h, "Dark hub");
    save(&mut h, "many-light");
    click(&mut h, "Hub, on its own");
    click(&mut h, "Planning");
    save(&mut h, "hub-in-nord");
    click(&mut h, "Settings");
    save(&mut h, "settings");
    drop(h);
    save(&mut desk.open(400.0), "many-narrow");
}
