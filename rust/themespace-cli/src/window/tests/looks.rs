use super::*;

/// Notes and Paint as Writing in Nord, and Mail on its own in Orchid, saved as Look 1.
fn saved() -> (Desk, Harness<'static, Window>) {
    let desk = Desk::new(&[("Mail", "orchid"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    group(&mut h, "Notes, on its own", "Paint");
    click(&mut h, "Group: Notes and Paint");
    click(&mut h, "Rename");
    h.event(Event::Text("Writing".to_owned()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    click(&mut h, "Looks");
    assert!(says(&h, "Save this look"));
    click(&mut h, "Save this look");
    assert!(says(&h, "Saved this look."));
    assert!(says(&h, "Writing: Nord"));
    (desk, h)
}

pub(super) fn group(h: &mut Harness<'_, Window>, app: &str, with: &str) {
    click(h, app);
    click(h, "Group with");
    click(h, with);
    keep_name(h);
}

pub(super) fn give(h: &mut Harness<'_, Window>, title: &str, theme: &str, name: &str) {
    set_for(h, title);
    search(h, theme);
    click(h, name);
}

#[test]
fn a_look_changes_every_group_at_once_and_undo_takes_it_all_back() {
    let (mut desk, mut h) = saved();
    click(&mut h, "Board");
    click(&mut h, "Group: Writing");
    click(&mut h, "Split up");
    group(&mut h, "Mail, on its own", "Paint");
    give(
        &mut h,
        "Mail and Paint",
        "dracula",
        "Dracula, light and dark mode",
    );
    click(&mut h, "Accept both changes to Mail and Paint");
    let before = h.state().board.clone();
    let places = h.state().now.places.clone();
    assert_eq!(desk.wears("Mail"), "dracula");

    click(&mut h, "Looks");
    click(&mut h, "Put on Look 1");
    assert!(says(&h, "Put on Look 1."));
    assert!(h.state().changes.pairs.is_empty(), "nothing to accept");
    let worn = ["Mail", "Notes", "Paint"].map(|app| desk.wears(app));
    assert_eq!(worn, ["orchid", "nord", "nord"]);
    click(&mut h, "Board");
    assert!(says(&h, "Group: Writing") && says(&h, "Mail, on its own"));
    click(&mut h, "Looks");
    assert!(says(&h, "Look 1 is on now") && h.query_by_label("Put on Look 1").is_none());

    undo(&mut h);
    assert!(!says(&h, "Look 1 is on now"));
    assert_eq!(h.state().board, before);
    assert_eq!(h.state().now.places, places);
    let worn = ["Mail", "Notes", "Paint"].map(|app| desk.wears(app));
    assert_eq!(worn, ["dracula", "nord", "dracula"]);
}

#[test]
fn a_look_adds_and_takes_off_no_app() {
    let mut desk = Desk::new(&[("Mail", "orchid"), ("Notes", "nord")]).with_ghostty();
    let mut h = desk.open(1100.0);
    click(&mut h, "Apps");
    click(&mut h, "Add Ghostty");
    click(&mut h, "Board");
    group(&mut h, "Ghostty, on its own", "Notes");
    settled(&mut h);
    assert_ne!(desk.ghostty(), MINE);
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    click(&mut h, "Apps");
    click(&mut h, "Details on Ghostty");
    click(&mut h, "Take off the hub: Ghostty");
    settled(&mut h);
    assert_eq!(desk.ghostty(), MINE);

    // An app that comes later isn't the look's to change.
    let mut later = Desk::hub(&desk.folder, "Later");
    let mut settings = Settings::default();
    settings.choose("dracula");
    later.share(&mut settings).unwrap();
    desk.apps.push(("Later", later, settings));
    h.run();
    click(&mut h, "Looks");
    desk.choose("Notes", "matcha");
    h.run();
    click(&mut h, "Put on Look 1");
    assert!(says(
        &h,
        "Put on Look 1. Ghostty isn't on the Board, so it was left out."
    ));
    settled(&mut h);
    assert_eq!(desk.ghostty(), MINE);
    assert!(h.state().board.app("ghostty").is_none());
    assert!(h.state().board.groups.is_empty(), "Notes is just Notes");
    assert_eq!(desk.wears("Notes"), "nord");
    assert_eq!(desk.wears("Later"), "dracula");
}

#[test]
fn an_app_that_had_its_own_theme_gets_it_back() {
    let desk = Desk::new(&[("Notes", "nord")]).with_ghostty();
    let mut h = desk.open(1100.0);
    click(&mut h, "Apps");
    click(&mut h, "Add Ghostty");
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    click(&mut h, "Board");
    group(&mut h, "Ghostty, on its own", "Notes");
    settled(&mut h);
    assert_ne!(desk.ghostty(), MINE);
    click(&mut h, "Looks");
    click(&mut h, "Put on Look 1");
    settled(&mut h);
    assert_eq!(desk.ghostty(), MINE);
}

#[test]
fn a_look_has_what_waits_and_putting_one_on_drops_what_waits() {
    let (mut desk, mut h) = saved();
    give(&mut h, "Mail", "dracula", "Dracula, light and dark mode");
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    assert!(says(&h, "Mail: Dracula"), "it's saved as it's shown");
    assert_eq!(h.state().changes.pairs.len(), 1, "and it goes on waiting");
    assert!(says(&h, "Look 2 is on now") && !says(&h, "Look 1 is on now"));
    click(&mut h, "Put on Look 1");
    assert!(h.state().changes.pairs.is_empty());
    assert_eq!(desk.shows("Mail"), ["orchid"; 2]);
    click(&mut h, "Undo");
    assert_eq!(h.state().changes.pairs.len(), 1);
    assert_eq!(desk.shows("Mail"), ["dracula"; 2]);
    assert_eq!(desk.wears("Mail"), "orchid");
    click(&mut h, "Reject both changes to Mail");
    click(&mut h, "Put on Look 2");
    assert_eq!(desk.wears("Mail"), "dracula");
}

#[test]
fn looks_are_named_and_deleted_and_stay() {
    let (desk, mut h) = saved();
    click(&mut h, "More for Look 1");
    click(&mut h, "Rename");
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(Event::Text("Weekday".to_owned()));
    h.run();
    // Not while a name is typed.
    undo(&mut h);
    assert_eq!(h.state().now.looks.len(), 1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(Event::Text("Weekday".to_owned()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(says(&h, "Weekday is on now"));
    click(&mut h, "Save this look");
    click(&mut h, "Save this look");
    let names = |h: &Harness<'_, Window>| -> Vec<String> {
        let looks = h.state().now.looks.iter();
        looks.map(|look| look.name.clone()).collect()
    };
    assert_eq!(names(&h), ["Look 2", "Look 1", "Weekday"]);
    click(&mut h, "More for Weekday");
    click(&mut h, "Delete");
    assert!(says(&h, "Deleted Weekday."));
    assert_eq!(names(&h), ["Look 2", "Look 1"]);
    click(&mut h, "Undo");
    assert_eq!(names(&h), ["Look 2", "Look 1", "Weekday"]);
    drop(h);
    let mut h = desk.open(400.0);
    assert_eq!(names(&h), ["Look 2", "Look 1", "Weekday"]);
    click(&mut h, "Looks");
    assert!(says(&h, "Weekday is on now"));
}

#[test]
fn what_an_older_hub_kept_still_opens() {
    let desk = Desk::new(&[]);
    drop(desk.window());
    let file = desk.computer(&[]).config.join("themespace/hub.json");
    let text = fs::read_to_string(&file).unwrap();
    let mut kept: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(kept.as_object_mut().unwrap().remove("looks").is_some());
    fs::write(&file, kept.to_string()).unwrap();
    assert!(desk.window().now.looks.is_empty());
}

#[test]
fn a_theme_changed_since_goes_on_as_it_is_now_and_a_removed_one_as_it_was() {
    let mut desk = Desk::new(&[("Notes", "nord")]);
    let (_, hub, settings) = &mut desk.apps[0];
    let mut rose = settings.find("dracula").unwrap().clone();
    rose.name = "Rose".to_owned();
    rose.id = "rose".to_owned();
    let id = settings.insert(rose, None);
    settings.choose(&id);
    hub.sync(settings).unwrap();
    let mut h = desk.open(1100.0);
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    // Changed in the app, and then taken off it.
    let (_, hub, settings) = &mut desk.apps[0];
    let mut json = serde_json::to_value(&*settings).unwrap();
    json["added"][0]["theme"]["name"] = "Rose at dusk".into();
    *settings = serde_json::from_value(json).unwrap();
    assert_eq!(settings.added()[0].theme.name, "Rose at dusk");
    settings.choose("nord");
    hub.sync(settings).unwrap();
    h.run();
    click(&mut h, "Put on Look 1");
    assert_eq!(desk.wears("Notes"), id);
    assert_eq!(desk.apps[0].2.theme(Appearance::Dark).name, "Rose at dusk");

    // Removed everywhere, it goes on as it was saved.
    let (_, hub, settings) = &mut desk.apps[0];
    settings.choose("nord");
    settings.remove(&id);
    hub.sync(settings).unwrap();
    h.run();
    assert!(h.state().now.settings.added().is_empty());
    click(&mut h, "Put on Look 1");
    assert_eq!(desk.wears("Notes"), id);
    assert_eq!(desk.apps[0].2.theme(Appearance::Dark).name, "Rose");
}

/// `SHOTS=<folder> cargo test -p themespace-cli pictures -- --ignored`
#[test]
#[ignore = "makes pictures to look at"]
fn looks_pictures() {
    let out = PathBuf::from(std::env::var("SHOTS").unwrap());
    let save = |h: &mut Harness<'static, Window>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(out.join(format!("{name}.png"))).unwrap();
    };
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
    ])
    .with_ghostty();
    let mut h = desk.open(1100.0);
    click(&mut h, "Looks");
    save(&mut h, "looks-empty");
    click(&mut h, "Apps");
    click(&mut h, "Add Ghostty");
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    click(&mut h, "Board");
    group(&mut h, "Atlas, on its own", "Ledger");
    group(&mut h, "Notes for GPUI, on its own", "Terminal");
    group(&mut h, "Kettle, on its own", "Notes for GPUI and Terminal");
    group(&mut h, "Fieldnote, on its own", "Paint");
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    click(&mut h, "Board");
    group(&mut h, "Obsidian, on its own", "Fieldnote and Paint");
    group(&mut h, "Sketchbook, on its own", "Marrow Mail");
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    save(&mut h, "looks-saved");
    click(&mut h, "More for Look 3");
    save(&mut h, "looks-menu");
    click(&mut h, "Rename");
    save(&mut h, "looks-naming");
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(Event::Text("Late evenings with the lamp off".to_owned()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    click(&mut h, "Put on Look 2");
    save(&mut h, "looks-put-on");
    click(&mut h, "Board");
    save(&mut h, "looks-board");
    click(&mut h, "Looks");
    click(&mut h, "Dark hub");
    save(&mut h, "looks-light");
    give(
        &mut h,
        "Obsidian",
        "gruvbox",
        "Gruvbox, light and dark mode",
    );
    click(&mut h, "Looks");
    save(&mut h, "looks-light-waiting");
    drop(h);
    let mut h = desk.open_at(vec2(360.0, 700.0));
    click(&mut h, "Looks");
    save(&mut h, "looks-narrow");
}
