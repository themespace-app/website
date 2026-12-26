//! The Themes page: every theme there is, and setting them for a group.
use std::collections::BTreeMap;

use eframe::egui::{
    Color32, CornerRadius, Id, Key as Press, Painter, Pos2, Rect, Response, Role, ScrollArea,
    Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};
use themespace::{Appearance, Color, Tab, Theme, hub::Pair, theme_link};
use themespace_egui::color32;

use super::{
    Act, Look, Window, logo,
    look::{self, Key, line, write, write_middle},
    waiting::{has, only},
};

const GAP: Vec2 = vec2(14.0, 16.0);
/// A card is this wide or more.
const CARD: Vec2 = vec2(210.0, 192.0);
const SIDE: f32 = 18.0;
const HEADING: f32 = 48.0;
/// How many worn themes show before someone asks for all.
const WORN: usize = 8;
const HOME: &str = "https://themespace.app";

#[derive(Clone, Copy, Default, PartialEq)]
enum Show {
    #[default]
    All,
    InUse,
    Yours,
    Light,
    Dark,
}

const SHOWS: [(Show, &str); 5] = [
    (Show::All, "All"),
    (Show::InUse, "In use"),
    (Show::Yours, "Yours"),
    (Show::Light, "Light"),
    (Show::Dark, "Dark"),
];

/// How the page was left.
#[derive(Default)]
pub struct Library {
    query: String,
    show: Show,
    /// Whether clicking a theme sets it for a group.
    setting: bool,
    whose: Option<String>,
    all_worn: bool,
    /// What was worn when the page opened, so cards stay put while someone clicks.
    order: Option<Order>,
    /// The theme whose page is open.
    pub open: Option<Theme>,
    pub code: bool,
    /// How much of the light version its page shows, if someone moved it.
    pub cut: Option<f32>,
    to_top: bool,
}

#[derive(Default)]
struct Order {
    first: Vec<String>,
    apps: BTreeMap<String, usize>,
}

impl Library {
    pub fn set_for(&mut self, id: String) {
        self.setting = true;
        self.whose = Some(id);
        self.open = None;
        self.settled();
        self.to_top = true;
    }

    /// Lets the cards move to where they belong.
    pub fn settled(&mut self) {
        self.order = None;
    }

    fn searched(&mut self) {
        self.settled();
        self.to_top = true;
    }
}

/// What to call copying something, the text, and what to say after.
type Copied = (String, String, String);

struct Section<'a> {
    name: &'static str,
    themes: Vec<&'a Theme>,
    /// How many there are, when they aren't all here.
    count: usize,
}

/// Words for the colors people notice in a theme: its accents, or its page if that has
/// a clear color.
fn color_words(theme: &Theme, page: bool) -> Vec<&'static str> {
    let mut words = Vec::new();
    for appearance in [Appearance::Light, Appearance::Dark] {
        let Some(palette) = theme.palette(appearance) else {
            continue;
        };
        let color = match page {
            true => named(palette.background),
            false => named(palette.accent).or(Some(&["gray", "grey"])),
        };
        words.extend(color.into_iter().flatten());
    }
    words
}

/// Its hue in degrees, and how strong it is.
fn hue(color: Color) -> (f64, f64) {
    let [r, g, b] = [color.r, color.g, color.b].map(f64::from);
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let range = most - least;
    if range == 0.0 {
        return (0.0, 0.0);
    }
    let sixth = match most {
        m if m == r => (g - b) / range,
        m if m == g => (b - r) / range + 2.0,
        _ => (r - g) / range + 4.0,
    };
    ((sixth * 60.0).rem_euclid(360.0), range / 255.0)
}

/// What people call it, or nothing if it's nearly gray.
fn named(color: Color) -> Option<&'static [&'static str]> {
    let (hue, strength) = hue(color);
    if strength < 0.22 {
        return None;
    }
    Some(match hue {
        h if !(12.0..345.0).contains(&h) => &["red"],
        h if h < 42.0 && color.luminance() < 0.18 => &["brown", "orange"],
        h if h < 42.0 => &["orange"],
        h if h < 68.0 => &["yellow", "gold"],
        h if h < 160.0 => &["green"],
        h if h < 195.0 => &["teal", "cyan"],
        h if h < 250.0 => &["blue"],
        h if h < 290.0 => &["purple", "violet"],
        _ => &["pink"],
    })
}

/// How well a theme fits a search, less is better. `None` when it doesn't.
fn fits(theme: &Theme, query: &str) -> Option<u8> {
    let query = query.trim().to_lowercase();
    if theme.name.to_lowercase().starts_with(&query) {
        return Some(0);
    }
    if theme.matches(&query) {
        return Some(1);
    }
    [(false, 2), (true, 3)].into_iter().find_map(|(page, how)| {
        let words = color_words(theme, page);
        let is_color = |word: &str| word.len() > 2 && words.iter().any(|w| w.starts_with(word));
        let mut asked = query.split_whitespace();
        let all = asked.all(|word| theme.matches(word) || is_color(word));
        all.then_some(how)
    })
}

/// How far two themes' colors are from each other.
fn apart(a: &Theme, b: &Theme) -> f64 {
    let pairs = [Appearance::Light, Appearance::Dark].into_iter();
    let far = pairs.filter_map(|appearance| {
        let (a, b) = (a.palette(appearance)?, b.palette(appearance)?);
        let far = |a: Color, b: Color, much: f64| {
            let ((h, s), (i, t)) = (hue(a), hue(b));
            let turn = (h - i).abs();
            turn.min(360.0 - turn) / 180.0 * s.min(t) * much + (s - t).abs()
        };
        Some(far(a.accent, b.accent, 3.0) + far(a.background, b.background, 6.0))
    });
    let far: Vec<_> = far.collect();
    match far.len() {
        0 => f64::MAX,
        n => far.iter().sum::<f64>() / n as f64,
    }
}

impl Window {
    pub(super) fn themes(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        // Drawing only reads the rest.
        let mut library = std::mem::take(&mut self.library);
        if library.whose.as_ref().is_none_or(|id| !self.is_item(id)) {
            // Someone more likely means an app than the hub.
            let itself = self.item_of(self.hub.program());
            let mut order = self.in_order();
            order.sort_by_key(|id| *id == itself);
            library.whose = order.into_iter().next();
        }
        let act = match library.open.clone() {
            Some(theme) => self.theme_page(ui, &theme, &mut library, look),
            None => self.shelf(ui, &mut library, look),
        };
        self.library = library;
        act
    }

    fn is_yours(&self, theme: &Theme) -> bool {
        let added = self.now.settings.added();
        added.iter().any(|added| added.theme.id == theme.id)
    }

    /// "Yours", or who made it.
    pub(super) fn by(&self, theme: &Theme) -> String {
        match self.is_yours(theme) {
            true => "Yours".to_owned(),
            false => format!("By {}", theme.author),
        }
    }

    /// Every theme there is, once: the hub's, the person's own, and any other that's worn.
    fn every(&self) -> Vec<&Theme> {
        let mut every = self.now.settings.search(Tab::All, "");
        let worn = self.shown.apps.iter().chain(&self.board.apps);
        for theme in worn
            .flat_map(|app| &app.wears)
            .flat_map(|w| [&w.light, &w.dark])
        {
            if !every.iter().any(|t| t.id == theme.id) {
                every.push(theme);
            }
        }
        every
    }

    /// The groups and apps that wear a theme in one mode.
    pub(super) fn wearing(&self, theme: &Theme, appearance: Appearance) -> Vec<String> {
        let worn = |id: &String| {
            let pair = self.wears(id);
            pair.is_some_and(|pair| half(&pair, appearance).id == theme.id)
        };
        self.in_order().into_iter().filter(worn).collect()
    }

    /// The names of the apps in a group, or of the app.
    pub(super) fn apps_of(&self, id: &str) -> Vec<String> {
        match self.board.group(id) {
            Some(_) => self.board.members(id).map(|a| a.name.clone()).collect(),
            None => self
                .board
                .app(id)
                .map(|a| a.name.clone())
                .into_iter()
                .collect(),
        }
    }

    fn order(&self, library: &Library) -> Order {
        let mut order = Order::default();
        if library.setting
            && let Some(pair) = library.whose.as_ref().and_then(|id| self.wears(id))
        {
            order.first = vec![pair.light.id, pair.dark.id];
        }
        for wears in self.shown.apps.iter().filter_map(|app| app.wears.as_ref()) {
            for theme in [&wears.light, &wears.dark] {
                *order.apps.entry(theme.id.clone()).or_default() += 1;
            }
        }
        order
    }

    fn sections<'a>(&self, every: Vec<&'a Theme>, library: &Library) -> Vec<Section<'a>> {
        let empty = Order::default();
        let order = library.order.as_ref().unwrap_or(&empty);
        let worn = |theme: &Theme| order.apps.get(&theme.id).copied().unwrap_or(0);
        let mut left = every;
        left.retain(|theme| match library.show {
            Show::All => true,
            Show::InUse => worn(theme) > 0,
            Show::Yours => self.is_yours(theme),
            Show::Light => has(theme, Appearance::Light),
            Show::Dark => has(theme, Appearance::Dark),
        });
        if !library.query.trim().is_empty() {
            let mut found: Vec<_> = left
                .into_iter()
                .filter_map(|theme| Some((fits(theme, &library.query)?, theme)))
                .collect();
            found.sort_by_key(|(how, _)| *how);
            let themes: Vec<_> = found.into_iter().map(|(_, theme)| theme).collect();
            return vec![Section {
                name: "Found",
                count: themes.len(),
                themes,
            }];
        }
        let mut sections = Vec::new();
        type Belongs<'b> = &'b dyn Fn(&Theme) -> bool;
        let all: [(&'static str, Belongs); 5] = [
            ("Worn now", &|t| worn(t) > 0),
            ("Yours", &|t| self.is_yours(t)),
            ("Light and dark", &|t| only(t).is_none()),
            ("Light only", &|t| has(t, Appearance::Light)),
            ("Dark only", &|_| true),
        ];
        for (name, belongs) in all {
            let (mut themes, rest): (Vec<_>, Vec<_>) = left.into_iter().partition(|t| belongs(t));
            left = rest;
            let count = themes.len();
            if name == "Worn now" {
                themes.sort_by_key(|t| (!order.first.contains(&t.id), usize::MAX - worn(t)));
                if !library.all_worn && library.show != Show::InUse {
                    themes.truncate(WORN);
                }
            }
            if count > 0 {
                sections.push(Section {
                    name,
                    themes,
                    count,
                });
            }
        }
        sections
    }

    fn shelf(&self, ui: &mut Ui, library: &mut Library, look: &Look) -> Option<Act> {
        if library.order.is_none() {
            library.order = Some(self.order(library));
        }
        let page = ui.max_rect();
        let header = self.header(ui, page, library, look);
        let below = page.with_min_y(header);
        let mut act = None;
        let every = self.every();
        let mut child = ui.new_child(UiBuilder::new().max_rect(below));
        let mut scroll = ScrollArea::vertical().id_salt("themes").auto_shrink(false);
        if std::mem::take(&mut library.to_top) {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        scroll.show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if library.setting {
                self.whose(ui, library, look);
            }
            let sections = self.sections(every, library);
            if sections.iter().all(|section| section.themes.is_empty()) {
                self.nothing(ui, library, look);
            }
            for section in &sections {
                if section.themes.is_empty() {
                    continue;
                }
                let width = ui.available_width();
                let row = ui
                    .allocate_exact_size(vec2(width, HEADING), Sense::hover())
                    .0;
                let left = pos2(row.left() + SIDE, row.bottom() - 18.0);
                let name = line(ui, section.name, 16.0, true, look.ink, 300.0);
                let used = write(ui.painter(), left, name);
                let count = section.count.to_string();
                let count = line(ui, &count, 13.5, false, look.quiet, 80.0);
                write(ui.painter(), left + vec2(used + 9.0, 1.0), count);
                let worn = section.name == "Worn now" && library.show != Show::InUse;
                if worn && section.count > WORN {
                    let text = match library.all_worn {
                        true => "Show fewer".to_owned(),
                        false => format!("Show all {}", section.count),
                    };
                    let right = pos2(row.right() - SIDE, left.y);
                    if look::link(ui, right, &text, look).clicked() {
                        library.all_worn = !library.all_worn;
                    }
                }
                let did = self.cards(ui, section.name, &section.themes, library, look);
                act = act.take().or(did);
            }
            ui.add_space(24.0 + self.changes.height);
        });
        act
    }

    /// The part that stays while the rest scrolls. Where it ends.
    fn header(&self, ui: &mut Ui, page: Rect, library: &mut Library, look: &Look) -> f32 {
        let (left, right) = (page.left() + SIDE, page.right() - SIDE);
        let narrow = page.width() < 640.0;
        let mut y = page.top() + 14.0;
        let title = line(ui, "Themes", 22.0, true, look.ink, 200.0);
        write(ui.painter(), pos2(left, y + 17.0), title);
        let tools = look::key_width(ui, "Set for a group") + 18.0;
        let set = match narrow {
            true => Rect::from_min_size(pos2(right - tools, y), vec2(tools, 34.0)),
            false => Rect::from_min_size(pos2(left, y + 46.0), vec2(tools, 34.0)),
        };
        let search = match narrow {
            true => Rect::from_min_max(pos2(left, y + 44.0), pos2(right, y + 78.0)),
            false => Rect::from_min_size(pos2(right - 280.0, y), vec2(280.0, 34.0)),
        };
        self.search(ui, search, library, look);
        if !self.board.apps.is_empty() {
            let kind = if library.setting { Key::On } else { Key::Plain };
            let button = look::key(ui, set, "", "Set for a group", kind, look);
            let ink = if library.setting {
                look.board
            } else {
                look.ink
            };
            let middle = set.center() - vec2(0.0, if library.setting { -0.5 } else { 1.5 });
            let text = line(ui, "Set for a group", 13.5, true, ink, tools);
            write(ui.painter(), pos2(set.left() + 12.0, middle.y), text);
            let end = pos2(set.right() - 17.0, middle.y);
            look::chevron(ui.painter(), end, ink, library.setting);
            if button.clicked() {
                library.setting = !library.setting;
                library.searched();
            }
        }
        y += 46.0;
        if narrow {
            y += 42.0;
        }
        let names = SHOWS.map(|(_, name)| name);
        let wide = names
            .iter()
            .map(|n| look::key_width(ui, n) - 2.0)
            .sum::<f32>()
            + 6.0;
        let segment = match narrow {
            true => Rect::from_min_max(pos2(left, y), pos2(right, y + 34.0)),
            false => Rect::from_min_size(pos2(right - wide, y), vec2(wide, 34.0)),
        };
        let now = SHOWS.iter().position(|(show, _)| *show == library.show);
        if let Some(i) = look::segment(ui, segment, &names, now.unwrap_or(0), look) {
            library.show = SHOWS[i].0;
            library.searched();
        }
        if library.setting {
            let at = match narrow {
                true => {
                    y += 40.0;
                    Rect::from_min_max(pos2(left, y), pos2(right, y + 26.0))
                }
                false => Rect::from_min_max(
                    pos2(set.right() + 14.0, y),
                    pos2(segment.left() - 10.0, y + 34.0),
                ),
            };
            self.status(ui, at, library, look);
        }
        y + if narrow && library.setting {
            32.0
        } else {
            44.0
        }
    }

    fn search(&self, ui: &mut Ui, at: Rect, library: &mut Library, look: &Look) {
        ui.painter().rect_filled(at, 9, look.rail);
        let edge = Stroke::new(1.0, look.line.gamma_multiply(0.6));
        ui.painter().rect_stroke(at, 9, edge, StrokeKind::Inside);
        let edit = TextEdit::singleline(&mut library.query)
            .id(Id::unique("search"))
            .hint_text("Search by name or color")
            .frame(eframe::egui::Frame::NONE)
            .align(eframe::egui::Align2::LEFT_CENTER)
            .desired_width(at.width() - 24.0);
        let field = ui.put(at.shrink2(vec2(12.0, 4.0)), edit);
        field.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::SearchInput, true, "Search themes");
            info.current_text_value = Some(library.query.clone());
            info
        });
        if field.has_focus() {
            ui.painter()
                .rect_stroke(at, 9, Stroke::new(2.0, look.accent), StrokeKind::Inside);
        }
        if field.changed() {
            library.searched();
        }
        let find = ui.input_mut(|i| i.consume_key(eframe::egui::Modifiers::COMMAND, Press::F));
        if find {
            field.request_focus();
        }
    }

    /// What the chosen group wears now.
    fn status(&self, ui: &Ui, at: Rect, library: &Library, look: &Look) {
        let Some(id) = library.whose.as_ref() else {
            return;
        };
        let Some(pair) = self.wears(id) else {
            let has = if self.is_one(id) { "has" } else { "have" };
            let text = format!("{} {has} {}", self.title(id), self.own(id));
            let text = line(ui, &text, 14.0, true, look.ink, at.width());
            write(ui.painter(), at.left_center(), text);
            return;
        };
        let does = match (self.changes.pairs.contains_key(id), self.is_one(id)) {
            (true, true) => "is trying",
            (true, false) => "are trying",
            (false, true) => "wears",
            (false, false) => "wear",
        };
        let painter = ui.painter().with_clip_rect(at.expand2(vec2(0.0, 4.0)));
        let mut left = at.left_center();
        let title = line(ui, &self.title(id), 14.0, true, look.ink, at.width() * 0.4);
        left.x += write(&painter, left, title) + 5.0;
        let does = line(ui, does, 14.0, false, look.ink, 90.0);
        left.x += write(&painter, left, does) + 14.0;
        if pair.light == pair.dark {
            look::sun(&painter, left, look.ink);
            look::moon(&painter, left + vec2(18.0, 0.0), look.ink, look.board);
            left.x += 31.0;
            let name = line(ui, &pair.name(), 14.0, true, look.ink, at.right() - left.x);
            write(&painter, left, name);
            return;
        }
        for (theme, dark) in [(&pair.light, false), (&pair.dark, true)] {
            match dark {
                true => look::moon(&painter, left + vec2(2.0, 0.0), look.ink, look.board),
                false => look::sun(&painter, left, look.ink),
            }
            left.x += 13.0;
            let half = (at.right() - left.x - 14.0) / if dark { 1.0 } else { 2.0 };
            if half < 20.0 {
                break;
            }
            let name = line(ui, &theme.name, 14.0, true, look.ink, half);
            left.x += write(&painter, left, name) + 19.0;
        }
    }

    /// "Who is it for?"
    fn whose(&self, ui: &mut Ui, library: &mut Library, look: &Look) {
        let width = ui.available_width();
        let top = ui.allocate_exact_size(vec2(width, 34.0), Sense::hover()).0;
        let left = top.left_center() + vec2(SIDE, 0.0);
        let text = line(ui, "Who is it for?", 15.0, true, look.ink, 200.0);
        let used = write(ui.painter(), left, text);
        let how = "Then click a theme's name for both modes, or one half for just that mode.";
        let room = width - SIDE * 2.0 - used - 70.0;
        let whole = line(ui, how, 13.0, false, look.quiet, room);
        let right = pos2(top.right() - SIDE, top.center().y);
        if look::link(ui, right, "Hide", look).clicked() {
            library.setting = false;
            library.settled();
        }
        if whole.elided {
            // Under it, on as many lines as it takes.
            let area = ui.available_rect_before_wrap();
            let color = look.quiet;
            let font = eframe::egui::FontId::proportional(13.0);
            let how = ui
                .painter()
                .layout(how.to_owned(), font, color, width - SIDE * 2.0);
            let height = how.size().y;
            ui.painter().galley(area.min + vec2(SIDE, -2.0), how, color);
            ui.add_space(height + 4.0);
        } else {
            write(ui.painter(), left + vec2(used + 11.0, 0.5), whole);
        }
        ui.add_space(6.0);
        let start = ui.cursor().min.y;
        let mut rows: Vec<Vec<(String, Vec2)>> = vec![Vec::new()];
        let mut used = 0.0;
        for id in self.in_order() {
            let size = self.who_size(ui, &id, width - SIDE * 2.0);
            if used > 0.0 && used + size.x > width - SIDE * 2.0 {
                rows.push(Vec::new());
                used = 0.0;
            }
            used += size.x + 11.0;
            if let Some(row) = rows.last_mut() {
                row.push((id, size));
            }
        }
        let mut y = start;
        for row in rows {
            let tall = row.iter().map(|(_, size)| size.y).fold(0.0, f32::max);
            let mut x = top.left() + SIDE;
            for (id, size) in row {
                let at = Rect::from_min_size(pos2(x, y + tall - size.y), size);
                if self.who(ui, &id, at, library, look).clicked() {
                    library.whose = Some(id);
                    library.settled();
                }
                x += size.x + 11.0;
            }
            y += tall + 11.0;
        }
        ui.add_space(y - start);
    }

    fn who_size(&self, ui: &Ui, id: &str, most: f32) -> Vec2 {
        let title = self.title(id);
        let wide = |size| {
            line(ui, &title, size, true, eframe::egui::Color32::WHITE, 240.0)
                .size()
                .x
        };
        if self.board.group(id).is_none() {
            return vec2((wide(12.5) + 38.0).max(92.0), 58.0);
        }
        let apps = self.board.members(id).count();
        let fit = ((most - 40.0) / 42.0) as usize;
        let more = if apps > fit { 26.0 } else { 0.0 };
        let tiles = apps.min(fit) as f32 * 42.0 + 8.0 + more;
        vec2(tiles.max(wide(12.5) + 32.0), 78.0)
    }

    fn who(&self, ui: &Ui, id: &str, at: Rect, library: &Library, look: &Look) -> Response {
        let response = ui.interact(at, ui.scope_id().with(("who", id)), Sense::click());
        let chosen = library.whose.as_deref() == Some(id);
        let title = self.title(id);
        let name = format!("For {title}");
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, chosen, &name));
        reveal(ui, &response, at);
        let group = self.board.group(id).is_some();
        let (fill, side, ink) = match chosen {
            true => (look.accent, look.accent_side, look.on_accent),
            false => (look.plate, look.side, look.ink),
        };
        let painter = ui.painter();
        let mut body = at.with_max_y(at.bottom() - 4.0);
        let mut corners = CornerRadius::same(10);
        if group {
            let name = line(ui, &title, 12.5, true, ink, at.width() - 20.0);
            let tab = Rect::from_min_size(at.min, vec2(name.size().x + 20.0, 24.0));
            let round = CornerRadius {
                nw: 8,
                ne: 8,
                sw: 0,
                se: 0,
            };
            painter.rect_filled(tab, round, fill);
            write(painter, tab.min + vec2(10.0, 11.0), name);
            body.min.y += 20.0;
            corners.nw = 0;
        }
        painter.rect_filled(body.translate(vec2(0.0, 4.0)), 10, side);
        painter.rect_filled(body, corners, fill);
        if response.hovered() && !chosen {
            painter.rect_stroke(
                body,
                corners,
                Stroke::new(2.0, look.accent),
                StrokeKind::Inside,
            );
        }
        let pair = self.wears(id);
        let apps = self.apps_of(id);
        let tile = |x: f32, width: f32| {
            let area = Rect::from_min_size(pos2(x, body.top() + 6.0), vec2(width, 24.0));
            look::worn(painter, area, pair.as_ref(), look);
            area
        };
        let face = |ui: &Ui, middle: Pos2, app: &str| {
            if chosen {
                // The plate may be the same accent.
                let behind = Rect::from_center_size(middle, Vec2::splat(21.0));
                painter.rect_filled(behind, 7, look.on_accent);
            }
            let colors = look::face(pair.as_ref(), look.appearance, look);
            letter(ui, painter, middle, 17.0, app, colors);
        };
        if group {
            let fit = ((at.width() - 8.0) / 42.0) as usize;
            for (i, app) in apps.iter().take(fit).enumerate() {
                let area = tile(body.left() + 6.0 + i as f32 * 42.0, 38.0);
                let badge = area.left_bottom() + vec2(8.5, 12.0);
                face(ui, badge, app);
            }
            if apps.len() > fit {
                let more = format!("+{}", apps.len() - fit);
                let at = pos2(body.right() - 26.0, body.top() + 18.0);
                write(painter, at, line(ui, &more, 12.0, true, ink, 26.0));
            }
        } else {
            let area = tile(body.left() + 6.0, body.width() - 12.0);
            let badge = area.left_bottom() + vec2(8.5, 12.0);
            face(ui, badge, &title);
            let name = line(ui, &title, 12.5, true, ink, body.width() - 34.0);
            write(painter, badge + vec2(13.0, 0.0), name);
        }
        if response.has_focus() {
            look::focus(painter, at.shrink(1.0), look);
        }
        response.on_hover_text(apps.join(", "))
    }

    fn nothing(&self, ui: &mut Ui, library: &mut Library, look: &Look) {
        let width = ui.available_width();
        let row = ui.allocate_exact_size(vec2(width, 170.0), Sense::hover()).0;
        let text = match (library.query.trim(), library.show) {
            ("", Show::InUse) => "No app is wearing a theme yet.".to_owned(),
            ("", _) => "Themes you make or add in your apps appear here.".to_owned(),
            (query, _) => format!("No theme matches \"{query}\". Try a color, like blue."),
        };
        let middle = row.center();
        let text = line(ui, &text, 14.5, false, look.ink, width - 40.0);
        write_middle(ui.painter(), middle - vec2(0.0, 24.0), text);
        let wide = look::key_width(ui, "Show all themes");
        let at = Rect::from_center_size(middle + vec2(0.0, 16.0), vec2(wide, 33.0));
        let name = "Show all themes";
        if look::key(ui, at, name, name, Key::Plain, look).clicked() {
            library.query.clear();
            library.show = Show::All;
            library.searched();
        }
    }

    /// A grid of themes. Only the ones in sight are drawn.
    fn cards(
        &self,
        ui: &mut Ui,
        section: &str,
        themes: &[&Theme],
        library: &mut Library,
        look: &Look,
    ) -> Option<Act> {
        let mut act = None;
        let width = ui.available_width() - SIDE * 2.0;
        let columns = (((width + GAP.x) / (CARD.x + GAP.x)) as usize).max(1);
        let card = (width + GAP.x) / columns as f32 - GAP.x;
        let rows = themes.len().div_ceil(columns);
        let height = rows as f32 * (CARD.y + GAP.y) - GAP.y + 6.0;
        let whole = vec2(ui.available_width(), height);
        let area = ui.allocate_exact_size(whole, Sense::hover()).0;
        // One more row each way, for the keyboard to reach.
        let seen = ui.clip_rect().expand2(vec2(0.0, CARD.y + GAP.y));
        ui.push_id(section, |ui| {
            for (i, theme) in themes.iter().enumerate() {
                let (column, row) = ((i % columns) as f32, (i / columns) as f32);
                let at = vec2(SIDE + column * (card + GAP.x), row * (CARD.y + GAP.y));
                let at = Rect::from_min_size(area.min + at, vec2(card, CARD.y));
                if at.intersects(seen) {
                    let did = self.card(ui, at, theme, library, look);
                    act = act.take().or(did);
                }
            }
        });
        act
    }

    /// The themes most like one, with the same modes.
    pub(super) fn like(
        &self,
        ui: &mut Ui,
        theme: &Theme,
        library: &mut Library,
        look: &Look,
    ) -> Option<Act> {
        let mut near = self.every();
        near.retain(|t| t.id != theme.id && only(t) == only(theme));
        near.sort_by(|a, b| apart(theme, a).total_cmp(&apart(theme, b)));
        near.truncate(4);
        self.cards(ui, "like", &near, library, look)
    }

    fn card(
        &self,
        ui: &mut Ui,
        at: Rect,
        theme: &Theme,
        library: &mut Library,
        look: &Look,
    ) -> Option<Act> {
        ui.push_id(&theme.id, |ui| {
            let mut act = None;
            let painter = ui.painter().clone();
            let face = at.with_max_y(at.bottom() - 5.0);
            let hovered = ui.rect_contains_pointer(at);
            painter.rect_filled(face.translate(vec2(0.0, 5.0)), 13, look.side);
            painter.rect_filled(face, 13, look.plate);
            if hovered {
                let edge = Stroke::new(1.5, look.line);
                painter.rect_stroke(face, 13, edge, StrokeKind::Inside);
            }
            let picture =
                Rect::from_min_size(face.min + vec2(7.0, 7.0), vec2(at.width() - 14.0, 98.0));
            let (light, dark) = picture.split_left_right_at_x(picture.center().x);
            let setting = library.setting && library.open.is_none();
            let whose = library.whose.as_ref().filter(|_| setting);
            let wears = whose.and_then(|id| self.wears(id));
            let on = |appearance| {
                let pair = wears.as_ref()?;
                (half(pair, appearance).id == theme.id).then_some(())
            };
            for (area, appearance) in [(light, Appearance::Light), (dark, Appearance::Dark)] {
                self.half(ui, area, theme, appearance, look);
                if !setting || !has(theme, appearance) {
                    continue;
                }
                let mode = match appearance {
                    Appearance::Light => "light",
                    Appearance::Dark => "dark",
                };
                let response = ui.interact(area, ui.scope_id().with(mode), Sense::click());
                let name = format!("{}, {mode} mode only", theme.name);
                let is_on = on(appearance).is_some();
                response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_on, &name));
                reveal(ui, &response, at);
                if response.hovered() && !is_on {
                    let edge = Stroke::new(2.0, look.accent.gamma_multiply(0.7));
                    painter.rect_stroke(area, 9, edge, StrokeKind::Inside);
                }
                if response.has_focus() {
                    look::focus(&painter, area.shrink(3.0), look);
                }
                if response.clicked()
                    && let Some(id) = whose
                {
                    act = Some(Act::PutOn {
                        id: id.clone(),
                        theme: Box::new(theme.clone()),
                        mode: Some(appearance),
                    });
                }
                response.on_hover_text(format!("Only for {mode} mode"));
            }
            let chosen = match (on(Appearance::Light), on(Appearance::Dark)) {
                (Some(()), Some(())) => Some(picture),
                (Some(()), None) => Some(light),
                (None, Some(())) => Some(dark),
                (None, None) => None,
            };
            if let Some(area) = chosen {
                let edge = Stroke::new(3.5, look.accent);
                painter.rect_stroke(area, 9, edge, StrokeKind::Outside);
            }

            let names = Rect::from_min_max(
                pos2(face.left() + 7.0, picture.bottom() + 4.0),
                pos2(face.right() - 7.0, picture.bottom() + 41.0),
            );
            // Without a group to set, the picture opens it as well.
            let reach = if setting { names } else { names.union(picture) };
            let response = ui.interact(reach, ui.scope_id().with("name"), Sense::click());
            let modes = match only(theme) {
                None => "light and dark mode",
                Some(Appearance::Light) => "light mode only",
                Some(Appearance::Dark) => "dark mode only",
            };
            let name = &theme.name;
            match setting {
                true => {
                    let label = match only(theme) {
                        // Its half has that name.
                        Some(_) => format!("{name}, for the mode it has"),
                        None => format!("{name}, {modes}"),
                    };
                    let all = chosen == Some(picture) || only(theme).is_some() && chosen.is_some();
                    response.widget_info(|| WidgetInfo::selected(Role::Button, true, all, &label));
                }
                false => {
                    let label = format!("Open {name}, {modes}");
                    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
                }
            }
            reveal(ui, &response, at);
            if response.hovered() && setting {
                painter.rect_filled(names, 7, look.board.gamma_multiply(0.7));
            }
            if response.has_focus() {
                look::focus(&painter, reach.shrink(3.0), look);
            }
            let room = names.width() - 8.0;
            let left = names.left() + 4.0;
            let text = line(ui, name, 14.5, true, look.ink, room);
            write(&painter, pos2(left, names.top() + 12.0), text);
            let text = line(ui, &self.by(theme), 12.5, false, look.quiet, room);
            write(&painter, pos2(left, names.top() + 30.0), text);
            if response.clicked() {
                match whose {
                    Some(id) => {
                        act = Some(Act::PutOn {
                            id: id.clone(),
                            theme: Box::new(theme.clone()),
                            mode: None,
                        });
                    }
                    None => library.open = Some(theme.clone()),
                }
            }

            let mut x = face.left() + 8.0;
            let y = face.bottom() - 36.0;
            let mut icon = |ui: &Ui, name: &str, draw: fn(&Painter, Pos2, _)| {
                let at = Rect::from_min_size(pos2(x, y), vec2(28.0, 28.0));
                x += 29.0;
                let button = look::icon_button(ui, at, name, look.quiet, look.plate, look, draw);
                reveal(ui, &button, at);
                button.clicked()
            };
            let (copies, link) = self.copies(theme);
            if icon(ui, &copies.0, look::copy_icon) {
                act = Some(Act::Copy(copies.1, copies.2));
            }
            if let Some((what, text, said)) = link
                && icon(ui, &what, look::share_icon)
            {
                act = Some(Act::Copy(text, said));
            }
            if setting && icon(ui, &format!("Open {name}"), look::open_icon) {
                library.open = Some(theme.clone());
            }
            let (text, label, kind) = match self.preview.as_ref().is_some_and(|t| t.id == theme.id)
            {
                true => ("Stop", format!("Stop previewing {name}"), Key::On),
                false => ("Preview", format!("Preview {name}"), Key::Plain),
            };
            let wide = look::key_width(ui, text);
            let key =
                Rect::from_min_size(pos2(face.right() - 8.0 - wide, y - 1.0), vec2(wide, 30.0));
            // On a card, what's a card's color elsewhere is the board's.
            let on_card = Look {
                plate: look.board,
                ..*look
            };
            let button = look::key(ui, key, text, &label, kind, &on_card);
            reveal(ui, &button, at);
            if button.clicked() {
                let theme = (kind == Key::Plain).then(|| Box::new(theme.clone()));
                act = Some(Act::Preview(theme));
            }
            act
        })
        .inner
    }

    /// Copying a theme, and a link to it. One without a code has no link.
    pub(super) fn copies(&self, theme: &Theme) -> (Copied, Option<Copied>) {
        let name = &theme.name;
        let Some(code) = self.now.settings.code(&theme.id) else {
            let json = (
                format!("Copy {name} as JSON"),
                theme.to_json(),
                format!("Copied {name} as JSON. You can import it in any app."),
            );
            return (json, None);
        };
        let shown = themespace::show_code(code);
        let copy = (
            format!("Copy the code of {name}, {shown}"),
            shown.clone(),
            format!("Copied {shown}, the code of {name}."),
        );
        let link = (
            format!("Copy a link to {name}"),
            theme_link(HOME, code),
            format!("Copied a link to {name}."),
        );
        (copy, Some(link))
    }

    /// One mode of a theme, with the apps that wear it.
    fn half(&self, ui: &Ui, area: Rect, theme: &Theme, appearance: Appearance, look: &Look) {
        let painter = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
        let (left, right) = look::halves(9);
        let (corners, mode) = match appearance {
            Appearance::Light => (left, "light"),
            Appearance::Dark => (right, "dark"),
        };
        let Some(c) = theme.colors(appearance) else {
            painter.rect_filled(area, corners, look.board);
            let mut x = area.left() - area.height();
            while x < area.right() {
                let line = [pos2(x, area.bottom()), pos2(x + area.height(), area.top())];
                painter.line_segment(line, Stroke::new(1.0, look.ink.gamma_multiply(0.09)));
                x += 9.0;
            }
            for (text, y) in [(format!("No {mode}"), -8.0), ("version".to_owned(), 8.0)] {
                let text = line(ui, &text, 12.5, false, look.quiet, area.width());
                write_middle(&painter, area.center() + vec2(0.0, y), text);
            }
            return;
        };
        painter.rect_filled(area, corners, color32(c.background));
        for (y, width, height, color) in [
            (14.0, 0.7, 5.0, c.foreground),
            (25.0, 0.46, 5.0, c.muted),
            (37.0, 0.34, 12.0, c.accent),
        ] {
            let bar =
                Rect::from_min_size(area.min + vec2(12.0, y), vec2(area.width() * width, height));
            painter.rect_filled(bar, height.min(8.0) / 2.0, color32(color));
        }
        let edge = Stroke::new(1.0, color32(c.foreground).gamma_multiply(0.12));
        painter.rect_stroke(area, corners, edge, StrokeKind::Inside);
        let ids = self.wearing(theme, appearance);
        let apps: Vec<_> = ids.iter().flat_map(|id| self.apps_of(id)).collect();
        if apps.is_empty() {
            return;
        }
        let fit = (((area.width() - 34.0) / 17.0) as usize).clamp(1, 4);
        let shown = if apps.len() > fit {
            fit - 1
        } else {
            apps.len()
        }
        .max(1);
        let more = apps.len() - shown;
        let width = 26.0 + shown as f32 * 17.0 + if more > 0 { 20.0 } else { 0.0 };
        let badge = Rect::from_min_size(area.left_bottom() + vec2(6.0, -30.0), vec2(width, 24.0));
        let (ink, back) = (color32(c.background), color32(c.foreground));
        painter.rect_filled(badge, 8, back);
        let mark = badge.left_center() + vec2(12.0, 0.0);
        match appearance {
            Appearance::Light => look::sun(&painter, mark, ink),
            Appearance::Dark => look::moon(&painter, mark - vec2(1.0, 0.0), ink, back),
        }
        let pair = Pair {
            light: theme.clone(),
            dark: theme.clone(),
        };
        for (i, app) in apps.iter().take(shown).enumerate() {
            let at = badge.left_center() + vec2(30.0 + i as f32 * 17.0, 0.0);
            painter.rect_filled(Rect::from_center_size(at, Vec2::splat(19.0)), 7, back);
            let colors = look::face(Some(&pair), appearance, look);
            letter(ui, &painter, at, 16.0, app, colors);
        }
        if more > 0 {
            let at = badge.left_center() + vec2(24.0 + shown as f32 * 17.0, 0.0);
            write(
                &painter,
                at,
                line(ui, &format!("+{more}"), 11.0, true, ink, 22.0),
            );
        }
    }
}

pub fn half(pair: &Pair, appearance: Appearance) -> &Theme {
    match appearance {
        Appearance::Light => &pair.light,
        Appearance::Dark => &pair.dark,
    }
}

/// Scrolls to something the keyboard reached.
fn reveal(ui: &Ui, response: &Response, at: Rect) {
    if response.gained_focus() {
        ui.scroll_to_rect(at.expand(12.0), None);
    }
}

/// An app's first letter, on its theme's accent.
pub fn letter(
    ui: &Ui,
    painter: &Painter,
    middle: Pos2,
    size: f32,
    app: &str,
    [ink, fill]: [Color32; 2],
) {
    let at = Rect::from_center_size(middle, Vec2::splat(size));
    if logo::draw(ui, painter, at, app) {
        return;
    }
    painter.rect_filled(at, size * 0.3, fill);
    let first = app.chars().next().unwrap_or(' ').to_uppercase().to_string();
    let first = line(ui, &first, size * 0.62, true, ink, size);
    write_middle(painter, middle, first);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_finds_names_and_then_colors() {
        let find = |id: &str| Theme::all().iter().find(|t| t.id == id).unwrap();
        assert_eq!(fits(find("nord"), "nor"), Some(0));
        assert_eq!(fits(find("dracula"), "purple"), Some(2));
        assert_eq!(fits(find("dracula"), "orange"), None);
        assert_eq!(fits(find("dracula"), "dracula purple"), Some(2));
        let colors = [
            (0xff0000, "red"),
            (0x5a3010, "brown"),
            (0xff9020, "orange"),
            (0xf0d020, "yellow"),
            (0x30c050, "green"),
            (0x20c0b0, "teal"),
            (0x4080f0, "blue"),
            (0x9060f0, "purple"),
            (0xf050b0, "pink"),
        ];
        for (color, word) in colors {
            assert_eq!(named(Color::hex(color)).unwrap()[0], word);
        }
        assert_eq!(named(Color::hex(0x2e3440)), None);
    }
}
