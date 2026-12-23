use std::{
    fs,
    io::{BufRead as _, BufReader, Read as _, Write as _},
    net::TcpListener,
    path::PathBuf,
    thread,
};

use themespace::{
    Theme,
    online::{self, Asked, Login, Opened, SignIn},
};

/// What was asked: the method and path, and the token if one came along.
type Asks = Vec<(String, Option<String>)>;

/// Gives each answer once. `SERVER` in one becomes this server's address.
fn server(answers: Vec<(u16, String)>) -> (String, thread::JoinHandle<Asks>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let here = address.clone();
    let asked = thread::spawn(move || {
        let mut asks = Vec::new();
        for (status, body) in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let (mut first, mut token, mut length) = (String::new(), None, 0);
            reader.read_line(&mut first).unwrap();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let Some((name, value)) = line.trim().split_once(": ") else {
                    break;
                };
                match name.to_ascii_lowercase().as_str() {
                    "authorization" => token = Some(value.to_owned()),
                    "content-length" => length = value.parse().unwrap(),
                    _ => {}
                }
            }
            let mut sent = vec![0; length];
            reader.read_exact(&mut sent).unwrap();
            let mut ask = first.rsplit_once(' ').unwrap().0.to_owned();
            let sent: serde_json::Value = serde_json::from_slice(&sent).unwrap_or_default();
            if let Some(app) = sent["scope"].as_str() {
                ask += &format!(" as {app}");
            }
            asks.push((ask, token));
            let body = body.replace("SERVER", &here);
            write!(
                stream,
                "HTTP/1.1 {status} x\r\nContent-Length: {}\r\nConnection: close\r\nLocation: http://127.0.0.1:1/\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
        asks
    });
    (address, asked)
}

fn code(page: &str) -> (u16, String) {
    let body = format!(
        r#"{{"device_code":"d","user_code":"ABCDEFGH","verification_uri_complete":"{page}","expires_in":600,"interval":0}}"#
    );
    (200, body)
}
fn no(error: &str) -> (u16, String) {
    (400, format!(r#"{{"error":"{error}"}}"#))
}
fn yes(token: &str) -> (u16, String) {
    (200, format!(r#"{{"access_token":"{token}"}}"#))
}
fn file(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("themespace-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    folder.join("config").join("auth.json")
}
/// Asks until there's an answer.
fn finish(mut waiting: SignIn, file: &std::path::Path) -> Result<Login, String> {
    loop {
        match waiting.ask(file) {
            Asked::NotYet(next) => waiting = next,
            Asked::Approved(login) => return Ok(login),
            Asked::Stopped(_, error) => return Err(error.to_string()),
        }
    }
}

#[test]
fn approving_signs_in_and_the_token_opens_a_private_code() {
    let nord = &Theme::all()[10];
    let theme = format!(r#"{{"code":"KQMXHTZR","theme":{}}}"#, nord.to_json());
    let (address, asked) = server(vec![
        code("SERVER/device?user_code=ABCDEFGH"),
        no("authorization_pending"),
        (502, "<html>".to_owned()),
        yes("first-Token_1"),
        (200, r#"{"user":{"id":"a","displayName":"Ada"}}"#.to_owned()),
        (200, theme),
        code("SERVER/device?user_code=ABCDEFGH"),
        yes("second"),
        (503, "{}".to_owned()),
        (200, r#"{"ok":true}"#.to_owned()),
        (200, r#"{"ok":true}"#.to_owned()),
    ]);
    let file = file("approved");
    assert_eq!(Login::load(&file, &address), None);

    let waiting = SignIn::start(&format!("{address}/"), "Notebook").unwrap();
    assert_eq!(waiting.code(), "ABCD-EFGH");
    assert_eq!(
        waiting.page(),
        format!("{address}/device?user_code=ABCDEFGH")
    );
    assert_eq!(
        format!("http://{}", waiting.address()),
        format!("{address}/device")
    );
    let login = finish(waiting, &file).unwrap();
    assert_eq!(login.name(), Some("Ada"));
    assert_eq!(Login::load(&file, &address), Some(login.clone()));
    assert!(!format!("{login:?}").contains("Token"), "never printed");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode =
            |path: &std::path::Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&file), mode(file.parent().unwrap())), (0o600, 0o700));
    }
    assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);

    let opened = online::by_code(&address, "kqmx-htzr", Some(&login)).unwrap();
    assert!(matches!(opened, Opened::Theme(found) if found.theme == *nord));

    // Signing in again ends the earlier sign-in, and signing out the new one.
    let login = finish(SignIn::start(&address, "Notebook").unwrap(), &file).unwrap();
    assert_eq!(login.name(), None, "it's signed in all the same");
    assert!(login.sign_out(&file), "it ended there too");
    assert!(!file.exists());

    let token = |name: &str| Some(format!("Bearer {name}"));
    let (ask, wait) = (
        "POST /api/auth/device/code as Notebook",
        "POST /api/auth/device/token",
    );
    let expected = [
        (ask, None),
        (wait, None),
        (wait, None),
        (wait, None),
        ("GET /api/session", token("first-Token_1")),
        ("GET /api/codes/KQMXHTZR", token("first-Token_1")),
        (ask, None),
        (wait, None),
        ("GET /api/session", token("second")),
        ("DELETE /api/session", token("first-Token_1")),
        ("DELETE /api/session", token("second")),
    ];
    assert_eq!(
        asked.join().unwrap(),
        expected.map(|(a, t)| (a.to_owned(), t))
    );
}

#[test]
fn each_app_keeps_its_own_sign_in() {
    // This test's program is called sign_in and a hash.
    let name = online::app_name();
    assert!(name.starts_with("sign_in"), "{name}");
    let file = Login::file().unwrap();
    assert!(
        file.ends_with(format!("themespace/apps/{name}.json")),
        "{file:?}"
    );
}

#[test]
fn it_says_why_a_sign_in_stopped() {
    for (error, says) in [
        ("access_denied", "turned the sign-in down"),
        ("expired_token", "run out"),
        ("invalid_grant", "run out"),
    ] {
        let (address, asked) = server(vec![code("SERVER/device"), no(error)]);
        let file = file(error);
        let stopped = finish(SignIn::start(&address, "Notebook").unwrap(), &file).unwrap_err();
        assert!(stopped.contains(says), "{stopped}");
        assert!(!file.exists());
        asked.join().unwrap();
    }
    let refused = |answer| {
        SignIn::start(&server(vec![answer]).0, "Notebook")
            .unwrap_err()
            .to_string()
    };
    assert!(refused((503, "{}".to_owned())).contains("couldn't answer"));
    assert!(refused((302, String::new())).contains("couldn't answer"));
    for page in [
        "https://evil.example/device",
        "SERVER.evil.example/device",
        "SERVER@evil.example/",
    ] {
        assert!(refused(code(page)).contains("can't read"), "{page}");
    }
    // The website names the command itself, so it doesn't say what it is.
    let (address, asked) = server(vec![code("SERVER/device")]);
    SignIn::for_command(&address).unwrap();
    assert_eq!(asked.join().unwrap()[0].0, "POST /api/auth/device/code");
    let nobody = SignIn::start("http://127.0.0.1:1", "Notebook")
        .unwrap_err()
        .to_string();
    assert!(nobody.contains("Couldn't reach"));
}

#[test]
fn an_ended_sign_in_is_told_apart_from_a_missing_theme() {
    let missing = || (404, "{}".to_owned());
    let (address, asked) = server(vec![
        missing(),
        (200, r#"{"user":null}"#.to_owned()),
        missing(),
        (200, r#"{"user":{"id":"a"}}"#.to_owned()),
        missing(),
    ]);
    let file = file("ended");
    let keep = |server: &str| {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, format!(r#"{{"server":"{server}","token":"t"}}"#)).unwrap();
    };
    // The command line writes the same file.
    keep(&address);
    let login = Login::load(&file, &address).unwrap();
    let open = |login| online::by_code(&address, "KQMXHTZR", login).unwrap();
    assert_eq!(open(Some(&login)), Opened::SignInEnded);
    assert_eq!(open(Some(&login)), Opened::Nothing);
    // A sign-in for another server stays home.
    keep("https://themespace.app");
    assert_eq!(Login::load(&file, &address), None);
    let other = Login::load(&file, online::SERVER).unwrap();
    assert_eq!(open(Some(&other)), Opened::Nothing);
    let asks = asked.join().unwrap();
    assert_eq!(asks[4], ("GET /api/codes/KQMXHTZR".to_owned(), None));
}

#[test]
fn the_accounts_themes_can_be_listed() {
    let nord = &Theme::all()[10];
    let item = |kind: &str, code: &str, access: &str| {
        let theme = nord.to_json();
        format!(
            r#"{{"kind":"{kind}","item":{theme},"sharing":{{"code":"{code}","access":"{access}"}}}}"#
        )
    };
    let items = [
        item("theme", "KQMXHTZR", "private"),
        item("fonts", "KQMXHTZS", "private"),
        item("theme", "KQMXHTZT", "public"),
    ];
    let (address, asked) = server(vec![
        (
            200,
            format!(r#"{{"owner":"a","items":[{}]}}"#, items.join(",")),
        ),
        (401, r#"{"error":"Sign in."}"#.to_owned()),
    ]);
    let file = file("library");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, format!(r#"{{"server":"{address}","token":"mine"}}"#)).unwrap();
    let login = Login::load(&file, &address).unwrap();
    let found = online::saved(&login).unwrap().unwrap();
    let found: Vec<_> = found.iter().map(|f| (f.code.as_str(), f.private)).collect();
    assert_eq!(found, [("KQMXHTZR", true), ("KQMXHTZT", false)]);
    assert_eq!(online::saved(&login).unwrap(), None, "it has ended");
    let ask = (
        "GET /api/library".to_owned(),
        Some("Bearer mine".to_owned()),
    );
    assert_eq!(asked.join().unwrap(), [ask.clone(), ask]);

    let mut settings = themespace::Settings::default();
    let mut mine = nord.clone();
    mine.name = "Mine".to_owned();
    let id = settings.insert_found(online::Found {
        theme: mine,
        code: "KQMXHTZR".to_owned(),
        private: true,
    });
    assert_eq!(settings.code(&id), Some("KQMXHTZR"));
    assert!(settings.added()[0].private);
}

#[test]
fn the_hub_saves_themes_to_the_account() {
    use themespace::online::account::{self, Known, Saved};
    let library = |items: &str| (200, format!(r#"{{"owner":"a","items":[{items}]}}"#));
    let no = |status: u16, why: &str| (status, format!(r#"{{"error":"{why}"}}"#));
    let (address, asked) = server(vec![
        code("SERVER/device"),
        library(""),
        (200, r#"{"revision":7}"#.to_owned()),
        no(409, "This preset changed somewhere else."),
        no(409, "You can keep 200 presets. Delete one to make room."),
        no(401, "Sign in again."),
        no(503, "Down."),
        library(r#"{"kind":"theme","revision":1,"item":{"from":"the future"}}"#),
        no(401, "Sign in again."),
    ]);
    SignIn::for_hub(&address).unwrap();
    let file = file("saves");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, format!(r#"{{"server":"{address}","token":"mine"}}"#)).unwrap();
    let login = Login::load(&file, &address).unwrap();
    let mut settings = themespace::Settings::default();
    let mut mine = Theme::all()[10].clone();
    mine.id = "mine".to_owned();
    settings.insert(mine, None);
    let online = account::account(&login).unwrap().unwrap();
    let met = Known::default().meet(&mut settings, &online);
    let save = || account::save(&login, &met.unsaved[0]);
    assert_eq!(save(), Ok(Saved::Yes(7)));
    assert_eq!(save(), Ok(Saved::ChangedOnline));
    assert!(matches!(save(), Ok(Saved::Refused(why)) if why.0.contains("200")));
    assert_eq!(save(), Ok(Saved::SignInEnded));
    assert!(save().unwrap_err().0.contains("couldn't answer"));
    // One it can't read isn't taken for one that was deleted.
    assert!(account::account(&login).is_err());
    assert!(account::account(&login).unwrap().is_none());
    let put = (
        "PUT /api/library/theme/mine".to_owned(),
        Some("Bearer mine".to_owned()),
    );
    assert_eq!(asked.join().unwrap()[2], put);
}
