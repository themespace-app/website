use super::{
    looks::{give, group},
    *,
};

fn listed(h: &mut Harness<'_, Window>) -> Vec<String> {
    let entries = h.state_mut().history.entries();
    entries.iter().map(|entry| entry.text()).collect()
}

fn redo(h: &mut Harness<'_, Window>) {
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    h.run();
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
    click(&mut h, "Accept both changes to Mail and Notes");
    (desk, h)
}

/// One of each kind of change.
fn every_kind() -> (Desk, Harness<'static, Window>) {
    let apps = [("Mail", "orchid"), ("Notes", "dracula"), ("Paint", "nord")];
    let mut desk = Desk::new(&apps).with_ghostty();
    let mut h = desk.open(1100.0);
    group(&mut h, "Mail, on its own", "Notes");
    desk.choose("Notes", "matcha");
    h.run();
    group(&mut h, "Paint, on its own", "Mail and Notes");
    click(&mut h, "Group: Mail, Notes and 1 more");
    click(&mut h, "Rename");
    h.event(Event::Text("Desk".to_owned()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    click(&mut h, "Paint, in Desk");
    click(&mut h, "Take out of its group");
    click(&mut h, "Group: Desk");
    click(&mut h, "Split up");
    click(&mut h, "Apps");
    click(&mut h, "Add Ghostty");
    click(&mut h, "Details on Ghostty");
    click(&mut h, "Take off the hub: Ghostty");
    (desk, h)
}

#[test]
fn undoing_moves_down_the_list_and_redoing_moves_up() {
    let (mut desk, mut h) = changed();
    let theme = "Mail and Notes changed to Matcha";
    let group = "Mail and Notes were grouped";
    let old = ["orchid", "dracula", "nord"];
    let grouped = ["dracula", "dracula", "nord"];
    let new = ["matcha", "matcha", "nord"];
    let before = h.state().board.clone();
    click(&mut h, "History");
    assert!(says(&h, &format!("You are here: {theme}")));
    assert!(!says(&h, "Redo"));

    click(&mut h, &format!("Undo this change: {theme}"));
    assert_eq!(worn(&mut desk, THREE), grouped);
    assert_eq!(listed(&mut h), [theme, group], "nothing is added");
    assert!(says(&h, &format!("Undone: {theme}")));
    assert!(says(&h, &format!("You are here: {group}")));
    click(&mut h, &format!("Undo this change: {group}"));
    assert_eq!(worn(&mut desk, THREE), old);
    assert!(says(&h, "You are here: Start"));
    assert!(says(&h, &format!("Nothing below it to redo: {group}")));
    assert!(says(&h, &format!("Redo the one below it first: {theme}")));

    // It's all there after opening it again.
    drop(h);
    let mut h = desk.open(1100.0);
    click(&mut h, "History");
    assert_eq!(listed(&mut h), [theme, group]);
    click(&mut h, &format!("Redo this change: {group}"));
    assert_eq!(worn(&mut desk, THREE), grouped);
    click(&mut h, &format!("Undo this change: {group}"));
    click(&mut h, &format!("Redo to here: {theme}"));
    assert_eq!(worn(&mut desk, THREE), new);
    assert_eq!(h.state().board.groups[0].name, before.groups[0].name);
    click(&mut h, &format!("Undo to here: {group}"));
    assert_eq!(worn(&mut desk, THREE), old);
    assert_eq!(h.state().history.undone(), 2);

    // Something new takes the place of what was undone.
    desk.choose("Paint", "dracula");
    h.run();
    assert_eq!(listed(&mut h), ["Paint changed to Dracula"]);
    assert_eq!(h.state().history.undone(), 0);
}

#[test]
fn the_keys_move_along_the_same_list() {
    let (mut desk, mut h) = changed();
    let both = listed(&mut h);
    let undone = |h: &Harness<'_, Window>| h.state().history.undone();
    redo(&mut h);
    assert_eq!(undone(&h), 0, "there's nothing to redo");
    undo(&mut h);
    assert_eq!(undone(&h), 1);
    assert_eq!(worn(&mut desk, THREE), ["dracula", "dracula", "nord"]);
    redo(&mut h);
    assert_eq!(undone(&h), 0);
    assert_eq!(worn(&mut desk, THREE), ["matcha", "matcha", "nord"]);

    // After a button, the keys go on from there.
    click(&mut h, "History");
    click(&mut h, "Undo this change: Mail and Notes changed to Matcha");
    undo(&mut h);
    assert_eq!(undone(&h), 2);
    assert_eq!(worn(&mut desk, THREE), ["orchid", "dracula", "nord"]);
    undo(&mut h);
    assert_eq!(undone(&h), 2);
    // Both at once is one step, that a button can go back halfway.
    click(&mut h, "Redo to here: Mail and Notes changed to Matcha");
    click(&mut h, "Undo this change: Mail and Notes changed to Matcha");
    undo(&mut h);
    assert_eq!(undone(&h), 2);
    assert_eq!(worn(&mut desk, THREE), ["orchid", "dracula", "nord"]);
    assert_eq!(listed(&mut h), both);
}

#[test]
fn undoing_one_keeps_what_came_after() {
    let (mut desk, mut h) = changed();
    click(&mut h, "Board");
    give(&mut h, "Paint", "dracula", "Dracula, light and dark mode");
    click(&mut h, "Accept both changes to Paint");
    search(&mut h, "orchid");
    click(&mut h, "Orchid, light and dark mode");
    click(&mut h, "History");
    let theme = "Mail and Notes changed to Matcha";
    let group = "Mail and Notes were grouped";
    let paint = "Paint changed to Dracula";
    let all = [paint, theme, group];
    let one = |text: &str| format!("Undo this change: {text}");
    let again = |text: &str| format!("Redo this change: {text}");
    let to = |text: &str| format!("Undo to here: {text}");
    // The one it's at has nothing above it to undo too.
    assert!(says(&h, &one(paint)) && !says(&h, &to(paint)));
    let none = format!("Nothing above it to undo: {paint}");
    click(&mut h, &none);
    assert_eq!(h.state().history.undone(), 0, "a gray one does nothing");
    assert!(says(&h, &one(theme)) && says(&h, &to(theme)));
    // The group was given a theme since.
    assert!(says(&h, &format!("Changed again since: {group}")));
    assert!(!says(&h, &one(group)) && says(&h, &to(group)));

    let before = h.state().board.clone();
    click(&mut h, &one(theme));
    assert_eq!(worn(&mut desk, THREE), ["dracula", "dracula", "dracula"]);
    assert_eq!(h.state().board.groups.len(), 1);
    assert_eq!(h.state().changes.pairs.len(), 1, "Paint's still waits");
    assert_eq!(listed(&mut h), all);
    assert!(says(&h, &format!("You are here: {paint}")));
    assert!(says(&h, &format!("Undone: {theme}")));
    // The group is as it was when it was made, so that can be undone now. The theme
    // was for the group, so it can't come back before that does.
    click(&mut h, &one(group));
    assert_eq!(worn(&mut desk, THREE), ["orchid", "dracula", "dracula"]);
    assert!(h.state().board.groups.is_empty());
    assert!(says(&h, &format!("Changed again since: {theme}")));

    // Undoing what's left goes to the start, over both of those.
    click(&mut h, &one(paint));
    assert_eq!(worn(&mut desk, THREE), ["orchid", "dracula", "nord"]);
    assert!(says(&h, "You are here: Start"));
    redo(&mut h);
    assert_eq!(worn(&mut desk, THREE), ["orchid", "dracula", "dracula"]);
    assert!(says(&h, &format!("You are here: {paint}")));

    // They're still there after opening it again.
    drop(h);
    let mut h = desk.open(1100.0);
    click(&mut h, "History");
    click(&mut h, &again(group));
    click(&mut h, &again(theme));
    assert_eq!(worn(&mut desk, THREE), ["matcha", "matcha", "dracula"]);
    // The keys undo those as they were done.
    undo(&mut h);
    undo(&mut h);
    assert_eq!(worn(&mut desk, THREE), ["orchid", "dracula", "dracula"]);
    assert!(says(&h, &format!("Undone: {theme}")) && says(&h, &format!("Undone: {group}")));
    click(&mut h, &again(group));
    click(&mut h, &again(theme));
    let shape = |board: &Board| {
        let apps = board.apps.iter();
        apps.map(|app| (app.name.clone(), app.wears.clone(), app.group.is_some()))
            .collect::<Vec<_>>()
    };
    assert_eq!(shape(&h.state().board), shape(&before));
    // A change finds its app on the Board.
    click(
        &mut h,
        "Show on the Board: Paint changed to Dracula, was Nord",
    );
    assert!(h.state().page == Page::Board);
}

#[test]
fn one_undone_by_itself_stays_undone_when_going_past_it() {
    let mut desk = Desk::new(&[("Mail", "nord"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    for (app, theme) in [
        ("Mail", "dracula"),
        ("Paint", "matcha"),
        ("Paint", "orchid"),
    ] {
        desk.choose(app, theme);
        h.run();
    }
    click(&mut h, "History");
    click(&mut h, "Undo this change: Mail changed to Dracula");
    let two = ["Mail", "Paint"];
    assert_eq!(worn(&mut desk, two), ["nord", "orchid"]);
    click(&mut h, "Undo this change: Paint changed to Orchid");
    assert_eq!(worn(&mut desk, two), ["nord", "matcha"]);
    // One that a faded one follows on can't go without it.
    desk.choose("Mail", "matcha");
    h.run();
    desk.choose("Paint", "nord");
    h.run();
    click(&mut h, "Undo to here: Mail changed to Matcha");
    assert!(says(&h, "Changed again since: Mail changed to Dracula"));
    assert_eq!(listed(&mut h).len(), 4);
    click(&mut h, "Redo this change: Mail changed to Matcha");
    click(&mut h, "Undo this change: Mail changed to Matcha");
    assert_eq!(worn(&mut desk, two), ["nord", "matcha"]);
}

#[test]
fn one_undone_by_itself_comes_back_by_itself() {
    let mut desk = Desk::new(&[("Mail", "nord"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    for (app, theme) in [
        ("Mail", "dracula"),
        ("Paint", "matcha"),
        ("Paint", "orchid"),
    ] {
        desk.choose(app, theme);
        h.run();
    }
    let two = ["Mail", "Paint"];
    click(&mut h, "History");
    click(&mut h, "Undo this change: Mail changed to Dracula");
    click(&mut h, "Undo this change: Paint changed to Orchid");
    click(&mut h, "Redo this change: Mail changed to Dracula");
    assert_eq!(worn(&mut desk, two), ["dracula", "matcha"]);
    click(&mut h, "Redo this change: Paint changed to Orchid");
    assert_eq!(worn(&mut desk, two), ["dracula", "orchid"]);
}

#[test]
fn themes_are_shown_before_what_is_only_counted() {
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
        let line = format!("Show on the Board: {app} changed to Nord, was Dracula");
        assert!(says(&h, &line), "{app}");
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
fn undo_only_moves_for_what_is_listed() {
    let (_desk, mut h) = changed();
    let both = listed(&mut h);
    click(&mut h, "Board");
    click(&mut h, "Tidy up");
    h.get_by_label("Paint, on its own").focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    assert_eq!(listed(&mut h), both, "none of these change an app");
    for undone in [0, 0, 0, 1, 2] {
        undo(&mut h);
        assert_eq!(h.state().history.undone(), undone);
    }
    assert_eq!(listed(&mut h), both);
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
    assert!(says(&h, "While the hub was closed"));
    let said = listed(&mut h)[0].clone();
    assert!(
        said.contains("Mail and Notes changed to Nord") && said.contains("Paint changed to Orchid")
    );
    click(&mut h, &format!("Undo this change: {said}"));
    assert_eq!(worn(&mut desk, THREE), ["matcha", "matcha", "dracula"]);
    drop(h);
    let mut h = desk.open(1100.0);
    assert_eq!(listed(&mut h).len(), 4, "nothing happened while closed");
    assert_eq!(h.state().history.undone(), 1);
}

#[test]
fn what_the_hub_added_goes_and_comes_back_and_what_waits_stays() {
    let mut desk = Desk::new(&[("Mail", "orchid"), ("Notes", "nord")]).with_ghostty();
    let mut h = desk.open(1100.0);
    give(&mut h, "Mail", "dracula", "Dracula, light and dark mode");
    click(&mut h, "Accept both changes to Mail");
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
    assert!(says(&h, &format!("Undo to here: {added}")));
    click(&mut h, "Undo to here: Mail changed to Dracula");
    settled(&mut h);
    assert_eq!(h.state().changes.pairs.len(), 1);
    assert_eq!(worn(&mut desk, ["Mail", "Notes"]), ["orchid", "nord"]);
    assert_eq!(desk.shows("Mail"), ["matcha"; 2]);
    assert!(h.state().board.groups.is_empty());
    assert!(h.state().board.app("ghostty").is_none());
    assert_eq!(desk.ghostty(), MINE);
    click(&mut h, &format!("Redo to here: {}", said[0]));
    settled(&mut h);
    assert_eq!(desk.ghostty(), on);
    assert_eq!(h.state().board.groups.len(), 1);
    assert_eq!(worn(&mut desk, ["Mail", "Notes"]), ["dracula", "nord"]);
    click(&mut h, "Reject both changes to Mail");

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
    let taken = listed(&mut h)[0].clone();
    click(&mut h, &format!("Undo this change: {taken}"));
    settled(&mut h);
    assert_eq!(desk.ghostty(), on);
}

#[test]
fn what_waits_does_not_count_as_put_back() {
    let mut desk = Desk::new(&[("Mail", "orchid")]);
    let mut h = desk.open(1100.0);
    give(&mut h, "Mail", "dracula", "Dracula, light and dark mode");
    click(&mut h, "Accept both changes to Mail");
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
    assert_eq!(listed(&mut h)[0], "Mail and Notes were renamed St. Elmo");
    assert_eq!(h.state().history.undone(), 1);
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
fn each_kind_of_change_has_its_icon() {
    use crate::window::look::Sign::*;
    let (_desk, h) = every_kind();
    let expected = [Remove, Add, Split, Out, Rename, In, Theme, Group];
    assert_eq!(h.state().history.signs(), expected.map(|sign| vec![sign]));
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
    let one = "Ghostty and Terminal changed to Gruvbox";
    assert!(says(&h, &format!("Changed again since: {one}")));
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
    drop(h);
    let (_desk, mut h) = every_kind();
    click(&mut h, "History");
    save(&mut h, "history-kinds");
    click(&mut h, "Dark hub");
    save(&mut h, "history-kinds-light");
}

/// Every other moment of going down two steps, for `history_pictures` by eye.
#[test]
#[ignore = "makes pictures to look at"]
fn history_moving_pictures() {
    let out = PathBuf::from(std::env::var("SHOTS").unwrap());
    let mut desk = Desk::new(&[("Mail", "orchid"), ("Notes", "dracula"), ("Paint", "nord")]);
    let mut h = desk.open(1100.0);
    group(&mut h, "Hub, on its own", "Mail");
    for (app, theme) in [("Notes", "nord"), ("Mail", "matcha"), ("Paint", "gruvbox")] {
        desk.choose(app, theme);
        h.run();
    }
    click(&mut h, "History");
    let moment = |h: &mut Harness<'static, Window>, i: usize| {
        let time = h.ctx.input(|i| i.time) + 1.0 / 30.0;
        h.input_mut().time = Some(time);
        h.step();
        let picture = h.render().unwrap();
        picture.save(out.join(format!("moving-{i}.png"))).unwrap();
    };
    moment(&mut h, 0);
    h.get_by_label("Undo to here: Hub and Mail changed to Matcha")
        .click();
    for i in 1..11 {
        moment(&mut h, i);
    }
}
