//! What a click on a piece offers, and a group's name.
use std::cell::RefCell;

use egui_kittest::kittest::NodeT as _;

use super::{looks::group, *};

thread_local! {
    static STARTED: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
}

fn typed(h: &mut Harness<'_, Window>, text: &str) {
    h.event(Event::Text(text.to_owned()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn aim(h: &mut Harness<'_, Window>, label: &str) {
    h.get_by_label(label).focus();
    h.run();
}

fn press(h: &mut Harness<'_, Window>, key: Key) {
    h.key_press(key);
    h.run();
}

#[test]
fn it_opens_apps_that_have_a_window() {
    let desk = Desk::new(&[("Mail", "nord")]).with_ghostty();
    let system = desk.computer(&["ghostty", "bat"]);
    let mut h = desk.open(1100.0);
    h.state_mut().start = |program| {
        STARTED.with_borrow_mut(|all| all.push(program.to_owned()));
        Ok(())
    };
    for name in ["Ghostty", "bat"] {
        click(&mut h, "Apps");
        click(&mut h, &format!("Add {name}"));
    }
    click(&mut h, "Board");
    for (app, opens) in [
        ("Mail", true),
        ("Ghostty", true),
        ("bat", false),
        ("Hub", false),
    ] {
        click(&mut h, &format!("{app}, on its own"));
        assert_eq!(says(&h, &format!("Open {app}")), opens, "{app}");
        if opens {
            click(&mut h, &format!("Open {app}"));
            assert!(says(&h, &format!("Opening {app}…")));
        } else {
            press(&mut h, Key::Escape);
        }
    }
    let ghostty = system.which("ghostty").unwrap();
    let mail = desk.folder.path().join("Mail");
    assert_eq!(STARTED.take(), [mail, ghostty]);

    h.state_mut().start = |_| Err(io::ErrorKind::NotFound.into());
    click(&mut h, "Mail, on its own");
    click(&mut h, "Open Mail");
    assert!(says(&h, "Couldn't open Mail."));
}

#[cfg(unix)]
#[test]
fn starting_runs_the_program_and_says_when_it_cannot() {
    use std::os::unix::fs::PermissionsExt as _;
    let folder = tempfile::tempdir().unwrap();
    let (program, ran) = (folder.path().join("app"), folder.path().join("ran"));
    fs::write(&program, format!("#!/bin/sh\necho > '{}'\n", ran.display())).unwrap();
    assert!(system::start(&program).is_err());
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    system::start(&program).unwrap();
    let start = Instant::now();
    while !ran.exists() {
        assert!(start.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(5));
    }
    assert!(system::start(&folder.path().join("gone")).is_err());
}

#[test]
fn a_theme_is_copied_and_pasted_and_waits() {
    let mut desk = Desk::new(&[("Mail", "matcha"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    click(&mut h, "Paint, on its own");
    let paste = h.get_by_label("Paste theme");
    assert!(paste.accesskit_node().is_disabled());
    click(&mut h, "Copy theme");
    assert!(says(&h, "Copied Nord."));
    click(&mut h, "Mail, on its own");
    click(&mut h, "Paste Nord");
    assert!(says(&h, "Accept both changes to Mail"));
    assert_eq!(desk.shows("Mail"), ["nord", "nord"]);
    assert_eq!(desk.wears("Mail"), "matcha");
    click(&mut h, "Accept both changes to Mail");
    assert_eq!(desk.wears("Mail"), "nord");

    // Light and dark can differ, and the keys do the same.
    set_for(&mut h, "Mail");
    search(&mut h, "dracula");
    click(&mut h, "Dracula, light and dark mode");
    click(&mut h, "Accept the light change to Mail");
    click(&mut h, "Reject the dark change to Mail");
    click(&mut h, "Board");
    aim(&mut h, "Mail, on its own");
    h.event(Event::Copy);
    h.run();
    assert!(says(&h, "Copied Dracula / Nord."));
    group(&mut h, "Notes, on its own", "Paint");
    aim(&mut h, "Paint, in Notes and Paint");
    h.event(Event::Paste("anything".to_owned()));
    h.run();
    for app in ["Notes", "Paint"] {
        assert_eq!(desk.shows(app), ["dracula", "nord"], "{app}");
    }
}

#[test]
fn an_apps_history_is_only_its_own() {
    let mut desk = Desk::new(&[("Mail", "nord"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    for (app, theme) in [
        ("Mail", "matcha"),
        ("Notes", "orchid"),
        ("Paint", "gruvbox"),
    ] {
        desk.choose(app, theme);
        h.run();
    }
    click(&mut h, "Notes, on its own");
    click(&mut h, "See history");
    assert!(says(&h, "Notes's history") && says(&h, "Orchid"));
    assert!(!says(&h, "Matcha") && !says(&h, "Gruvbox"));
    assert!(!says(&h, "Undo to here") && !says(&h, "Start"));
    let one = h.query_all_by_label_contains("Undo this change");
    assert_eq!(one.count(), 1);
    h.query_all_by_label_contains("Undo this change")
        .next()
        .unwrap()
        .click();
    h.run();
    let [mail, notes, paint] = ["Mail", "Notes", "Paint"].map(|app| desk.wears(app));
    assert_eq!([&*mail, &*notes, &*paint], ["matcha", "dracula", "gruvbox"]);
    assert!(says(&h, "Redo this change"));

    click(&mut h, "Board");
    click(&mut h, "Hub, on its own");
    click(&mut h, "See history");
    assert!(says(&h, "Nothing yet."));
    click(&mut h, "History");
    assert!(says(&h, "Matcha") && says(&h, "Gruvbox") && says(&h, "Start"));
}

#[test]
fn a_new_group_is_named_by_typing() {
    let desk = Desk::new(&[("Mail", "matcha"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Notes, on its own", to);
    let name = h.get_by_label("Group name").value();
    assert_eq!(name.as_deref(), Some("Notes and Paint"));
    typed(&mut h, "Work");
    assert!(says(&h, "Group: Work"));

    // One more doesn't ask again.
    let to = over(&h, "Paint, in Work");
    drag(&mut h, "Mail, on its own", to);
    assert!(says(&h, "Group: Work"));
    let tab = over(&h, "Group: Work");
    h.event(Event::PointerMoved(tab));
    h.step();
    // Every event takes a quarter of a second here.
    h.ctx
        .options_mut(|o| o.input_options.max_double_click_delay = 2.0);
    for down in [true, false, true, false] {
        button(&mut h, tab, down);
    }
    h.run();
    typed(&mut h, "Desk");
    assert!(says(&h, "Group: Desk") && !says(&h, "Split up"));
}

#[test]
fn a_group_nobody_names_follows_its_apps() {
    let desk = Desk::new(&[("Mail", "matcha"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Notes, on its own", to);
    press(&mut h, Key::Enter);
    assert!(h.state().board.groups[0].name.is_empty());
    assert!(says(&h, "Group: Notes and Paint"));
    group(&mut h, "Mail, on its own", "Notes and Paint");
    assert!(says(&h, "Group: Mail, Notes and 1 more"));

    // Nobody typed yet, so the keys still undo.
    click(&mut h, "Group: Mail, Notes and 1 more");
    click(&mut h, "Split up");
    let to = over(&h, "Paint, on its own");
    drag(&mut h, "Notes, on its own", to);
    undo(&mut h);
    assert!(h.state().board.groups.is_empty() && h.state().naming.is_none());
}

#[test]
fn the_arrow_keys_move_a_piece_as_far_as_the_edge() {
    let desk = Desk::new(&[("Mail", "nord")]);
    let mut h = desk.open(1100.0);
    aim(&mut h, "Mail, on its own");
    let id = h.state().item_of(
        &h.state()
            .board
            .apps
            .iter()
            .find(|a| a.name == "Mail")
            .unwrap()
            .program,
    );
    let start = h.state().now.places[&id];
    press(&mut h, Key::ArrowRight);
    press(&mut h, Key::ArrowDown);
    let place = h.state().now.places[&id];
    assert_eq!(place[1], start[1] + 1);
    for _ in 0..place[1] {
        press(&mut h, Key::ArrowUp);
    }
    let count = h.state().undo.len();
    press(&mut h, Key::ArrowUp);
    assert_eq!(h.state().now.places[&id][1], 0);
    assert_eq!(h.state().undo.len(), count);
}
