//! What's open now, and how to reach it. Only programs of this home count, so what
//! has a home of its own, like a test, never reaches a person's.
use std::{
    fs,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use themespace::{Appearance, Color, Theme};

use crate::{
    apps::{App, Command, desktop, gnome},
    history::run_within,
    system::System,
};

/// How long whatever the hub asks may take. One that's paused never answers.
pub const PATIENCE: Duration = Duration::from_secs(3);

pub struct Process {
    pub id: u32,
    /// In seconds since 1970.
    pub started: u64,
    folder: PathBuf,
}

impl Process {
    fn new(s: &System, id: u32) -> Self {
        let folder = s.proc.join(id.to_string());
        let started = || {
            let stat = fs::read_to_string(folder.join("stat")).ok()?;
            // Its name comes first, and can hold anything.
            let ticks: u64 = stat.rsplit_once(") ")?.1.split(' ').nth(19)?.parse().ok()?;
            let all = fs::read_to_string(s.proc.join("stat")).ok()?;
            let boot = all.lines().find_map(|line| line.strip_prefix("btime "))?;
            Some(boot.parse::<u64>().ok()? + ticks / 100)
        };
        Self {
            id,
            started: started().unwrap_or_default(),
            folder,
        }
    }

    fn says(&self, file: &str) -> String {
        let text = fs::read(self.folder.join(file)).unwrap_or_default();
        String::from_utf8_lossy(&text).into_owned()
    }

    pub fn variable(&self, name: &str) -> Option<PathBuf> {
        let all = self.says("environ");
        let mut all = all.split('\0').filter_map(|one| one.split_once('='));
        let found = all.find(|(key, value)| *key == name && !value.is_empty());
        found.map(|(_, value)| value.into())
    }

    fn is_in(&self, s: &System) -> bool {
        let settings = self.variable("XDG_CONFIG_HOME");
        self.variable("HOME").as_ref() == Some(&s.home)
            && settings.unwrap_or_else(|| s.home.join(".config")) == s.config
    }

    fn is_called(&self, name: &str) -> bool {
        self.says("comm").trim_end() == name
    }

    /// Whether it would end if it was sent this.
    pub fn listens(&self, signal: u32) -> bool {
        let status = self.says("status");
        let caught = status.lines().find_map(|line| line.strip_prefix("SigCgt:"));
        let caught = caught.and_then(|caught| u64::from_str_radix(caught.trim(), 16).ok());
        caught.is_some_and(|caught| caught & (1 << (signal - 1)) != 0)
    }

    /// One that ended stays listed until whoever started it has heard.
    pub fn is_open(&self) -> bool {
        let stat = self.says("stat");
        let state = stat.rsplit_once(") ").map(|(_, rest)| rest);
        self.folder.exists() && !state.is_some_and(|state| state.starts_with('Z'))
    }

    /// The terminals it shows: the other end of each is a window or tab.
    fn windows(&self, s: &System) -> Vec<PathBuf> {
        let held = fs::read_dir(self.folder.join("fd")).into_iter().flatten();
        let window = |held: fs::DirEntry| {
            let is_one = fs::read_link(held.path()).ok()?.ends_with("ptmx");
            let about = self.says(&format!("fdinfo/{}", held.file_name().to_str()?));
            let number = about.lines().find_map(|l| l.strip_prefix("tty-index:"))?;
            is_one.then(|| s.terminals.join(number.trim()))
        };
        held.flatten().filter_map(window).collect()
    }
}

/// The open ones with this name.
pub fn called(s: &System, name: &str) -> Vec<Process> {
    let all = fs::read_dir(&s.proc).into_iter().flatten().flatten();
    let ids = all.filter_map(|one| one.file_name().to_str()?.parse().ok());
    let all = ids.map(|id| Process::new(s, id));
    all.filter(|one| one.is_called(name) && one.is_in(s))
        .collect()
}

/// Whether a program is of this home.
pub fn is_of(s: &System, id: u32) -> bool {
    Process::new(s, id).is_in(s)
}

/// An Electron app clears what tells its home, but its settings folder says which one
/// has it open.
fn locked(s: &System, folder: &Path, name: &str) -> Vec<Process> {
    let holder = fs::read_link(folder.join("SingletonLock")).ok();
    let id = holder.and_then(|holder| holder.to_str()?.rsplit_once('-')?.1.parse().ok());
    let process = id.map(|id| Process::new(s, id));
    process
        .into_iter()
        .filter(|one| one.is_called(name))
        .collect()
}

/// The open ones of an app whose files can't just be read again.
pub fn of(s: &System, app: &App) -> Vec<Process> {
    match app.id {
        "obsidian" => locked(s, &s.config.join("obsidian"), "obsidian"),
        "vesktop" => {
            let folder = desktop::vesktop_folder(s);
            let mut found = locked(s, &folder.join("sessionData"), "vesktop");
            found.extend(locked(s, &folder, "vesktop"));
            found
        }
        "smartgit" => {
            let mut all = called(s, "java");
            all.retain(|one| one.says("cmdline").contains("smartgit"));
            all
        }
        "warp" => called(s, "warp"),
        // What it calls the part that stays.
        "tmux" => called(s, "tmux: server"),
        "helix" => called(s, "hx"),
        "neovim" => called(s, "nvim"),
        // The system cuts names off here.
        "gnome-text-editor" => called(s, "gnome-text-edit"),
        id => called(s, id),
    }
}

/// Sends the colors to every open window of a terminal, or takes them back. Each gets
/// one message, all at once, and one that can't take it now is left out.
pub fn paint(s: &System, app: &App, colors: Option<(&Theme, Appearance)>) {
    let text = match colors {
        Some((theme, mode)) => {
            let Some(c) = theme.colors(mode) else {
                return;
            };
            let set = |what: &str, color: Color| format!("\x1b]{what};{color}\x1b\\");
            let ansi = c.ansi.iter().enumerate();
            let ansi: String = ansi.map(|(i, c)| set(&format!("4;{i}"), *c)).collect();
            let rest = [
                set("10", c.foreground),
                set("11", c.background),
                set("12", c.accent_fill),
            ];
            ansi + &rest.concat()
        }
        None => "\x1b]104\x1b\\\x1b]110\x1b\\\x1b]111\x1b\\\x1b]112\x1b\\".to_owned(),
    };
    for window in of(s, app).iter().flat_map(|one| one.windows(s)) {
        let _ = send(&window, text.as_bytes());
    }
}

fn send(window: &Path, text: &[u8]) -> std::io::Result<()> {
    let mut open = fs::OpenOptions::new();
    open.write(true);
    // Never wait, and never become this program's own terminal.
    #[cfg(target_os = "linux")]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut open, 0o4000 | 0o400);
    std::io::Write::write(&mut open.open(window)?, text).map(drop)
}

/// Whether the computer is in light mode, if it says.
pub fn appearance(s: &System) -> Appearance {
    let asked = s.which("busctl").and_then(|busctl| {
        let words = [
            "--user",
            "--timeout=2",
            "call",
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
            "ReadOne",
            "ss",
            "org.freedesktop.appearance",
            "color-scheme",
        ];
        let said = std::process::Command::new(busctl).args(words).output();
        String::from_utf8(said.ok()?.stdout).ok()
    });
    match asked.is_some_and(|said| said.trim_end().ends_with(" 2")) {
        true => Appearance::Light,
        false => Appearance::Dark,
    }
}

/// Asks the open ones to close, as their own Quit would. Whether they all did.
pub fn close(s: &System, app: &App) -> bool {
    let open = of(s, app);
    match app.id {
        _ if !app.can_restart() => return open.is_empty(),
        "gnome-text-editor" if !gnome::keeps_drafts(s) => return open.is_empty(),
        // Its draft of what was just typed.
        "gnome-text-editor" if !open.is_empty() => thread::sleep(Duration::from_secs(4)),
        _ => {}
    }
    let Some(kill) = s.which("kill").filter(|_| !open.is_empty()) else {
        return open.is_empty();
    };
    for one in &open {
        let run = vec![kill.clone(), "-15".into(), one.id.to_string().into()];
        let why = "close it".to_owned();
        let _ = run_within(&Command { run, why }, Some(PATIENCE));
    }
    let since = Instant::now();
    while open.iter().any(Process::is_open) {
        if since.elapsed() > Duration::from_secs(15) {
            return false;
        }
        thread::sleep(Duration::from_millis(100));
    }
    true
}
