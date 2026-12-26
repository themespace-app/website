//! Clicks everything there is, and does things in any order.
use std::cell::Cell;

use eframe::egui::accesskit::Toggled;
use egui_kittest::kittest::NodeT as _;

use super::{looks::group, *};
use crate::window::history::same_board;

thread_local! {
    static BROWSED: Cell<usize> = const { Cell::new(0) };
}

/// With groups, a look, something that waits, and a history that was gone back in.
fn full(size: egui::Vec2, desk: &mut Desk) -> Harness<'static, Window> {
    let mut h = desk.open(1100.0);
    click(&mut h, "Apps");
    click(&mut h, "Add Ghostty");
    click(&mut h, "Board");
    group(&mut h, "Mail, on its own", "Notes");
    click(&mut h, "Looks");
    click(&mut h, "Save this look");
    for (app, theme) in [("Paint", "matcha"), ("Read", "orchid"), ("Tasks", "nord")] {
        desk.choose(app, theme);
        h.run();
    }
    undo_to(&mut h, 0);
    drop(h);
    let mut h = desk.open_at(size);
    h.state_mut().account.browse = |_| BROWSED.set(BROWSED.get() + 1);
    let paint = h.state().board.apps.iter().find(|app| app.name == "Paint");
    let id = paint.unwrap().program.clone();
    let theme = Box::new(Theme::all()[6].clone());
    let ctx = h.ctx.clone();
    let put_on = Act::PutOn {
        id,
        theme,
        mode: None,
    };
    h.state_mut().act(&ctx, put_on);
    h.run();
    h
}

fn undo_to(h: &mut Harness<'_, Window>, i: usize) {
    let ctx = h.ctx.clone();
    h.state_mut().act(&ctx, Act::UndoTo(i));
    h.run();
}

/// Everything that can be told apart, but not what's only there while it's pointed at.
fn told(h: &mut Harness<'_, Window>) -> String {
    h.event(Event::PointerMoved(pos2(1.0, 1.0)));
    h.run();
    let mut all = format!("{:?} ", h.state().changes.pairs.len());
    all += &serde_json::to_string(&h.state().now).unwrap();
    for node in h.root().children_recursive() {
        let node = node.accesskit_node();
        all += &format!(
            "\n{:?} {:?} {:?} {:?} {:?}",
            node.role(),
            node.label(),
            node.value(),
            node.toggled(),
            node.is_selected()
        );
    }
    all
}

/// The buttons that can be seen.
fn buttons(h: &Harness<'_, Window>) -> Vec<String> {
    let seen = h.ctx.content_rect();
    let nodes = h.root().children_recursive();
    let nodes = nodes.filter(|node| {
        let whole = node;
        let node = node.accesskit_node();
        let is_one = matches!(
            node.role(),
            Role::Button | Role::Tab | Role::Switch | Role::RadioButton
        );
        // The one that's chosen has nothing to do.
        let is_on = node.is_selected() == Some(true) || node.toggled() == Some(Toggled::True);
        is_one
            && !(is_on && node.role() != Role::Switch)
            && !node.is_disabled()
            && seen.contains(whole.rect().center())
    });
    nodes.filter_map(|n| n.accesskit_node().label()).collect()
}

/// Clicks each button there is but these, starting over every time. Which did nothing.
fn click_all(
    open: &dyn Fn() -> (Desk, Harness<'static, Window>),
    but: &[String],
) -> (usize, Vec<String>) {
    let (desk, h) = open();
    let mut all = buttons(&h);
    all.retain(|label| !but.contains(label));
    drop((h, desk));
    let mut nothing = Vec::new();
    for (i, label) in all.iter().enumerate() {
        // These open a window of the system.
        if ["Export your themes", "Import themes"].contains(&&**label) {
            continue;
        }
        let nth = all[..i].iter().filter(|other| *other == label).count();
        let (desk, mut h) = open();
        let before = (told(&mut h), BROWSED.get());
        let node = h.get_all_by_label(label).nth(nth);
        let node = node.unwrap_or_else(|| panic!("{label} is gone"));
        // What the bar or a menu is over can be scrolled out from under it.
        let layer = |at| h.ctx.layer_id_at(at).map(|layer| layer.order);
        let over = layer(node.rect().center());
        match over == Some(egui::Order::Background) {
            true => node.click(),
            false => node.click_accesskit(),
        }
        h.run();
        let copied = copied(&h).is_some();
        let after = (told(&mut h), BROWSED.get());
        assert_eq!(h.state().problem, None, "{label}");
        if before == after && !copied {
            nothing.push(label.clone());
        }
        drop((h, desk));
    }
    (all.len(), nothing)
}

const FIVE: [(&str, &str); 5] = [
    ("Mail", "nord"),
    ("Notes", "dracula"),
    ("Paint", "gruvbox"),
    ("Read", "nord"),
    ("Tasks", "orchid"),
];

/// After these clicks, in a wide window and a narrow one.
fn every_button(steps: &[&str]) {
    for size in [vec2(1100.0, 750.0), vec2(400.0, 750.0)] {
        let open = |steps: &[&str]| {
            let mut desk = Desk::new(&FIVE).with_ghostty();
            let mut h = full(size, &mut desk);
            for step in steps {
                if let Some(text) = step.strip_prefix("Search ") {
                    search(&mut h, text);
                    continue;
                }
                h.get_all_by_label(step).next().unwrap().click_accesskit();
                h.run();
            }
            (desk, h)
        };
        // The sidebar and the bar are on every page, so they're clicked on one.
        let everywhere = match steps {
            ["Board"] => Vec::new(),
            _ => {
                let of = |page| buttons(&open(&[page]).1);
                let (looks, settings) = (of("Looks"), of("Settings"));
                let both = looks.into_iter().filter(|one| settings.contains(one));
                both.collect()
            }
        };
        let (count, nothing) = click_all(&|| open(steps), &everywhere);
        println!("{steps:?} {}: {count} buttons", size.x);
        assert!(count > 1 && nothing.is_empty(), "{steps:?}: {nothing:?}");
    }
}

/// `cargo test -p themespace-cli every_button -- --ignored`
macro_rules! every_button {
    ($($name:ident: $($steps:expr),+;)+) => {$(
        #[test]
        #[ignore = "takes a minute"]
        fn $name() {
            $(every_button(&$steps);)+
        }
    )+};
}

const FIND: &str = "Search gruvbox";
const ONE: &str = "Open Gruvbox, light and dark mode";

every_button! {
    every_button_on_the_board: ["Board"];
    every_button_for_an_app: ["Board", "Paint, on its own"], ["Board", "Mail, in Mail and Notes"];
    every_button_for_a_group: ["Board", "Group: Mail and Notes"];
    every_button_for_ghostty: ["Board", "Ghostty, on its own"];
    every_button_in_themes: ["Themes"];
    every_button_to_set_themes: ["Themes", "Set for a group"];
    every_button_on_a_theme: ["Themes", FIND, ONE], ["Themes", FIND, ONE, "Put on"];
    every_button_on_a_previewed_theme: ["Themes", FIND, ONE, "Code"], ["Themes", FIND, ONE, "Preview"];
    every_button_in_apps: ["Apps"], ["Apps", "Details on Ghostty"];
    every_button_in_looks: ["Looks"], ["Looks", "More for Look 1"];
    every_button_in_history: ["History"];
    every_button_in_settings: ["Settings"];
    every_button_signed_out: ["Account"];
}

/// Numbers that are the same every time.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }
}

fn anything(seed: u64, steps: usize) {
    let mut dice = Dice(seed * 7919 + 1);
    let mut desk = Desk::new(&FIVE).with_ghostty();
    let mut h = desk.open(1100.0);
    let ctx = h.ctx.clone();
    let ids = ["nord", "dracula", "gruvbox", "orchid", "matcha", "tideline"];
    let theme = |id: &str| Box::new(Theme::all().iter().find(|t| t.id == id).unwrap().clone());
    let mut did = Vec::new();
    for _ in 0..steps {
        let state = h.state();
        let pieces: Vec<_> = state.items().into_iter().map(|(id, _)| id).collect();
        let apps: Vec<_> = state.board.apps.iter().map(|a| a.program.clone()).collect();
        let groups: Vec<_> = state.board.groups.iter().map(|g| g.id.clone()).collect();
        let (rows, undone) = (state.history.count(), state.history.undone());
        let piece = pieces[dice.below(pieces.len())].clone();
        let app = apps[dice.below(apps.len())].clone();
        let other = apps[dice.below(apps.len())].clone();
        let mode = [None, Some(Appearance::Light), Some(Appearance::Dark)][dice.below(3)];
        let before = state.pieces();
        let act = match dice.below(20) {
            0..=2 => Act::PutOn {
                id: piece,
                theme: theme(ids[dice.below(6)]),
                mode,
            },
            3 | 4 => Act::Accept(state.changes.pairs.keys().cloned().collect(), mode),
            5 => Act::Reject(state.changes.pairs.keys().cloned().collect(), mode),
            6 | 7 if state.item_of(&app) != state.item_of(&other) => {
                Act::Group { app, with: other }
            }
            8 if state.board.app(&app).unwrap().group.is_some() => Act::Out { app, at: None },
            9 if !groups.is_empty() => Act::Split(groups[dice.below(groups.len())].clone()),
            10 if !groups.is_empty() => Act::Name(
                groups[dice.below(groups.len())].clone(),
                ["", "Desk", "Home"][dice.below(3)].to_owned(),
            ),
            11 => match state.board.app("ghostty") {
                Some(_) => Act::Remove("ghostty".to_owned()),
                None => Act::Add("ghostty"),
            },
            12 if state.now.looks.is_empty() || dice.below(4) == 0 => Act::SaveLook,
            12 => Act::PutOnLook(dice.below(state.now.looks.len())),
            13 | 14 if rows > undone => Act::UndoTo(undone + dice.below(rows - undone)),
            15 if undone > 0 => Act::RedoTo(dice.below(undone)),
            16 if rows > undone + 1 => Act::Flip(undone + 1 + dice.below(rows - undone - 1)),
            17 => Act::Undo,
            18 => Act::Redo,
            _ => {
                let (name, theme) = (FIVE[dice.below(5)].0, ids[dice.below(6)]);
                did.push(format!("{name} chose {theme}"));
                desk.choose(name, theme);
                h.state_mut().hear();
                check_all(&h, &did);
                continue;
            }
        };
        let is_undo = matches!(act, Act::Undo);
        let waits = !state.changes.steps.is_empty();
        did.push(format!("{}", name_of(&act)));
        h.state_mut().act(&ctx, act);
        check_all(&h, &did);
        // What was undone can be redone.
        if is_undo && !waits && h.state().history.undone() > undone {
            let after = h.state().pieces();
            let moved = h.state().history.undone() - undone;
            while h.state().history.undone() > undone {
                h.state_mut().act(&ctx, Act::Redo);
            }
            assert!(same_board(&h.state().pieces(), &before), "redo {did:#?}");
            while h.state().history.undone() < undone + moved {
                h.state_mut().act(&ctx, Act::Undo);
            }
            assert!(same_board(&h.state().pieces(), &after), "undo {did:#?}");
            check_all(&h, &did);
        }
    }
    // All the way down and up again.
    let (rows, undone) = (h.state().history.count(), h.state().history.undone());
    if rows > undone {
        let before = h.state().pieces();
        h.state_mut().act(&ctx, Act::UndoTo(rows - 1));
        check_all(&h, &did);
        assert_eq!(h.state().history.undone(), rows);
        while h.state().history.undone() > undone {
            let was = h.state().history.undone();
            h.state_mut().act(&ctx, Act::Redo);
            check_all(&h, &did);
            assert!(h.state().history.undone() < was, "stuck {did:#?}");
        }
        assert!(same_board(&h.state().pieces(), &before), "{did:#?}");
    }
    h.run();
}

fn name_of(act: &Act) -> String {
    match act {
        Act::PutOn { id, theme, mode } => format!("put {} on {id} {mode:?}", theme.id),
        Act::Accept(ids, mode) => format!("accept {ids:?} {mode:?}"),
        Act::Reject(ids, mode) => format!("reject {ids:?} {mode:?}"),
        Act::Group { app, with } => format!("group {app} with {with}"),
        Act::Out { app, .. } => format!("out {app}"),
        Act::Split(id) => format!("split {id}"),
        Act::Name(id, name) => format!("name {id} {name}"),
        Act::Remove(app) => format!("remove {app}"),
        Act::Add(app) => format!("add {app}"),
        Act::SaveLook => "save look".to_owned(),
        Act::PutOnLook(i) => format!("put on look {i}"),
        Act::UndoTo(i) => format!("undo to {i}"),
        Act::RedoTo(i) => format!("redo to {i}"),
        Act::Flip(i) => format!("flip {i}"),
        Act::Undo => "undo".to_owned(),
        Act::Redo => "redo".to_owned(),
        _ => "something".to_owned(),
    }
}

/// The history says what the Board is, and nothing went wrong.
fn check_all(h: &Harness<'_, Window>, did: &[String]) {
    let state = h.state();
    assert_eq!(state.problem, None, "{did:#?}");
    let now = state.pieces();
    let (kept, at) = state.history.boards();
    assert!(same_board(kept, &now), "kept {did:#?}");
    assert!(
        same_board(at, &now),
        "the ring is at {at:#?}\nbut it is {now:#?}\n{did:#?}"
    );
    for id in state.changes.pairs.keys() {
        assert!(state.is_item(id), "{id} waits for nothing {did:#?}");
    }
}

#[test]
fn anything_in_any_order_can_be_undone_and_redone() {
    for seed in 0..std::env::var("SEEDS").map_or(12, |n| n.parse().unwrap()) {
        println!("seed {seed}");
        anything(seed, 60);
    }
}
