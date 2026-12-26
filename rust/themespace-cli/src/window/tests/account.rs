//! The account's page, with a website that keeps one account.
use std::{
    io::{BufRead as _, BufReader, Read as _, Write as _},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
};

use serde_json::{Value, json};

use super::*;

#[derive(Default)]
struct Kept {
    approved: bool,
    ended: bool,
    down: bool,
    /// The one theme it doesn't take.
    refuses: String,
    revision: u64,
    /// By ID.
    themes: Vec<(String, u64, Value)>,
    asked: Vec<String>,
}

/// The website.
#[derive(Clone)]
struct Site {
    address: String,
    kept: Arc<Mutex<Kept>>,
}

impl Site {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let site = Self {
            address: format!("http://{}", listener.local_addr().unwrap()),
            kept: Arc::default(),
        };
        let here = site.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                here.answer(stream.unwrap());
            }
        });
        site
    }

    fn answer(&self, mut stream: TcpStream) {
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let (mut first, mut length) = (String::new(), 0);
        reader.read_line(&mut first).unwrap();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let Some((name, value)) = line.trim().split_once(": ") else {
                break;
            };
            if name.eq_ignore_ascii_case("content-length") {
                length = value.parse().unwrap();
            }
        }
        let mut sent = vec![0; length];
        reader.read_exact(&mut sent).unwrap();
        let sent = serde_json::from_slice(&sent).unwrap_or_default();
        let ask = first.rsplit_once(' ').unwrap().0;
        let (status, body) = self.reply(ask, &sent);
        let body = body.to_string();
        let length = body.len();
        // A hub that was closed doesn't wait for it.
        let _ = write!(
            stream,
            "HTTP/1.1 {status} x\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
        );
    }

    fn reply(&self, ask: &str, sent: &Value) -> (u16, Value) {
        let mut kept = self.kept.lock().unwrap();
        kept.asked.push(ask.to_owned());
        let page = format!("{}/device?user_code=ABCDEFGH", self.address);
        match ask {
            "POST /api/auth/device/code" => (
                200,
                json!({ "device_code": "d", "user_code": "ABCDEFGH", "expires_in": 600,
                    "verification_uri_complete": page, "interval": 0 }),
            ),
            "POST /api/auth/device/token" => match kept.approved {
                true => (200, json!({ "access_token": "mine" })),
                false => (400, json!({ "error": "authorization_pending" })),
            },
            "DELETE /api/session" => (200, json!({ "ok": true })),
            _ if kept.ended => (401, json!({ "error": "Sign in again." })),
            _ if kept.down => (503, json!({})),
            "GET /api/session" => (200, json!({ "user": { "id": "a", "displayName": "Ada" } })),
            "GET /api/library" => {
                let items = kept.themes.iter().map(|(_, revision, theme)| {
                    json!({ "kind": "theme", "revision": revision, "item": theme,
                        "sharing": { "code": "KQMXHTZR", "access": "private" } })
                });
                let items: Vec<_> = items.collect();
                (200, json!({ "owner": "a", "items": items }))
            }
            _ => {
                let id = ask.strip_prefix("PUT /api/library/theme/").unwrap();
                if id == kept.refuses {
                    let why = "You can keep 200 presets. Delete one to make room.";
                    return (409, json!({ "error": why }));
                }
                let found = kept.themes.iter().position(|(i, ..)| i == id);
                let revision = found.map(|i| kept.themes[i].1);
                if sent["revision"].as_u64() != revision {
                    let why = "This preset changed somewhere else.";
                    return (409, json!({ "error": why }));
                }
                (200, json!({ "revision": kept.put(sent["item"].clone()) }))
            }
        }
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, Kept> {
        self.kept.lock().unwrap()
    }

    /// The names of the themes online.
    fn names(&self) -> Vec<String> {
        let kept = self.kept();
        let name = |t: &(String, u64, Value)| t.2["name"].as_str().unwrap().to_owned();
        kept.themes.iter().map(name).collect()
    }

    fn open(&self, desk: &Desk) -> Harness<'static, Window> {
        self.open_at(desk, vec2(1100.0, 750.0))
    }

    fn open_at(&self, desk: &Desk, size: egui::Vec2) -> Harness<'static, Window> {
        let mut h = Desk::show(desk.window_of(&self.address), size);
        click(&mut h, "Account");
        h
    }

    /// With someone signed in, and everything saved that can be.
    fn signed_in(&self, desk: &Desk) -> Harness<'static, Window> {
        self.kept().approved = true;
        let mut h = self.open(desk);
        click(&mut h, "Sign in with your browser");
        until(&mut h, "in your account.");
        h
    }
}

impl Kept {
    fn put(&mut self, theme: Value) -> u64 {
        self.revision += 1;
        let id = theme["id"].as_str().unwrap().to_owned();
        self.themes.retain(|(i, ..)| *i != id);
        self.themes.push((id, self.revision, theme));
        self.revision
    }
}

fn mine(id: &str, name: &str) -> Theme {
    let mut theme = Theme::all()[10].clone();
    theme.id = id.to_owned();
    theme.name = name.to_owned();
    theme
}

fn online(id: &str, name: &str) -> Value {
    serde_json::to_value(mine(id, name)).unwrap()
}

impl Desk {
    /// Adds or changes a theme in an app.
    fn make(&mut self, app: &str, theme: Theme) {
        let (_, hub, settings) = self.apps.iter_mut().find(|(n, ..)| *n == app).unwrap();
        settings.insert(theme, None);
        hub.sync(settings).unwrap();
    }

    fn themes(&mut self, app: &str) -> Vec<String> {
        let (_, hub, settings) = self.apps.iter_mut().find(|(n, ..)| *n == app).unwrap();
        hub.sync(settings).unwrap();
        let names = settings.added().iter().map(|a| a.theme.name.clone());
        names.collect()
    }
}

/// Waits for the page to say it.
fn until(h: &mut Harness<'_, Window>, text: &str) {
    let start = Instant::now();
    while !(says(h, text) && h.state().account.is_calm()) {
        assert!(start.elapsed() < Duration::from_secs(10), "never: {text}");
        thread::sleep(Duration::from_millis(5));
        h.step();
    }
    h.run();
}

fn check(h: &mut Harness<'_, Window>) {
    click(h, "Check now");
    until(h, "Checked just now");
}

#[test]
fn it_asks_for_nothing_until_someone_signs_in() {
    let (desk, site) = (Desk::new(&[("Mail", "nord")]), Site::new());
    let mut h = site.open(&desk);
    assert!(says(&h, "You're not signed in"));
    for page in ["Themes", "Board", "Account"] {
        click(&mut h, page);
    }
    assert!(site.kept().asked.is_empty());
}

#[test]
fn signing_in_brings_themes_and_saves_the_ones_here() {
    let (mut desk, site) = (Desk::new(&[("Mail", "nord")]), Site::new());
    desk.make("Mail", mine("here", "Here"));
    site.kept().put(online("there", "There"));
    let mut h = site.open(&desk);
    click(&mut h, "Sign in with your browser");
    let start = Instant::now();
    while !says(&h, "ABCD-EFGH") {
        assert!(start.elapsed() < Duration::from_secs(10));
        h.step();
    }
    h.get_by_label("Copy link").click();
    while copied(&h).is_none() {
        assert!(start.elapsed() < Duration::from_secs(10));
        h.step();
    }
    assert!(copied(&h).unwrap().ends_with("/device?user_code=ABCDEFGH"));
    site.kept().approved = true;
    until(&mut h, "2 themes in your account.");
    assert!(says(&h, "Ada"));
    assert_eq!(site.names(), ["There", "Here"]);
    assert_eq!(desk.themes("Mail"), ["Here", "There"]);

    // It's still signed in, and has nothing more to do, when it's opened again.
    drop(h);
    let puts = |site: &Site| {
        let kept = site.kept();
        kept.asked.iter().filter(|a| a.starts_with("PUT")).count()
    };
    let mut h = site.open(&desk);
    until(&mut h, "2 themes in your account.");
    assert_eq!(puts(&site), 1);

    click(&mut h, "Sign out");
    assert!(says(&h, "You're not signed in"));
    assert_eq!(desk.themes("Mail"), ["Here", "There"]);
    drop(h);
    assert!(says(&site.open(&desk), "You're not signed in"));
}

#[test]
fn cancelling_leaves_nobody_signed_in() {
    let (desk, site) = (Desk::new(&[("Mail", "nord")]), Site::new());
    let mut h = site.open(&desk);
    click(&mut h, "Sign in with your browser");
    let start = Instant::now();
    while !says(&h, "ABCD-EFGH") {
        assert!(start.elapsed() < Duration::from_secs(10));
        h.step();
    }
    click(&mut h, "Cancel");
    site.kept().approved = true;
    // Long enough for a question that was on its way.
    thread::sleep(Duration::from_millis(1500));
    h.run();
    assert!(says(&h, "Sign in with your browser"));
    drop(h);
    assert!(says(&site.open(&desk), "You're not signed in"));
}

#[test]
fn it_opens_the_right_pages() {
    thread_local! {
        static OPENED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let (desk, site) = (Desk::new(&[("Mail", "nord")]), Site::new());
    let mut h = site.open(&desk);
    h.state_mut().account.browse = |page| OPENED.with_borrow_mut(|all| all.push(page.to_owned()));
    click(&mut h, "Sign in with your browser");
    let start = Instant::now();
    while !says(&h, "ABCD-EFGH") {
        assert!(start.elapsed() < Duration::from_secs(10));
        h.step();
    }
    h.get_by_label("Open the page again").click();
    while OPENED.with_borrow(Vec::len) < 2 {
        assert!(start.elapsed() < Duration::from_secs(10));
        h.step();
    }
    site.kept().approved = true;
    until(&mut h, "in your account.");
    click(&mut h, "Your account online");
    let device = format!("{}/device?user_code=ABCDEFGH", site.address);
    let account = format!("{}/account", site.address);
    assert_eq!(OPENED.take(), [device.clone(), device, account]);
}

#[test]
fn a_theme_made_in_an_app_is_saved_by_itself() {
    let (mut desk, site) = (Desk::new(&[("Mail", "nord")]), Site::new());
    let mut h = site.signed_in(&desk);
    desk.make("Mail", mine("new", "New"));
    let start = Instant::now();
    while site.names() != ["New"] {
        assert!(start.elapsed() < Duration::from_secs(15));
        thread::sleep(Duration::from_millis(20));
        h.step();
    }
}

#[test]
fn a_theme_changed_on_both_sides_waits_for_a_choice() {
    for (choice, name) in [
        ("Keep the Mine here", "Mine"),
        ("Keep the Mine online", "Theirs"),
    ] {
        let (mut desk, site) = (Desk::new(&[("Mail", "nord")]), Site::new());
        desk.make("Mail", mine("a", "First"));
        let mut h = site.signed_in(&desk);
        site.kept().put(online("a", "Theirs"));
        let (_, hub, settings) = &mut desk.apps[0];
        settings.remove("a");
        settings.insert(mine("a", "Mine"), None);
        hub.sync(settings).unwrap();
        h.run();
        check(&mut h);
        assert!(says(&h, "Mine is different here and online"));
        assert_eq!(site.names(), ["Theirs"]);
        assert_eq!(desk.themes("Mail"), ["Mine"]);
        click(&mut h, choice);
        until(&mut h, "Checked just now");
        assert!(!says(&h, "is different"));
        assert_eq!(site.names(), [name]);
        assert_eq!(desk.themes("Mail"), [name]);
    }
}

#[test]
fn it_says_which_theme_could_not_be_saved_and_saves_the_rest() {
    let (mut desk, site) = (Desk::new(&[("Mail", "nord")]), Site::new());
    desk.make("Mail", mine("full", "Full"));
    desk.make("Mail", mine("fine", "Fine"));
    site.kept().refuses = "full".to_owned();
    let mut h = site.signed_in(&desk);
    assert_eq!(site.names(), ["Fine"]);
    until(&mut h, "Full couldn't be saved");
    assert!(says(&h, "Delete one to make room"));
}

#[test]
fn one_deleted_online_stays_here_until_it_is_saved_again() {
    let (mut desk, site) = (Desk::new(&[("Mail", "nord")]), Site::new());
    desk.make("Mail", mine("a", "One"));
    let mut h = site.signed_in(&desk);
    site.kept().themes.clear();
    check(&mut h);
    assert!(says(&h, "1 theme is only here"));
    assert!(site.names().is_empty());
    assert_eq!(desk.themes("Mail"), ["One"]);
    click(&mut h, "Save to your account");
    until(&mut h, "1 theme in your account.");
    assert!(!says(&h, "only here"));
    assert_eq!(site.names(), ["One"]);
}

#[test]
fn it_says_when_it_could_not_check_and_when_the_sign_in_ended() {
    let (mut desk, site) = (Desk::new(&[("Mail", "nord")]), Site::new());
    desk.make("Mail", mine("a", "One"));
    let mut h = site.signed_in(&desk);
    site.kept().down = true;
    click(&mut h, "Check now");
    until(&mut h, "Couldn't sync");
    site.kept().down = false;
    click(&mut h, "Try again");
    until(&mut h, "Checked just now");
    site.kept().ended = true;
    click(&mut h, "Check now");
    until(&mut h, "Your ThemeSpace sign-in ended.");
    assert!(says(&h, "You're not signed in"));
    assert_eq!(desk.themes("Mail"), ["One"]);
}

#[test]
fn files_bring_themes_without_an_account() {
    let mut desk = Desk::new(&[("Mail", "nord")]);
    desk.make("Mail", mine("a", "One"));
    let file = desk.apps[0].2.export();
    let mut other = Desk::new(&[("Notes", "nord")]);
    let mut h = other.open(1100.0);
    h.state_mut().import(&file);
    h.run();
    assert!(says(&h, "Added 1 theme."));
    assert_eq!(other.themes("Notes"), ["One"]);
    h.state_mut().import(&file);
    h.run();
    assert!(says(&h, "You have those already."));
    h.state_mut().import(&mine("b", "Two").to_json());
    h.state_mut().import("KQMX-HTZR");
    h.run();
    assert!(says(&h, "That file isn't a theme."));
    h.state_mut().import(&file);
    h.state_mut().import("a shopping list");
    h.run();
    assert!(says(&h, "That file isn't a theme."));
    assert_eq!(other.themes("Notes"), ["One", "Two"]);
}

/// `SHOTS=<folder> cargo test -p themespace-cli pictures -- --ignored`
#[test]
#[ignore = "draws pictures to look at"]
fn account_pictures() {
    let out = PathBuf::from(std::env::var("SHOTS").unwrap());
    let save = |h: &mut Harness<'static, Window>, name: &str| {
        let image = h.render().unwrap();
        image.save(out.join(format!("account-{name}.png"))).unwrap();
    };
    let mut desk = Desk::new(&[("Marrow Mail", "nord"), ("Notes", "dracula")]);
    for (id, name) in [("dusk", "Dusk"), ("harbor", "Harbor"), ("full", "Moss")] {
        desk.make("Notes", mine(id, name));
    }
    let site = Site::new();
    let small = vec2(400.0, 750.0);
    let code = |h: &mut Harness<'static, Window>| {
        click(h, "Sign in with your browser");
        while !says(h, "ABCD-EFGH") {
            h.step();
        }
        h.run();
    };
    let mut h = site.open(&desk);
    save(&mut h, "out");
    click(&mut h, "Dark hub");
    save(&mut h, "out-light");
    click(&mut h, "Dark hub");
    code(&mut h);
    save(&mut h, "code");
    drop(h);
    let mut h = site.open_at(&desk, small);
    save(&mut h, "out-narrow");
    code(&mut h);
    save(&mut h, "code-narrow");
    drop(h);
    let mut h = site.signed_in(&desk);
    save(&mut h, "in");
    let over = h.get_by_label("Check now").rect().center();
    h.event(Event::PointerMoved(over));
    h.run();
    save(&mut h, "in-over");
    site.kept().themes.retain(|(id, ..)| id != "dusk");
    site.kept().put(online("harbor", "Harbor at night"));
    site.kept().refuses = "extra".to_owned();
    let (_, hub, settings) = &mut desk.apps[1];
    settings.remove("harbor");
    let mut day = Theme::all()[20].clone();
    day.id = "harbor".to_owned();
    day.name = "Harbor by day".to_owned();
    settings.insert(day, None);
    settings.insert(mine("extra", "Extra"), None);
    hub.sync(settings).unwrap();
    h.run();
    check(&mut h);
    until(&mut h, "Extra couldn't be saved");
    save(&mut h, "attention");
    click(&mut h, "Dark hub");
    save(&mut h, "attention-light");
    drop(h);
    let mut h = site.open_at(&desk, small);
    until(&mut h, "Extra couldn't be saved");
    save(&mut h, "attention-narrow");
    site.kept().down = true;
    click(&mut h, "Check now");
    until(&mut h, "Couldn't sync");
    save(&mut h, "down-narrow");
    site.kept().down = false;
    site.kept().ended = true;
    click(&mut h, "Try again");
    until(&mut h, "sign-in ended");
    save(&mut h, "ended-narrow");
}
