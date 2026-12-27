//! Theme changes that wait to be accepted, and the bar that lists them.
use std::collections::BTreeMap;

use eframe::egui::{Align2, Area, Context, Frame, Order, Rect, ScrollArea, Sense, Ui, vec2};
use themespace::{
    Appearance, Mode, Settings, Theme,
    hub::{Board, BoardApp, Change, Pair, Waiting},
};

use crate::picks::{self, Pick};

use super::{
    Act, Look, Window,
    board::{item, menu},
    look::{self, Key, line, write},
};

/// By the group, or the app on its own.
pub type Pairs = BTreeMap<String, Pair>;

/// A theme someone picked inside an app, which its group could have too.
#[derive(Clone, PartialEq)]
pub struct Picked {
    pub app: String,
    pub pick: Pick,
}

/// What waits, and how to go back.
#[derive(Default)]
pub struct Changes {
    pub pairs: Pairs,
    /// Those of them someone picked inside an app, by the group.
    pub picks: BTreeMap<String, Picked>,
    /// What the hub asked nothing about, as it's the theme it has on already.
    same: Vec<Picked>,
    /// What waited before each step since something was last saved.
    pub steps: Vec<Pairs>,
    /// What the apps show, while there's something.
    shown: Option<(Waiting, Pairs)>,
    folded: bool,
    /// How much of the window the bar covers.
    pub height: f32,
}

pub fn has(theme: &Theme, appearance: Appearance) -> bool {
    theme.palette(appearance).is_some()
}

/// Which modes it's for, if not both.
pub fn only(theme: &Theme) -> Option<Appearance> {
    match (has(theme, Appearance::Light), has(theme, Appearance::Dark)) {
        (true, false) => Some(Appearance::Light),
        (false, true) => Some(Appearance::Dark),
        _ => None,
    }
}

/// What a group or an app on its own wears, if it's there.
fn worn(board: &Board, id: &str) -> Option<Option<Pair>> {
    match board.group(id) {
        Some(group) => Some(group.wears.clone()),
        None => {
            let app = board.app(id).filter(|app| app.group.is_none())?;
            Some(app.wears.clone())
        }
    }
}

fn half(pair: &Pair, mode: Appearance) -> &Theme {
    match mode {
        Appearance::Light => &pair.light,
        Appearance::Dark => &pair.dark,
    }
}

/// The first pair, with the second's theme in one mode, or all of the second.
fn with(pair: &Pair, new: &Pair, mode: Option<Appearance>) -> Pair {
    match mode {
        None => new.clone(),
        Some(Appearance::Light) => Pair {
            light: new.light.clone(),
            dark: pair.dark.clone(),
        },
        Some(Appearance::Dark) => Pair {
            light: pair.light.clone(),
            dark: new.dark.clone(),
        },
    }
}

fn within(mode: Option<Appearance>) -> &'static str {
    match mode {
        None => "",
        Some(Appearance::Light) => " in light mode",
        Some(Appearance::Dark) => " in dark mode",
    }
}

impl Window {
    /// What to call a group or an app on its own.
    pub(super) fn title(&self, id: &str) -> String {
        match self.board.app(id) {
            Some(app) => app.name.clone(),
            None => self.board.title(id),
        }
    }

    /// Whether its title is a name, not a list of apps.
    pub(super) fn is_one(&self, id: &str) -> bool {
        self.board.group(id).is_none_or(|g| !g.name.is_empty())
    }

    /// Groups and apps on their own, as they are on the board from the top.
    pub(super) fn in_order(&self) -> Vec<String> {
        let mut ids: Vec<_> = self.items().into_iter().map(|(id, _)| id).collect();
        let place = |id: &String| self.now.places.get(id).map(|[x, y]| (*y, *x));
        ids.sort_by_key(|id| (place(id).is_none(), place(id), id.clone()));
        ids
    }

    /// What it wears now, saved or not, if not its own theme.
    pub(super) fn wears(&self, id: &str) -> Option<Pair> {
        worn(&self.shown, id).flatten()
    }

    /// Whether it's a group or an app on its own.
    pub(super) fn is_item(&self, id: &str) -> bool {
        worn(&self.shown, id).is_some()
    }

    /// What to call the theme of something the hub hasn't given one.
    pub(super) fn own(&self, id: &str) -> &'static str {
        match self.board.group(id) {
            Some(_) => "their own themes",
            None => "its own theme",
        }
    }

    /// The names of the apps in it that only change once it's accepted.
    fn later(&self, id: &str) -> Vec<String> {
        let within = |app: &&BoardApp| app.program == id || app.group.as_deref() == Some(id);
        let apps = self.board.apps.iter().filter(within);
        let apps = apps.filter(|app| app.by_hub);
        apps.map(|app| app.name.clone()).collect()
    }

    /// What the hub wears: its own, what waits for it, or the theme it previews.
    pub(super) fn outfit(&self) -> Settings {
        let settings = &self.now.settings;
        let itself = self.item_of(self.hub.program());
        let mut outfit = match self.changes.pairs.get(&itself) {
            Some(pair) => pair.on(settings),
            None => settings.clone(),
        };
        if let Some(theme) = &self.preview {
            outfit.wear(theme.clone(), theme.clone());
            match only(theme) {
                Some(Appearance::Light) => outfit.mode = Mode::Light,
                Some(Appearance::Dark) => outfit.mode = Mode::Dark,
                None => {}
            }
        }
        outfit
    }

    /// Makes the apps show what waits. What's saved already, or is for something
    /// that's gone, no longer does.
    pub(super) fn show_waiting(&mut self) {
        let board = &self.board;
        let news = |id: &String, pair: &mut Pair| {
            worn(board, id).is_some_and(|w| w.as_ref() != Some(&*pair))
        };
        self.changes.pairs.retain(news);
        let pairs = &self.changes.pairs;
        self.changes.picks.retain(|id, _| pairs.contains_key(id));
        let pairs = self.changes.pairs.clone();
        let done = match (&mut self.changes.shown, pairs.is_empty()) {
            (shown, true) => {
                *shown = None;
                Ok(())
            }
            (Some((_, shown)), _) if *shown == pairs => Ok(()),
            (Some((waiting, shown)), _) => waiting.show(&pairs).map(|()| *shown = pairs),
            (shown, _) => self.hub.wait().and_then(|waiting| {
                waiting.show(&pairs)?;
                *shown = Some((waiting, pairs));
                Ok(())
            }),
        };
        if let Err(error) = done {
            let height = self.changes.height;
            self.changes = Changes {
                height,
                ..Changes::default()
            };
            self.say(error.to_string(), false);
        }
        self.shown = self.board.clone();
        for (id, pair) in &self.changes.pairs {
            for group in self.shown.groups.iter_mut().filter(|g| g.id == *id) {
                group.wears = Some(pair.clone());
            }
            for app in &mut self.shown.apps {
                if app.program == *id || app.group.as_ref() == Some(id) {
                    app.wears = Some(pair.clone());
                }
            }
        }
    }

    /// The modes something would change in. Nobody knows half of an app's own theme, so
    /// that only goes as a whole.
    fn modes(&self, id: &str) -> Vec<Option<Appearance>> {
        let Some(now) = self.changes.pairs.get(id) else {
            return Vec::new();
        };
        // It's one question.
        if self.changes.picks.contains_key(id) {
            return vec![None];
        }
        let Some(was) = worn(&self.board, id).flatten() else {
            return vec![None];
        };
        let both = [Appearance::Light, Appearance::Dark].into_iter();
        both.filter(|mode| half(&was, *mode) != half(now, *mode))
            .map(Some)
            .collect()
    }

    /// Something was saved since `before`, so a mode that didn't wait is what's saved now.
    pub(super) fn follow(&mut self, before: &Board) {
        for (id, pair) in &mut self.changes.pairs {
            let (Some(Some(was)), Some(Some(now))) = (worn(before, id), worn(&self.board, id))
            else {
                continue;
            };
            for mode in [Appearance::Light, Appearance::Dark] {
                if half(pair, mode) == half(&was, mode) {
                    *pair = with(pair, &now, Some(mode));
                }
            }
        }
    }

    /// Drops what waits for anything that changed theme by itself since `before`.
    pub(super) fn give_way(&mut self, before: &Board) {
        let ids: Vec<_> = self.changes.pairs.keys().cloned().collect();
        for id in ids {
            let (was, now) = (worn(before, &id), worn(&self.board, &id));
            if now.is_none() || was == now {
                continue;
            }
            self.changes.pairs.remove(&id);
            self.changes.steps.clear();
            let text = format!(
                "{} changed theme by itself, so the change waiting for it is gone.",
                self.title(&id)
            );
            self.say(text, false);
        }
    }

    /// Puts a theme on for both modes, or the one it has or someone chose.
    pub(super) fn put_on(&mut self, id: &str, theme: &Theme, mode: Option<Appearance>) {
        if !self.is_item(id) {
            return;
        }
        let mode = mode.or(only(theme));
        let wears = self.wears(id);
        // The hub doesn't know what the other half was.
        let mut pair = wears.clone().unwrap_or_else(|| Pair {
            light: theme.clone(),
            dark: theme.clone(),
        });
        if mode != Some(Appearance::Dark) {
            pair.light = theme.clone();
        }
        if mode != Some(Appearance::Light) {
            pair.dark = theme.clone();
        }
        if Some(&pair) == wears.as_ref() {
            return self.has_on(id, &theme.name);
        }
        self.wear(id, pair);
    }

    fn has_on(&mut self, id: &str, name: &str) {
        let has = if self.is_one(id) { "has" } else { "have" };
        let title = self.title(id);
        self.say(format!("{title} already {has} {name} on."), false);
    }

    /// Puts both modes on, to be accepted.
    pub(super) fn wear(&mut self, id: &str, pair: Pair) {
        if !self.is_item(id) {
            return;
        }
        if self.wears(id).as_ref() == Some(&pair) {
            return self.has_on(id, &pair.name());
        }
        self.step();
        self.changes.picks.remove(id);
        self.changes.pairs.insert(id.to_owned(), pair);
        self.toast = None;
        self.show_waiting();
    }

    /// Remembers what waits, but for picks: those are found again.
    fn step(&mut self) {
        let mut pairs = self.changes.pairs.clone();
        pairs.retain(|id, _| !self.changes.picks.contains_key(id));
        self.changes.steps.push(pairs);
    }

    /// What someone picked in ThemeSpace's panel inside an app, which is for its whole group.
    pub(super) fn hear_panels(&mut self) -> Option<Act> {
        let (app, pair) = self.keeper.panels.first_key_value()?;
        Some(Act::Panel((*app).to_owned(), Box::new(pair.clone())))
    }

    /// Takes in what someone picked inside an app. In a group it's asked about, like any
    /// change. Otherwise it's what to do about it.
    pub(super) fn hear_picks(&mut self) -> Option<Act> {
        let found = self.keeper.picks.clone();
        let is_still = |id: &str, picked: &Picked| {
            self.item_of(&picked.app) == id && found.get(&*picked.app) == Some(&picked.pick)
        };
        let picks = self.changes.picks.iter();
        let gone: Vec<_> = picks
            .filter(|(id, picked)| !is_still(id, picked))
            .map(|(id, _)| id.clone())
            .collect();
        for id in &gone {
            self.changes.picks.remove(id);
            self.changes.pairs.remove(id);
        }
        let mut news = !gone.is_empty();
        self.changes
            .same
            .retain(|was| found.get(&*was.app) == Some(&was.pick));
        let mut act = None;
        for (app, pick) in found {
            let id = self.item_of(app);
            let picked = Picked {
                app: app.to_owned(),
                pick,
            };
            let Some(Some(wears)) = worn(&self.board, &id) else {
                continue;
            };
            if self.changes.pairs.contains_key(&id) || self.changes.same.contains(&picked) {
                continue;
            }
            let title = format!("{} picked {}", self.title(app), picked.pick.name());
            let let_go = |why: &str| Act::LetGo(app.to_owned(), format!("{title}. {why}"));
            if id == app {
                act = Some(let_go("The hub leaves it alone now."));
                break;
            }
            let themes = match picks::themes(&self.system, app, &picked.pick) {
                Ok(themes) => themes,
                Err(why) => {
                    act = Some(let_go(&format!("{why}, so it left its group.")));
                    break;
                }
            };
            let mut pair = wears.clone();
            for (mode, theme) in themes {
                match mode {
                    Appearance::Light => pair.light = theme,
                    Appearance::Dark => pair.dark = theme,
                }
            }
            if pair == wears {
                self.changes.same.push(picked);
                continue;
            }
            self.changes.pairs.insert(id.clone(), pair);
            self.changes.picks.insert(id, picked);
            // An older note may say it wears something else.
            self.toast = None;
            news = true;
        }
        if news {
            self.show_waiting();
        }
        act
    }

    /// What to do about the picks among these that someone doesn't want for the group.
    pub(super) fn only_there(&self, ids: &[String]) -> Vec<Act> {
        let picks = ids.iter().filter_map(|id| self.changes.picks.get(id));
        let let_go = |picked: &Picked| {
            let (app, name) = (self.title(&picked.app), picked.pick.name());
            let text = format!("{app} keeps {name}, on its own.");
            Act::LetGo(picked.app.clone(), text)
        };
        picks.map(let_go).collect()
    }

    /// Goes back one step among what waits, if there is one.
    pub(super) fn unstage(&mut self) -> bool {
        let Some(step) = self.changes.steps.pop() else {
            return false;
        };
        self.changes.pairs = step;
        self.toast = None;
        self.show_waiting();
        true
    }

    /// The change to save, and what to say about it.
    pub(super) fn accepting(
        &self,
        ids: &[String],
        mode: Option<Appearance>,
    ) -> Option<(Change, String)> {
        let accepted = |id: &String| {
            let new = self.changes.pairs.get(id)?;
            let was = worn(&self.board, id).flatten();
            let pair = was.map_or(new.clone(), |was| with(&was, new, mode));
            Some((id.clone(), pair))
        };
        let pairs: Pairs = ids.iter().filter_map(accepted).collect();
        let (id, pair) = pairs.first_key_value()?;
        let said = match pairs.len() {
            1 => {
                let wears = if self.is_one(id) { "wears" } else { "wear" };
                let name = mode.map_or(pair.name(), |mode| half(pair, mode).name.clone());
                format!("{} now {wears} {name}{}.", self.title(id), within(mode))
            }
            _ => {
                let count: usize = pairs.keys().map(|id| self.modes(id).len()).sum();
                format!("Accepted {count} changes.")
            }
        };
        Some((Change::Wear(pairs), said))
    }

    pub(super) fn reject(&mut self, ids: &[String], mode: Option<Appearance>) {
        self.step();
        for id in ids {
            let was = worn(&self.board, id).flatten();
            match (was, self.changes.pairs.get_mut(id)) {
                (Some(was), Some(pair)) => *pair = with(pair, &was, mode),
                _ => drop(self.changes.pairs.remove(id)),
            }
        }
        let said = match ids {
            [id] => {
                let is = if self.is_one(id) { "is" } else { "are" };
                let pair = worn(&self.board, id).flatten();
                let name = |pair: Pair| match mode {
                    Some(mode) => half(&pair, mode).name.clone(),
                    None => pair.name(),
                };
                let name = pair.map_or(self.own(id).to_owned(), name);
                format!("{} {is} back in {name}{}.", self.title(id), within(mode))
            }
            _ => "Everything is back to how it was.".to_owned(),
        };
        self.show_waiting();
        self.say(said, true);
    }

    /// The groups and apps someone can put a theme on.
    pub(super) fn put_on_menu(
        &self,
        response: &eframe::egui::Response,
        theme: &Theme,
    ) -> Option<Act> {
        let mut act = None;
        let which = match only(theme) {
            None => "For light and dark mode",
            Some(Appearance::Light) => "For light mode. It has no dark version.",
            Some(Appearance::Dark) => "For dark mode. It has no light version.",
        };
        menu(response, &format!("Put {} on", theme.name), which, |ui| {
            for id in self.in_order() {
                if item(ui, self.title(&id)) {
                    act = Some(Act::PutOn {
                        id,
                        theme: Box::new(theme.clone()),
                        mode: None,
                    });
                }
            }
        });
        act
    }

    /// What isn't saved, at the foot of every page.
    pub(super) fn dock(&mut self, ctx: &Context, look: &Look) -> Option<Act> {
        if self.changes.pairs.is_empty() && self.preview.is_none() {
            self.changes.height = 0.0;
            return None;
        }
        let mut act = None;
        let width = (ctx.content_rect().width() - 84.0 - 28.0).min(620.0);
        let area = Area::new(eframe::egui::Id::unique("dock")).order(Order::Middle);
        let shown = area
            .anchor(Align2::CENTER_BOTTOM, vec2(42.0, -14.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(look.ink)
                    .corner_radius(14)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.set_width(width);
                        if let Some(theme) = &self.preview {
                            act = self.previewing(ui, theme, width, look);
                        }
                        let did = self.staged(ui, width, look);
                        act = act.take().or(did);
                    });
            });
        let height = shown.response.rect.height() + 14.0;
        if height != self.changes.height {
            self.changes.height = height;
            ctx.request_repaint();
        }
        act
    }

    fn previewing(&self, ui: &mut Ui, theme: &Theme, width: f32, look: &Look) -> Option<Act> {
        let mut act = None;
        let row = ui.allocate_exact_size(vec2(width, 54.0), Sense::hover()).0;
        let mut right = row.right() - 12.0;
        let mut button = |name: &str, kind| {
            let wide = look::key_width(ui, name);
            right -= wide;
            let at = Rect::from_min_size(
                eframe::egui::pos2(right, row.center().y - 15.0),
                vec2(wide, 30.0),
            );
            right -= 8.0;
            look::key(ui, at, name, name.trim_end_matches('…'), kind, look)
        };
        if button("Stop", Key::Plain).clicked() {
            act = Some(Act::Preview(None));
        }
        let put_on = button("Put on…", Key::Accent);
        act = act.or(self.put_on_menu(&put_on, theme));
        let mut left = row.left() + 14.0;
        if width > 420.0 {
            let tile = Rect::from_min_size(
                eframe::egui::pos2(left, row.center().y - 16.0),
                vec2(52.0, 32.0),
            );
            look::tile(ui.painter(), tile, theme, theme);
            left = tile.right() + 12.0;
        }
        let what = format!("Previewing {}", theme.name);
        words(ui, left, right, row, &what, "Only the hub wears it.", look);
        act
    }

    fn staged(&mut self, ui: &mut Ui, width: f32, look: &Look) -> Option<Act> {
        let order: Vec<_> = self.in_order();
        let ids: Vec<_> = order
            .into_iter()
            .filter(|id| self.changes.pairs.contains_key(id))
            .collect();
        let mut act = None;
        if ids.is_empty() {
            return None;
        }
        let lines: Vec<_> = ids
            .iter()
            .flat_map(|id| self.modes(id).into_iter().map(move |mode| (id, mode)))
            .collect();
        // Over the two modes of one, its name is said once.
        let one = ids.len() == 1 && lines.len() > 1;
        let narrow = width <= 420.0;
        if lines.len() > 1 {
            let row = ui.allocate_exact_size(vec2(width, 56.0), Sense::hover()).0;
            divide(ui, row, self.preview.is_some(), look);
            // There's only room for its name.
            let folds = !(one && narrow);
            let mut left = row.left() + 14.0;
            if folds {
                let fold =
                    Rect::from_center_size(row.left_center() + vec2(28.0, 0.0), vec2(30.0, 30.0));
                let name = if self.changes.folded {
                    "Show the changes"
                } else {
                    "Hide the changes"
                };
                let open = !self.changes.folded;
                if look::icon_button(
                    ui,
                    fold,
                    name,
                    look.board,
                    look.ink,
                    look,
                    |p, at, color| {
                        look::chevron(p, at, color, !open);
                    },
                )
                .clicked()
                {
                    self.changes.folded = open;
                }
                left = fold.right() + 8.0;
            }
            let (no, yes, about, text) = match one {
                true => {
                    let title = self.title(&ids[0]);
                    let about = format!(" changes to {title}");
                    match narrow {
                        true => ("Reject", "Accept", format!(" both{about}"), title),
                        false => ("Reject both", "Accept both", about, title),
                    }
                }
                false => {
                    let text = format!("{} changes", lines.len());
                    ("Reject all", "Accept all", String::new(), text)
                }
            };
            let (right, did) = answers(ui, row, no, yes, &about, look);
            act = did.map(|yes| answer(yes, ids.clone(), None));
            let why = match ids.iter().any(|id| !self.later(id).is_empty()) {
                true => "Not saved. Some apps only change once accepted.",
                false => "Shown on your apps, but not saved.",
            };
            let why = if folds { why } else { "Light and dark" };
            words(ui, left, right, row, &text, why, look);
            if folds && self.changes.folded {
                return act;
            }
        }
        let most = (ui.ctx().content_rect().height() * 0.4).max(110.0);
        let tall = if one { 44.0 } else { 52.0 };
        let mut rows = |ui: &mut Ui| {
            for (i, (id, mode)) in lines.iter().enumerate() {
                let row = ui.allocate_exact_size(vec2(width, tall), Sense::hover()).0;
                let first = i == 0 && lines.len() == 1 && self.preview.is_none();
                divide(ui, row, !first, look);
                let (Some(was), Some(now)) = (worn(&self.board, id), self.changes.pairs.get(*id))
                else {
                    continue;
                };
                let title = self.title(id);
                let which = match mode {
                    None => "",
                    Some(Appearance::Light) => " light",
                    Some(Appearance::Dark) => " dark",
                };
                let picked = self.changes.picks.get(*id);
                let app = picked.map(|picked| self.title(&picked.app));
                let (no, yes, about) = match &app {
                    None => (
                        "Reject".to_owned(),
                        "Accept",
                        format!(" the{which} change to {title}"),
                    ),
                    Some(app) if narrow => ("No".to_owned(), "Yes", format!(": {app}'s theme")),
                    Some(app) => (format!("Only {app}"), "Use for all", String::new()),
                };
                let (right, did) = answers(ui, row, &no, yes, &about, look);
                act = act
                    .take()
                    .or(did.map(|yes| answer(yes, vec![(*id).clone()], *mode)));
                let mut left = row.left() + 14.0;
                if let Some(mode) = mode {
                    let at = eframe::egui::pos2(left + 7.0, row.center().y);
                    match mode {
                        Appearance::Light => look::sun(ui.painter(), at, look.board),
                        Appearance::Dark => look::moon(ui.painter(), at, look.board, look.ink),
                    }
                    left += 26.0;
                }
                if !narrow {
                    let wide = if mode.is_some() { 34.0 } else { 52.0 };
                    let tile = |ui: &Ui, x: f32, pair: Option<&Pair>| {
                        let at = eframe::egui::pos2(x, row.center().y - 15.0);
                        let at = Rect::from_min_size(at, vec2(wide, 30.0));
                        match (pair, *mode) {
                            (Some(pair), Some(mode)) => {
                                look::one_mode(ui.painter(), at, half(pair, mode), mode);
                            }
                            _ => look::worn(ui.painter(), at, pair, look),
                        }
                        at.right()
                    };
                    left = tile(ui, left, was.as_ref()) + 6.0;
                    let middle = eframe::egui::pos2(left + 7.0, row.center().y);
                    look::arrow(ui.painter(), middle, look.board);
                    left = tile(ui, left + 20.0, Some(now)) + 12.0;
                }
                if let (Some(picked), Some(app)) = (picked, app) {
                    let name = picked.pick.name();
                    let [what, ask] = match narrow {
                        true => [name, format!("From {app}. For all?")],
                        false => [
                            format!("{app} picked {name}"),
                            "Use it for the whole group?".to_owned(),
                        ],
                    };
                    words(ui, left, right, row, &what, &ask, look);
                    continue;
                }
                let name = |pair: &Pair| match mode {
                    Some(mode) => half(pair, *mode).name.clone(),
                    None => pair.name(),
                };
                let later = self.later(id);
                let now = name(now);
                let how = match (&later[..], &was) {
                    _ if one && narrow => now,
                    ([], Some(was)) => format!("{} to {now}", name(was)),
                    // Said once, over both.
                    (_, Some(was)) if one => format!("{} to {now}", name(was)),
                    (all, _) if all.len() == self.apps_of(id).len() => {
                        format!("{now}, once you accept it")
                    }
                    ([one], _) => format!("{now}. {one} waits for Accept"),
                    (all, _) => format!("{now}. {} wait for Accept", all.len()),
                };
                if one {
                    let how = line(ui, &how, 13.5, true, look.board, right - left);
                    write(ui.painter(), eframe::egui::pos2(left, row.center().y), how);
                } else {
                    words(ui, left, right, row, &title, &how, look);
                }
            }
        };
        // An area never grows for what scrolls, so only scroll when it must.
        let all = lines.len() as f32 * tall;
        if all <= most {
            rows(ui);
        } else {
            let scroll = ScrollArea::vertical().max_height(most);
            scroll.min_scrolled_height(most).show(ui, rows);
        }
        act
    }
}

fn answer(yes: bool, ids: Vec<String>, mode: Option<Appearance>) -> Act {
    match yes {
        true => Act::Accept(ids, mode),
        false => Act::Reject(ids, mode),
    }
}

/// The two buttons at the end of a row. Where they start, and what was chosen.
fn answers(
    ui: &mut Ui,
    row: Rect,
    no: &str,
    yes: &str,
    about: &str,
    look: &Look,
) -> (f32, Option<bool>) {
    let mut right = row.right() - 12.0;
    let mut did = None;
    for (text, kind, answer) in [(yes, Key::Accent, true), (no, Key::Plain, false)] {
        let wide = look::key_width(ui, text);
        right -= wide;
        let at = eframe::egui::pos2(right, row.center().y - 15.0);
        let at = Rect::from_min_size(at, vec2(wide, 30.0));
        if look::key(ui, at, text, &format!("{text}{about}"), kind, look).clicked() {
            did = Some(answer);
        }
        right -= 8.0;
    }
    (right, did)
}

fn divide(ui: &Ui, row: Rect, wanted: bool, look: &Look) {
    if wanted {
        let stroke = eframe::egui::Stroke::new(1.0, look.board.gamma_multiply(0.2));
        ui.painter().hline(row.x_range(), row.top(), stroke);
    }
}

fn words(ui: &Ui, left: f32, right: f32, row: Rect, name: &str, about: &str, look: &Look) {
    let room = right - left;
    let at = eframe::egui::pos2(left, row.center().y);
    let shown = Rect::from_x_y_ranges(left..=right.max(left), row.y_range());
    super::apps::spoken(ui, shown, name, format!("{name}. {about}"));
    let name = line(ui, name, 14.0, true, look.board, room);
    write(ui.painter(), at - vec2(0.0, 8.5), name);
    let soft = look.ink.lerp_to_gamma(look.board, 0.8);
    let about = line(ui, about, 12.5, false, soft, room);
    write(ui.painter(), at + vec2(0.0, 9.0), about);
}
