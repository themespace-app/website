use super::{
    looks::{give, group},
    *,
};

fn listed(h: &mut Harness<'_, Window>) -> Vec<String> {
    let entries = h.state_mut().history.entries();
    entries.iter().map(|entry| entry.text()).collect()
}

fn worn<const N: usize>(desk: &mut Desk, apps: [&str; N]) -> [String; N] {
    apps.map(|app| desk.wears(app))
}

const THREE: [&str; 3] = ["Mail", "Notes", "Paint"];

/// Mail and Notes are grouped, and then the group is given Matcha.
fn changed() -> (Desk, Harness<'static, Window>) {
    let desk = Desk::new(&[("Mail", "orchid"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    assert!(listed(&mut h).is_empty(), "opening it changes nothing");
    group(&mut h, "Mail, on its own", "Notes");
    let matcha = "Matcha, light and dark mode";
    give(&mut h, "Mail and Notes", "matcha", matcha);
    assert_eq!(listed(&mut h).len(), 1, "what waits isn't listed");
    click(&mut h, "Accept the change to Mail and Notes");
    (desk, h)
}

#[test]
fn going_back_undoes_everything_since_and_undo_takes_it_back() {
    let (mut desk, mut h) = changed();
    let both = [
        "Mail and Notes changed to Matcha",
        "Mail and Notes were grouped",
    ];
    assert_eq!(listed(&mut h), both);
    let before = h.state().board.clone();
    click(&mut h, "History");
    click(&mut h, "Undo to here: Mail and Notes were grouped");
    assert_eq!(worn(&mut desk, THREE), ["orchid", "dracula", "nord"]);
    assert!(h.state().board.groups.is_empty());
    let back = "Undid 2 changes";
    assert_eq!(listed(&mut h), [back, both[0], both[1]]);
    assert!(says(&h, "Changed again since: Mail and Notes were grouped"));

    click(&mut h, "Undo");
    assert_eq!(h.state().board, before);
    assert_eq!(worn(&mut desk, THREE), ["matcha", "matcha", "nord"]);
    assert_eq!(listed(&mut h), both);

    // Going back can be gone back from later, when Undo is gone.
    click(&mut h, "Undo this change: Mail and Notes changed to Matcha");
    assert_eq!(worn(&mut desk, THREE), ["dracula", "dracula", "nord"]);
    drop(h);
    let mut h = desk.open(1100.0);
    click(&mut h, "History");
    click(
        &mut h,
        "Undo this change: Undid “Mail and Notes changed to Matcha”",
    );
    assert_eq!(worn(&mut desk, THREE), ["matcha", "matcha", "nord"]);
    assert_eq!(
        listed(&mut h)[0],
        "Put back “Mail and Notes changed to Matcha”"
    );
}

#[test]
fn undoing_one_keeps_what_came_after() {
    let (mut desk, mut h) = changed();
    desk.choose("Paint", "dracula");
    h.run();
    click(&mut h, "Board");
    give(&mut h, "Paint", "orchid", "Orchid, light and dark mode");
    click(&mut h, "History");
    let theme = "Mail and Notes changed to Matcha";
    let group = "Mail and Notes were grouped";
    let paint = "Paint changed to Dracula";
    let one = |text: &str| format!("Undo this change: {text}");
    let to = |text: &str| format!("Undo to here: {text}");
    // The newest has nothing above it to undo too.
    assert!(says(&h, &one(paint)) && !says(&h, &to(paint)));
    assert!(says(&h, &one(theme)) && says(&h, &to(theme)));
    // The group was given a theme since.
    assert!(says(&h, &format!("Changed again since: {group}")));
    assert!(!says(&h, &one(group)) && says(&h, &to(group)));

    let before = h.state().board.clone();
    click(&mut h, &one(theme));
    assert_eq!(worn(&mut desk, THREE), ["dracula", "dracula", "dracula"]);
    assert_eq!(h.state().board.groups.len(), 1);
    assert_eq!(h.state().changes.pairs.len(), 1, "Paint's still waits");
    assert_eq!(listed(&mut h)[0], format!("Undid “{theme}”"));
    assert!(says(&h, &format!("Changed again since: {theme}")));
    // A change finds its app on the Board.
    click(
        &mut h,
        "Show on the Board: Paint changed to Dracula, was Nord",
    );
    assert!(h.state().page == Page::Board);
    click(&mut h, "History");
    // The group is as it was when it was made, so that can be undone now.
    click(&mut h, &one(group));
    assert_eq!(worn(&mut desk, THREE), ["orchid", "dracula", "dracula"]);
    assert!(h.state().board.groups.is_empty());

    undo(&mut h);
    undo(&mut h);
    assert_eq!(h.state().board, before);
    assert_eq!(listed(&mut h), [paint, theme, group]);
}

#[test]
fn themes_have_a_pill_before_what_is_only_counted() {
    let mut desk = Desk::new(&[
        ("Mail", "nord"),
        ("Notes", "nord"),
        ("Paint", "nord"),
        ("Tasks", "nord"),
        ("Write", "nord"),
    ]);
    let mut h = desk.open(1100.0);
    group(&mut h, "Mail, on its own", "Notes");
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    click(&mut h, "Board");
    click(&mut h, "Group: Mail and Notes");
    click(&mut h, "Split up");
    for app in ["Mail", "Paint", "Tasks", "Write"] {
        desk.choose(app, "dracula");
        h.run();
    }
    click(&mut h, "Looks");
    click(&mut h, "Put on Look 1");
    click(&mut h, "History");
    assert_eq!(listed(&mut h)[0], "Look 1 was put on");
    for app in ["Paint", "Tasks", "Write"] {
        let pill = format!("Show on the Board: {app} changed to Nord, was Dracula");
        assert!(says(&h, &pill), "{app}");
    }
}

#[test]
fn an_app_that_joined_leaves_and_the_group_stays_the_same_one() {
    let (mut desk, mut h) = changed();
    click(&mut h, "Board");
    group(&mut h, "Paint, on its own", "Mail and Notes");
    let kept = h.state().board.groups[0].id.clone();
    let place = h.state().now.places[&kept];
    click(&mut h, "History");
    click(&mut h, "Undo this change: Paint joined Mail and Notes");
    let state = h.state();
    assert_eq!(state.board.groups[0].id, kept);
    assert_eq!(state.now.places[&kept], place);
    assert_eq!(state.board.members(&kept).count(), 2);
    assert_eq!(worn(&mut desk, THREE), ["matcha", "matcha", "nord"]);
}

#[test]
fn undo_only_takes_out_what_it_undid() {
    let (_desk, mut h) = changed();
    let both = listed(&mut h);
    click(&mut h, "Board");
    click(&mut h, "Tidy up");
    click(&mut h, "Paint, on its own");
    click(&mut h, "Move right");
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    assert_eq!(listed(&mut h), both, "none of these change an app");
    while !h.state().undo.last().unwrap().listed {
        undo(&mut h);
        assert_eq!(listed(&mut h), both);
    }
    undo(&mut h);
    assert_eq!(listed(&mut h), both[1..]);
    undo(&mut h);
    assert!(listed(&mut h).is_empty());
}

#[test]
fn what_apps_do_is_listed_also_while_the_hub_is_closed() {
    let (mut desk, mut h) = changed();
    worn(&mut desk, THREE);
    desk.choose("Paint", "dracula");
    h.run();
    click(&mut h, "History");
    assert_eq!(listed(&mut h)[0], "Paint changed to Dracula");
    assert!(says(&h, "Paint changed to Dracula. Just now, in an app"));
    drop(h);
    desk.choose("Paint", "orchid");
    desk.choose("Mail", "nord");
    let mut h = desk.open(1100.0);
    click(&mut h, "History");
    assert_eq!(listed(&mut h).len(), 4);
    assert!(says(&h, "Found just now, the hub was closed"));
    let said = listed(&mut h)[0].clone();
    assert!(
        said.contains("Mail and Notes changed to Nord") && said.contains("Paint changed to Orchid")
    );
    click(&mut h, &format!("Undo this change: {said}"));
    assert_eq!(worn(&mut desk, THREE), ["matcha", "matcha", "dracula"]);
    drop(h);
    let mut h = desk.open(1100.0);
    assert_eq!(listed(&mut h).len(), 5, "nothing happened while closed");
}

#[test]
fn going_back_adds_and_takes_off_no_app_and_drops_what_waits() {
    let mut desk = Desk::new(&[("Mail", "orchid"), ("Notes", "nord")]).with_ghostty();
    let mut h = desk.open(1100.0);
    give(&mut h, "Mail", "dracula", "Dracula, light and dark mode");
    click(&mut h, "Accept the change to Mail");
    click(&mut h, "Apps");
    click(&mut h, "Add Ghostty");
    click(&mut h, "Board");
    group(&mut h, "Ghostty, on its own", "Notes");
    settled(&mut h);
    let on = desk.ghostty();
    assert_ne!(on, MINE);
    give(&mut h, "Mail", "matcha", "Matcha, light and dark mode");
    click(&mut h, "History");
    let said = [
        "Ghostty and Notes were grouped",
        "Ghostty was added to the Board",
        "Mail changed to Dracula",
    ];
    assert_eq!(listed(&mut h), said);
    let added = "Ghostty was added to the Board";
    assert!(says(&h, &format!("Undo in Apps: {added}")));
    assert!(says(&h, &format!("Undo to here: {added}")));
    click(&mut h, "Undo to here: Mail changed to Dracula");
    settled(&mut h);
    assert!(h.state().changes.pairs.is_empty());
    assert_eq!(worn(&mut desk, ["Mail", "Notes"]), ["orchid", "nord"]);
    assert!(h.state().board.groups.is_empty());
    // It came since, so it keeps what it wears.
    assert_eq!(desk.ghostty(), on);
    click(&mut h, "Undo");
    assert_eq!(h.state().changes.pairs.len(), 1);
    click(&mut h, "Reject the change to Mail");

    click(&mut h, "Apps");
    click(&mut h, "Details on Ghostty");
    click(&mut h, "Take off the hub: Ghostty");
    settled(&mut h);
    click(&mut h, "History");
    assert!(listed(&mut h)[0].starts_with("Ghostty was taken off the hub"));
    let file = desk.ghostty();
    assert_eq!(file, MINE);
    click(&mut h, "Undo this change: Mail changed to Dracula");
    settled(&mut h);
    assert_eq!(desk.ghostty(), MINE);
    assert!(h.state().board.app("ghostty").is_none());
}

#[test]
fn what_waits_does_not_count_as_put_back() {
    let mut desk = Desk::new(&[("Mail", "orchid")]);
    let mut h = desk.open(1100.0);
    give(&mut h, "Mail", "dracula", "Dracula, light and dark mode");
    click(&mut h, "Accept the change to Mail");
    // Back to what it was, but only waiting.
    search(&mut h, "orchid");
    click(&mut h, "Orchid, light and dark mode");
    assert_eq!(desk.shows("Mail"), ["orchid"; 2]);
    click(&mut h, "History");
    click(&mut h, "Undo this change: Mail changed to Dracula");
    assert_eq!(desk.wears("Mail"), "orchid");
    assert!(h.state().changes.pairs.is_empty());
}

#[test]
fn a_name_with_a_dot_is_said_whole() {
    let (_desk, mut h) = changed();
    click(&mut h, "Board");
    click(&mut h, "Group: Mail and Notes");
    click(&mut h, "Rename");
    h.event(Event::Text("St. Elmo".to_owned()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    click(&mut h, "History");
    click(
        &mut h,
        "Undo this change: Mail and Notes were renamed St. Elmo",
    );
    assert_eq!(
        listed(&mut h)[0],
        "Undid “Mail and Notes were renamed St. Elmo”"
    );
}

#[test]
fn it_says_what_happened_to_a_group() {
    let (desk, mut h) = changed();
    click(&mut h, "Board");
    group(&mut h, "Paint, on its own", "Mail and Notes");
    assert_eq!(listed(&mut h)[0], "Paint joined Mail and Notes");
    click(&mut h, "Group: Mail, Notes and 1 more");
    click(&mut h, "Rename");
    h.event(Event::Text("Desk".to_owned()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(
        listed(&mut h)[0],
        "Mail, Notes and 1 more were renamed Desk"
    );
    click(&mut h, "Paint, in Desk");
    click(&mut h, "Take out of its group");
    assert_eq!(listed(&mut h)[0], "Paint left Desk");
    click(&mut h, "Group: Desk");
    click(&mut h, "Split up");
    assert_eq!(listed(&mut h)[0], "Desk was split up");
    click(&mut h, "History");
    click(&mut h, "Undo to here: Paint left Desk");
    let board = &h.state().board;
    assert_eq!(board.groups.len(), 1);
    assert_eq!(board.members(&board.groups[0].id).count(), 3);
    assert_eq!(board.groups[0].name, "Desk");
    drop(desk);
}

#[test]
fn it_keeps_the_last_fifty_and_starts_over_when_damaged() {
    let mut desk = Desk::new(&[("Mail", "orchid")]);
    let mut h = desk.open(1100.0);
    for i in 0..53 {
        desk.choose("Mail", ["nord", "dracula"][i % 2]);
        h.run();
    }
    assert_eq!(listed(&mut h).len(), 50);
    assert_eq!(listed(&mut h)[0], "Mail changed to Nord");
    drop(h);
    let mut h = desk.open(1100.0);
    assert_eq!(listed(&mut h).len(), 50);
    drop(h);
    let file = desk.computer(&[]).state.join("themespace/hub-history.json");
    fs::write(&file, "{").unwrap();
    let mut h = desk.open(1100.0);
    assert!(listed(&mut h).is_empty());
    let aside = file.with_extension("damaged.json");
    assert_eq!(fs::read_to_string(aside).unwrap(), "{");
    desk.choose("Mail", "matcha");
    h.run();
    assert_eq!(listed(&mut h), ["Mail changed to Matcha"]);
}

/// `SHOTS=<folder> cargo test -p themespace-cli pictures -- --ignored`
#[test]
#[ignore = "makes pictures to look at"]
fn history_pictures() {
    let out = PathBuf::from(std::env::var("SHOTS").unwrap());
    let save = |h: &mut Harness<'static, Window>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(out.join(format!("{name}.png"))).unwrap();
    };
    let aged = |h: &mut Harness<'static, Window>| {
        let ages = [20, 400, 5000, 90_000, 200_000, 300_000, 900_000];
        for (entry, age) in h.state_mut().history.entries().iter_mut().zip(ages) {
            entry.at = jiff::Timestamp::now().as_second() - age;
        }
    };
    let mut desk = Desk::new(&[
        ("Fieldnote", "gruvbox"),
        ("Marrow Mail", "orchid"),
        ("Notes for GPUI", "dracula"),
        ("Paint", "tideline"),
        ("Terminal", "nord"),
    ])
    .with_ghostty();
    let mut h = desk.open(1100.0);
    click(&mut h, "History");
    save(&mut h, "history-empty");
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    click(&mut h, "Apps");
    click(&mut h, "Add Ghostty");
    click(&mut h, "Board");
    group(&mut h, "Ghostty, on its own", "Terminal");
    group(&mut h, "Fieldnote, on its own", "Paint");
    drop(h);
    desk.choose("Marrow Mail", "matcha");
    desk.choose("Notes for GPUI", "papertrail");
    desk.choose("Paint", "afterglow");
    let mut h = desk.open(1100.0);
    desk.choose("Terminal", "gruvbox");
    h.run();
    click(&mut h, "Looks");
    click(&mut h, "Put on Look 1");
    aged(&mut h);
    click(&mut h, "History");
    save(&mut h, "history");
    let last = listed(&mut h)[2].clone();
    click(&mut h, &format!("Undo to here: {last}"));
    save(&mut h, "history-back");
    click(&mut h, "Dark hub");
    save(&mut h, "history-light");
    drop(h);
    let mut h = desk.open_at(vec2(360.0, 420.0));
    click(&mut h, "History");
    save(&mut h, "history-smallest");
    drop(h);
    let mut h = desk.open_at(vec2(400.0, 750.0));
    click(&mut h, "History");
    save(&mut h, "history-narrow");
}
