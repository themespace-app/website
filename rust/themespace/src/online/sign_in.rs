use std::{
    env, fmt, fs,
    io::Write as _,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

use serde_json::{Value, json};

use super::{address, agent, read, unreadable};
use crate::{Error, show_code};

/// What the website knows a panel as, and the `themespace` command.
const PANEL: &str = "themespace-panel";
const COMMAND: &str = "themespace-cli";

/// A person's sign-in to ThemeSpace. It can read their saved themes, so keep it
/// out of settings and logs.
#[derive(Clone, PartialEq, Eq)]
pub struct Login {
    server: String,
    token: String,
    name: Option<String>,
}

impl fmt::Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Login")
            .field("server", &self.server)
            .finish_non_exhaustive()
    }
}

/// What this program is called, from its own file's name. People see it when they
/// approve a sign-in, and in their account's list of signed-in apps.
pub fn app_name() -> String {
    let program = env::current_exe().ok();
    let name = program.as_deref().and_then(Path::file_stem);
    let name = name.unwrap_or_default().to_string_lossy();
    // Linux adds this once an update has replaced the running program.
    let name = name.strip_suffix(" (deleted)").unwrap_or(&name);
    if name.is_empty() { "app" } else { name }.to_owned()
}

impl Login {
    /// Where this app's sign-in is kept, named after its program. Every app has its
    /// own.
    pub fn file() -> Option<PathBuf> {
        let folder = match env::var_os("XDG_CONFIG_HOME") {
            Some(folder) if !folder.is_empty() => PathBuf::from(folder),
            _ => env::home_dir()?.join(".config"),
        };
        let file = format!("{}.json", app_name());
        Some(folder.join("themespace").join("apps").join(file))
    }

    /// The sign-in kept in a file, if it's for this server.
    pub fn load(file: &Path, server: &str) -> Option<Self> {
        Self::open(file).filter(|login| login.is_for(server))
    }

    /// The sign-in kept in a file, whichever server it's for.
    pub fn open(file: &Path) -> Option<Self> {
        let saved: Value = serde_json::from_str(&fs::read_to_string(file).ok()?).ok()?;
        let token = saved["token"].as_str()?;
        // Anything else couldn't be sent in a header.
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        (!token.is_empty() && token.chars().all(plain)).then(|| Self {
            server: saved["server"].as_str().unwrap_or_default().to_owned(),
            token: token.to_owned(),
            name: saved["name"].as_str().map(str::to_owned),
        })
    }

    /// Keeps it in a file only this person can read, and ends the one before.
    fn keep(&self, file: &Path) -> Result<(), Error> {
        let before = Self::open(file);
        let mut body = json!({ "server": self.server, "token": self.token });
        if let Some(name) = &self.name {
            body["name"] = json!(name);
        }
        if write_private(file, &format!("{body}\n")).is_err() {
            let _ = self.end();
            return Err(Error(
                "Couldn't save the sign-in on this computer.".to_owned(),
            ));
        }
        if let Some(before) = before.filter(|before| before != self) {
            let _ = before.end();
        }
        Ok(())
    }

    /// Forgets the sign-in on this computer, then ends it on the server if that
    /// can be reached. Whether it was ended there too.
    pub fn sign_out(&self, file: &Path) -> bool {
        if Self::open(file).as_ref() == Some(self) {
            let _ = fs::remove_file(file);
        }
        self.end().is_ok()
    }

    /// The server it's for.
    pub fn server(&self) -> &str {
        &self.server
    }

    /// Whose account it is now, or nothing if this sign-in has ended.
    pub fn account(&self) -> Result<Option<String>, Error> {
        Ok(self.user()?["displayName"].as_str().map(str::to_owned))
    }

    /// Whose account it is, if that was known when they signed in.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub(super) fn is_for(&self, server: &str) -> bool {
        self.server.trim_end_matches('/') == server.trim_end_matches('/')
    }

    pub(super) fn header(&self) -> String {
        format!("Bearer {}", self.token)
    }

    /// Whether the server still accepts it.
    pub(super) fn works(&self) -> Result<bool, Error> {
        Ok(self.user()?.is_object())
    }

    fn user(&self) -> Result<Value, Error> {
        let answer = super::get(&self.server, "/api/session", &[], Some(self))?;
        Ok(answer.unwrap_or_default()["user"].take())
    }

    /// What's saved to the account, or nothing if this sign-in has ended.
    pub(super) fn library(&self) -> Result<Option<Value>, Error> {
        let request = agent().get(address(&self.server, "/api/library"));
        match request.header("Authorization", self.header()).call() {
            Err(ureq::Error::StatusCode(401)) => Ok(None),
            answer => read(answer).map(Some),
        }
    }

    fn end(&self) -> Result<Value, Error> {
        read(
            agent()
                .delete(address(&self.server, "/api/session"))
                .header("Authorization", self.header())
                .call(),
        )
    }
}

fn write_private(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        let mut make = fs::DirBuilder::new();
        make.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
        make.create(folder)?;
    }
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut name = file.as_os_str().to_owned();
    name.push(format!(".{}-{stamp}", std::process::id()));
    let mut open = fs::OpenOptions::new();
    open.write(true).create_new(true);
    // Never readable by anyone else, not even for a moment.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut open, 0o600);
    let written = open
        .open(&name)
        .and_then(|mut out| out.write_all(text.as_bytes()))
        .and_then(|()| fs::rename(&name, file));
    if written.is_err() {
        let _ = fs::remove_file(&name);
    }
    written
}

/// A sign-in waiting for someone to approve it on the website.
#[derive(Clone)]
pub struct SignIn {
    server: String,
    client: &'static str,
    device_code: String,
    code: String,
    page: String,
    wait: Duration,
    ends: Instant,
}

impl fmt::Debug for SignIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignIn")
            .field("server", &self.server)
            .finish_non_exhaustive()
    }
}

/// What came of asking.
#[derive(Clone, Debug)]
pub enum Asked {
    /// Nobody has answered. Ask again after [`SignIn::wait`].
    NotYet(SignIn),
    /// It's signed in, and kept in the file.
    Approved(Login),
    /// It's over, and what to tell them.
    Stopped(Stopped, Error),
}

/// Why a sign-in stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    TurnedDown,
    RanOut,
    Failed,
}

impl SignIn {
    /// Asks the server for a code. `app` is the name people see when they approve
    /// it, such as [`app_name`].
    pub fn start(server: &str, app: &str) -> Result<Self, Error> {
        Self::begin(server, PANEL, Some(app))
    }

    /// The same for the `themespace` command, which the website knows by name.
    pub fn for_command(server: &str) -> Result<Self, Error> {
        Self::begin(server, COMMAND, None)
    }

    fn begin(server: &str, client: &'static str, app: Option<&str>) -> Result<Self, Error> {
        let server = server.trim_end_matches('/').to_owned();
        let mut asked = json!({ "client_id": client });
        if let Some(app) = app {
            asked["scope"] = json!(app);
        }
        let answer = read(
            agent()
                .post(address(&server, "/api/auth/device/code"))
                .send_json(asked),
        )?;
        let text = |key: &str| answer[key].as_str().map(str::to_owned);
        let seconds = |key: &str| Duration::try_from_secs_f64(answer[key].as_f64()?).ok();
        let made = || {
            Some(Self {
                device_code: text("device_code")?,
                code: text("user_code")?,
                page: text("verification_uri_complete")?,
                wait: seconds("interval")?.max(Duration::from_millis(100)),
                ends: Instant::now() + seconds("expires_in")?.min(Duration::from_secs(3600)),
                server: server.clone(),
                client,
            })
        };
        let made = made().ok_or_else(unreadable)?;
        // It's about to be opened, so it must be this server's.
        match made.page.strip_prefix(&made.server) {
            Some(path) if path.starts_with('/') => Ok(made),
            _ => Err(unreadable()),
        }
    }

    /// The code to show, as the website shows it.
    pub fn code(&self) -> String {
        show_code(&self.code)
    }

    /// The page to open, with the code filled in.
    pub fn page(&self) -> &str {
        &self.page
    }

    /// Where to type the code when no browser opens.
    pub fn address(&self) -> String {
        let host = self.server.split_once("://").map_or("", |(_, host)| host);
        format!("{host}/device")
    }

    /// How long the code has left.
    pub fn left(&self) -> Duration {
        self.ends.saturating_duration_since(Instant::now())
    }

    /// How long to leave before asking.
    pub fn wait(&self) -> Duration {
        self.wait
    }

    /// Asks once whether someone approved it. If so, keeps the sign-in in `file`.
    pub fn ask(mut self, file: &Path) -> Asked {
        let ran_out = || {
            Asked::Stopped(
                Stopped::RanOut,
                Error("That code has run out. Sign in again.".to_owned()),
            )
        };
        if Instant::now() >= self.ends {
            return ran_out();
        }
        let answer = agent()
            .post(address(&self.server, "/api/auth/device/token"))
            .config()
            .http_status_as_error(false)
            .build()
            .send_json(json!({
                "grant_type": "urn:ietf:params:oauth:grant-type:device_code",
                "device_code": self.device_code,
                "client_id": self.client,
            }));
        // A dropped connection isn't an answer; keep asking until the code ends.
        let answer: Value = answer
            .ok()
            .and_then(|mut answer| answer.body_mut().read_to_string().ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        if let Some(token) = answer["access_token"].as_str() {
            let mut login = Login {
                server: self.server,
                token: token.to_owned(),
                name: None,
            };
            // Signing in works without it.
            login.name = login.account().ok().flatten();
            return match login.keep(file) {
                Ok(()) => Asked::Approved(login),
                Err(error) => Asked::Stopped(Stopped::Failed, error),
            };
        }
        match answer["error"].as_str() {
            Some("slow_down") => self.wait += Duration::from_secs(5),
            Some("access_denied") => {
                return Asked::Stopped(
                    Stopped::TurnedDown,
                    Error("You turned the sign-in down on ThemeSpace.".to_owned()),
                );
            }
            Some("expired_token" | "invalid_grant") => {
                return ran_out();
            }
            _ => {}
        }
        Asked::NotYet(self)
    }
}
