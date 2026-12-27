//! The apps it can theme, and what it would change in each. Nothing here
//! changes anything.
pub mod desktop;
pub mod gnome;
mod open;
pub mod panel;
mod terminals;
pub use terminals::ended;
mod tools;
use std::{
    env,
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    process::{self, Stdio},
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use themespace::{Appearance, Colors, Error, Mode, Theme, hub::Pair, slugify};
use zip::{ZipWriter, write::SimpleFileOptions};

use crate::{
    dconf,
    files::{self, File, Json, map, mode_name},
    jsonc, plugins, running,
    system::{System, read, variable},
};

/// `why` is one line saying what the change does, shown before applying.
pub struct Change {
    pub path: PathBuf,
    pub content: String,
    pub why: String,
}

#[derive(Serialize, Deserialize)]
pub struct Command {
    pub run: Vec<PathBuf>,
    pub why: String,
}

/// The one the hub gives an app, in place of any theme's own name.
pub const HUB: &str = "ThemeSpace hub";

impl Plan {
    /// The first file, which is the theme if it has one of its own.
    pub fn first(&self) -> Option<&Path> {
        self.changes.first().map(|change| &*change.path)
    }

    /// Waits before the last change, if there's a reason to. Whether it did.
    pub fn pause(&self, change: usize) -> bool {
        let is_time = change + 1 == self.changes.len();
        if is_time {
            thread::sleep(self.wait);
        }
        is_time && !self.wait.is_zero()
    }
}

impl Command {
    pub fn again(&self) -> Self {
        Self {
            run: self.run.clone(),
            why: self.why.clone(),
        }
    }
}

#[derive(Default)]
pub struct Plan {
    pub changes: Vec<Change>,
    /// A file only for the commands below, which goes away afterwards.
    pub package: Option<(PathBuf, Vec<u8>)>,
    /// A plugin that isn't text, in the hub's own folder. It goes when the app does.
    pub beside: Option<(PathBuf, &'static [u8])>,
    /// How long an open one needs to see its new files before the last is written.
    pub wait: Duration,
    /// Run after the files are in place, and what undoing needs instead.
    pub after: Vec<Command>,
    pub undo: Vec<Command>,
}

pub struct App {
    pub id: &'static str,
    pub name: &'static str,
    pub found: fn(&System) -> bool,
    /// What starts it, if it has a window.
    pub starts: &'static [&'static str],
    /// What its icon is called on the computer.
    pub icons: &'static [&'static str],
    /// The settings file it changes.
    pub file: fn(&System) -> PathBuf,
    /// What else the hub should say it does there.
    pub also: &'static str,
    pub live: Live,
    /// Whether the hub can tell that someone picked a theme in it. See `picks`.
    pub picks: bool,
    /// The folder is a temporary one, for the package.
    pub plan: fn(&System, &Theme, Mode, &Path) -> Result<Plan, Error>,
}

/// When a change shows in one that's open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shows {
    AtOnce,
    /// When someone goes back to its window.
    OnReturn,
    /// In new windows, or the next time it runs.
    Fresh,
    /// Once it was closed and opened again.
    Restart,
}

/// How a change gets there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// It watches its files.
    Watches,
    /// So it does, but it misses new ones without help. See `Plan::wait` and
    /// `follow::show_now`.
    Slowly,
    /// The hub tells each open one. See `reload`.
    Told,
    /// The hub sends the colors to its windows. See `running::paint`.
    Painted,
    /// It reads them each time it runs, which is often.
    EachRun,
    Never,
}

/// What an open one does with a theme. Every app has to say, and
/// `data/behavior.json` has what was measured in the real one.
pub struct Live {
    pub how: How,
    /// With its first theme, with every later one, and with its own colors back.
    pub first: Shows,
    pub change: Shows,
    pub own: Shows,
}

impl Live {
    const fn new(how: How, first: Shows, change: Shows, own: Shows) -> Self {
        Self {
            how,
            first,
            change,
            own,
        }
    }

    /// What someone should know of it, if there's anything.
    pub fn says(&self) -> Option<&'static str> {
        match (self.how, self.first, self.change) {
            (How::EachRun, ..) => Some("Shows the next time it runs."),
            (_, _, Shows::Restart) => Some("Shows once it's restarted."),
            (_, _, Shows::Fresh) => Some("Shows in new windows."),
            (_, _, Shows::OnReturn) => Some("Shows when you go back to its window."),
            (_, Shows::Restart, _) => Some("Its first theme shows once it's restarted."),
            (_, Shows::Fresh, _) => Some("Its first theme shows the next time it runs."),
            _ if self.own == Shows::Fresh => {
                Some("Its own colors come back in new windows, later.")
            }
            _ => None,
        }
    }

    pub fn needs_restart(&self) -> bool {
        [self.first, self.change].contains(&Shows::Restart)
    }
}

impl App {
    /// What else the hub should say of it.
    pub fn notes(&self) -> impl Iterator<Item = &'static str> {
        let also = Some(self.also).filter(|also| !also.is_empty());
        let inside = plugins::opens(self);
        self.live.says().into_iter().chain(also).chain(inside)
    }

    /// Whether the hub may close it and open it again. gedit asks nobody and keeps no
    /// draft, so what's typed there would be lost.
    pub fn can_restart(&self) -> bool {
        self.live.needs_restart() && self.id != "gedit"
    }

    /// What the hub would change to put a pair on. The folder is a temporary one.
    pub fn dress(&self, s: &System, pair: &Pair, temporary: &Path) -> Result<Plan, Error> {
        match code(self) {
            Some(code) => panel::plan(code, s, pair, temporary),
            None => {
                let mut plan = (self.plan)(s, &pair.as_one(HUB), Mode::System, temporary)?;
                plugins::add(s, self, &mut plan);
                Ok(plan)
            }
        }
    }

    /// Whether it needs something installed.
    pub fn installs(&self) -> bool {
        self.also == EXTENSION
    }
}

const EXTENSION: &str = "Installs the ThemeSpace extension, whose panel changes the whole group.";
const DARK_ONLY: &str = "It can't tell light from dark, so it always wears the dark one.";

use Shows::{AtOnce, Fresh, OnReturn, Restart};

pub static APPS: [App; 38] = [
    App {
        id: "ghostty",
        name: "Ghostty",
        found: |s| s.which("ghostty").is_some() || s.config.join("ghostty").exists(),
        starts: &["ghostty"],
        icons: &["com.mitchellh.ghostty"],
        file: ghostty_file,
        also: "",
        live: Live::new(How::Told, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: ghostty,
    },
    App {
        id: "vscode",
        name: "VS Code",
        found: |s| s.which("code").is_some(),
        starts: &["code"],
        icons: &["vscode", "com.visualstudio.code"],
        file: |s| VS_CODE.file(s),
        also: EXTENSION,
        live: Live::new(How::Watches, AtOnce, AtOnce, AtOnce),
        picks: true,
        plan: |s, theme, mode, temporary| VS_CODE.plan(s, theme, mode, temporary),
    },
    App {
        id: "zed",
        name: "Zed",
        found: |s| {
            s.config.join("zed").exists()
                || s.which("zed").is_some()
                || s.which("zeditor").is_some()
        },
        starts: &["zed", "zeditor"],
        icons: &["dev.zed.Zed", "zed"],
        file: |s| s.config.join("zed/settings.json"),
        also: "",
        live: Live::new(How::Watches, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: zed,
    },
    App {
        id: "bat",
        name: "bat",
        found: |s| s.which("bat").is_some(),
        starts: &[],
        icons: &[],
        file: |s| bat_files(s).1,
        also: "",
        live: Live::new(How::EachRun, Fresh, Fresh, Fresh),
        picks: false,
        plan: bat,
    },
    App {
        id: "tmux",
        name: "tmux",
        found: |s| s.which("tmux").is_some(),
        starts: &[],
        icons: &[],
        file: tmux_file,
        also: DARK_ONLY,
        live: Live::new(How::Told, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: tmux,
    },
    App {
        id: "cursor",
        name: "Cursor",
        found: |s| CURSOR.command(s).is_some(),
        starts: &["cursor"],
        icons: &[
            "cursor",
            "co.anysphere.cursor",
            "/opt/cursor/squashfs-root/co.anysphere.cursor.png",
        ],
        file: |s| CURSOR.file(s),
        also: EXTENSION,
        live: Live::new(How::Watches, AtOnce, AtOnce, AtOnce),
        picks: true,
        plan: |s, theme, mode, temporary| CURSOR.plan(s, theme, mode, temporary),
    },
    App {
        id: "vscodium",
        name: "VSCodium",
        found: |s| s.which("codium").is_some(),
        starts: &["codium"],
        icons: &["vscodium", "com.vscodium.codium"],
        file: |s| VSCODIUM.file(s),
        also: EXTENSION,
        live: Live::new(How::Watches, AtOnce, AtOnce, AtOnce),
        picks: true,
        plan: |s, theme, mode, temporary| VSCODIUM.plan(s, theme, mode, temporary),
    },
    App {
        id: "kitty",
        name: "kitty",
        found: |s| s.which("kitty").is_some(),
        starts: &["kitty"],
        icons: &["kitty"],
        file: |s| s.config.join("kitty/dark-theme.auto.conf"),
        also: "",
        live: Live::new(How::Painted, AtOnce, AtOnce, Fresh),
        picks: false,
        plan: terminals::kitty,
    },
    App {
        id: "alacritty",
        name: "Alacritty",
        found: |s| s.which("alacritty").is_some(),
        starts: &["alacritty"],
        icons: &["Alacritty"],
        file: terminals::alacritty_file,
        also: DARK_ONLY,
        live: Live::new(How::Watches, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: terminals::alacritty,
    },
    App {
        id: "foot",
        name: "foot",
        found: |s| s.which("foot").is_some(),
        starts: &["foot"],
        icons: &["foot"],
        file: |s| s.config.join("foot/foot.ini"),
        also: "It doesn't follow the computer's light and dark by itself.",
        live: Live::new(How::Painted, AtOnce, AtOnce, Fresh),
        picks: false,
        plan: terminals::foot,
    },
    App {
        id: "wezterm",
        name: "WezTerm",
        found: |s| s.which("wezterm").is_some(),
        starts: &["wezterm-gui", "wezterm"],
        icons: &["org.wezfurlong.wezterm"],
        file: terminals::wezterm_file,
        also: "",
        live: Live::new(How::Watches, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: terminals::wezterm,
    },
    App {
        id: "zellij",
        name: "Zellij",
        found: |s| s.which("zellij").is_some(),
        starts: &[],
        icons: &[],
        file: |s| s.config.join("zellij/config.kdl"),
        also: "",
        live: Live::new(How::Watches, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: terminals::zellij,
    },
    App {
        id: "starship",
        name: "Starship",
        found: |s| s.which("starship").is_some(),
        starts: &[],
        icons: &[],
        file: tools::starship_file,
        also: DARK_ONLY,
        live: Live::new(How::EachRun, Fresh, Fresh, Fresh),
        picks: false,
        plan: tools::starship,
    },
    App {
        id: "neovim",
        name: "Neovim",
        found: |s| s.which("nvim").is_some(),
        starts: &[],
        icons: &["nvim"],
        file: tools::neovim_file,
        also: "",
        live: Live::new(How::Told, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: tools::neovim,
    },
    App {
        id: "helix",
        name: "Helix",
        found: |s| s.which("hx").is_some(),
        starts: &[],
        icons: &["helix"],
        file: |s| s.config.join("helix/config.toml"),
        also: DARK_ONLY,
        live: Live::new(How::Told, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: tools::helix,
    },
    App {
        id: "btop",
        name: "btop",
        found: |s| s.which("btop").is_some(),
        starts: &[],
        icons: &["btop"],
        file: |s| s.config.join("btop/btop.conf"),
        also: DARK_ONLY,
        live: Live::new(How::Told, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: tools::btop,
    },
    App {
        id: "lazygit",
        name: "Lazygit",
        found: |s| s.which("lazygit").is_some(),
        starts: &[],
        icons: &[],
        file: |s| s.config.join("lazygit/config.yml"),
        also: "",
        live: Live::new(How::Watches, OnReturn, OnReturn, OnReturn),
        picks: false,
        plan: tools::lazygit,
    },
    App {
        id: "rofi",
        name: "Rofi",
        found: |s| s.which("rofi").is_some(),
        starts: &[],
        icons: &["rofi"],
        file: |s| s.config.join("rofi/config.rasi"),
        also: DARK_ONLY,
        live: Live::new(How::EachRun, Fresh, Fresh, Fresh),
        picks: false,
        plan: tools::rofi,
    },
    App {
        id: "warp",
        name: "Warp",
        found: |s| s.which("warp-terminal").is_some(),
        starts: &["warp-terminal"],
        icons: &["dev.warp.Warp"],
        file: desktop::warp_file,
        also: "",
        live: Live::new(How::Slowly, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: desktop::warp,
    },
    App {
        id: "konsole",
        name: "Konsole",
        found: |s| s.which("konsole").is_some(),
        starts: &["konsole"],
        icons: &["utilities-terminal", "org.kde.konsole"],
        file: desktop::konsole_file,
        also: DARK_ONLY,
        live: Live::new(How::Painted, AtOnce, AtOnce, Fresh),
        picks: false,
        plan: desktop::konsole,
    },
    App {
        id: "sublime",
        name: "Sublime Text",
        found: |s| s.which("subl").is_some() || s.config.join("sublime-text").exists(),
        starts: &["subl"],
        icons: &["sublime-text"],
        file: desktop::sublime_file,
        also: "",
        live: Live::new(How::Watches, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: desktop::sublime,
    },
    App {
        id: "obsidian",
        name: "Obsidian",
        found: desktop::obsidian_found,
        starts: &["obsidian"],
        icons: &["obsidian", "md.obsidian.Obsidian"],
        file: desktop::obsidian_file,
        also: "In every vault.",
        live: Live::new(How::Slowly, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: desktop::obsidian,
    },
    App {
        id: "vesktop",
        name: "Vesktop",
        found: desktop::vesktop_found,
        starts: &["vesktop"],
        icons: &["vesktop", "dev.vencord.Vesktop"],
        file: desktop::vesktop_file,
        also: "",
        live: Live::new(How::Watches, Restart, AtOnce, AtOnce),
        picks: false,
        plan: desktop::vesktop,
    },
    App {
        id: "smartgit",
        name: "SmartGit",
        found: desktop::smartgit_found,
        starts: &["smartgit"],
        icons: &["smartgit"],
        file: desktop::smartgit_file,
        also: "",
        live: Live::new(How::Never, Restart, Restart, Restart),
        picks: false,
        plan: desktop::smartgit,
    },
    App {
        id: "gitcomet",
        name: "GitComet",
        found: |s| desktop::gitcomet_file(s).exists(),
        starts: &["gitcomet"],
        icons: &["gitcomet"],
        file: desktop::gitcomet_file,
        also: DARK_ONLY,
        live: Live::new(How::Never, Restart, Restart, Restart),
        picks: false,
        plan: desktop::gitcomet,
    },
    App {
        id: "claude",
        name: "Claude Code",
        found: |s| s.which("claude").is_some(),
        starts: &[],
        icons: &["claude-desktop"],
        file: open::claude_file,
        also: DARK_ONLY,
        live: Live::new(How::Watches, Fresh, AtOnce, AtOnce),
        picks: false,
        plan: open::claude,
    },
    App {
        id: "opencode",
        name: "OpenCode",
        found: |s| s.which("opencode").is_some(),
        starts: &[],
        icons: &[],
        file: open::opencode_file,
        also: "",
        live: Live::new(How::Told, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: open::opencode,
    },
    App {
        id: "yazi",
        name: "Yazi",
        found: |s| s.which("yazi").is_some(),
        starts: &[],
        icons: &["yazi"],
        file: |s| s.config.join("yazi/theme.toml"),
        also: "",
        live: Live::new(How::EachRun, Fresh, Fresh, Fresh),
        picks: false,
        plan: open::yazi,
    },
    App {
        id: "k9s",
        name: "k9s",
        found: |s| s.which("k9s").is_some(),
        starts: &[],
        icons: &[],
        file: |s| s.config.join("k9s/config.yaml"),
        also: DARK_ONLY,
        live: Live::new(How::Watches, Fresh, AtOnce, AtOnce),
        picks: false,
        plan: open::k9s,
    },
    App {
        id: "micro",
        name: "micro",
        found: |s| s.which("micro").is_some(),
        starts: &[],
        icons: &["micro"],
        file: |s| s.config.join("micro/settings.json"),
        also: DARK_ONLY,
        live: Live::new(How::Watches, Fresh, AtOnce, AtOnce),
        picks: false,
        plan: open::micro,
    },
    App {
        id: "vim",
        name: "Vim",
        found: |s| s.which("vim").is_some(),
        starts: &[],
        icons: &["gvim"],
        file: open::vim_file,
        also: "",
        live: Live::new(How::Watches, Fresh, AtOnce, Fresh),
        picks: false,
        plan: open::vim,
    },
    App {
        id: "lazydocker",
        name: "lazydocker",
        found: |s| s.which("lazydocker").is_some(),
        starts: &[],
        icons: &[],
        file: |s| s.config.join("lazydocker/config.yml"),
        also: DARK_ONLY,
        live: Live::new(How::EachRun, Fresh, Fresh, Fresh),
        picks: false,
        plan: open::lazydocker,
    },
    App {
        id: "cava",
        name: "cava",
        found: |s| s.which("cava").is_some(),
        starts: &[],
        icons: &["cava"],
        file: |s| s.config.join("cava/config"),
        also: DARK_ONLY,
        live: Live::new(How::Told, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: open::cava,
    },
    App {
        id: "gitui",
        name: "GitUI",
        found: |s| s.which("gitui").is_some(),
        starts: &[],
        icons: &[],
        file: |s| s.config.join("gitui/theme.ron"),
        also: DARK_ONLY,
        live: Live::new(How::EachRun, Fresh, Fresh, Fresh),
        picks: false,
        plan: open::gitui,
    },
    App {
        id: "eza",
        name: "eza",
        found: |s| s.which("eza").is_some(),
        starts: &[],
        icons: &[],
        file: open::eza_file,
        also: DARK_ONLY,
        live: Live::new(How::EachRun, Fresh, Fresh, Fresh),
        picks: false,
        plan: open::eza,
    },
    App {
        id: "gnome-terminal",
        name: "GNOME Terminal",
        found: |s| s.which("gnome-terminal").is_some() && s.which("dconf").is_some(),
        starts: &["gnome-terminal"],
        icons: &["org.gnome.Terminal"],
        // Which profile takes asking, and this is read each time it's drawn.
        file: |s| dconf::setting(s, gnome::PROFILES),
        also: DARK_ONLY,
        live: Live::new(How::Watches, AtOnce, AtOnce, AtOnce),
        picks: false,
        plan: gnome::terminal,
    },
    App {
        id: "gnome-text-editor",
        name: "GNOME Text Editor",
        found: |s| s.which("gnome-text-editor").is_some() && s.which("dconf").is_some(),
        starts: &["gnome-text-editor"],
        icons: &["org.gnome.TextEditor"],
        file: |s| dconf::setting(s, gnome::TEXT_EDITOR),
        also: "",
        live: Live::new(How::Never, Restart, Restart, AtOnce),
        picks: false,
        plan: gnome::text_editor,
    },
    App {
        id: "gedit",
        name: "gedit",
        found: |s| s.which("gedit").is_some() && s.which("dconf").is_some(),
        starts: &["gedit"],
        icons: &["org.gnome.gedit"],
        file: |s| dconf::setting(s, gnome::GEDIT),
        also: "Close it yourself, as it keeps no drafts.",
        live: Live::new(How::Never, Restart, Restart, AtOnce),
        picks: false,
        plan: gnome::gedit,
    },
];

pub fn name_of(id: &str) -> &str {
    APPS.iter().find(|a| a.id == id).map_or(id, |a| a.name)
}

/// The one appearance chosen, or nothing for both.
fn single(mode: Mode) -> Option<Appearance> {
    match mode {
        Mode::System => None,
        Mode::Light => Some(Appearance::Light),
        Mode::Dark => Some(Appearance::Dark),
    }
}

/// A file for each appearance in use.
fn each(
    theme: &Theme,
    mode: Mode,
    make: fn(&Theme, Appearance, &Colors) -> File,
) -> Vec<(Appearance, File)> {
    let chosen = match single(mode) {
        Some(one) => vec![one],
        None => vec![Appearance::Light, Appearance::Dark],
    };
    let file = |mode| Some((mode, make(theme, mode, &theme.colors(mode)?)));
    chosen.into_iter().filter_map(file).collect()
}

/// Sets a line in a line-based config: the last one that counts, else a new line.
fn set_line(text: &str, counts: impl Fn(&str) -> bool, line: &str) -> String {
    let mut lines: Vec<&str> = text.split('\n').collect();
    match lines.iter().rposition(|l| counts(l)) {
        Some(at) => lines[at] = line,
        None => {
            if lines.last() == Some(&"") {
                lines.pop();
            }
            lines.extend([line, ""]);
        }
    }
    lines.join("\n")
}

/// The dark one, or the only one there is: for an app that can't tell them apart.
fn darkest(theme: &Theme, mode: Mode) -> Result<Appearance, Error> {
    let has = |mode| theme.palette(mode).is_some();
    let mode = match single(mode) {
        Some(one) => one,
        None if has(Appearance::Dark) => Appearance::Dark,
        None => theme.default_appearance(),
    };
    has(mode).then_some(mode).ok_or_else(|| lacks(theme, mode))
}

/// The first two numbers of a program's version, if it says one.
fn version(s: &System, program: &str) -> Option<(u32, u32)> {
    let mut asked = process::Command::new(s.which(program)?);
    let said = asked.arg("--version").stdin(Stdio::null()).output().ok()?;
    let said = String::from_utf8_lossy(&said.stdout).into_owned();
    let mut words = said.split(|c: char| !c.is_ascii_digit() && c != '.');
    words.find_map(|word| {
        let mut numbers = word.split('.').map(str::parse);
        Some((numbers.next()?.ok()?, numbers.next()?.ok()?))
    })
}

fn first_of(paths: [PathBuf; 2], otherwise: &Path) -> PathBuf {
    let found = paths.into_iter().find(|path| path.exists());
    found.unwrap_or_else(|| otherwise.to_owned())
}

fn ghostty_file(s: &System) -> PathBuf {
    let folder = s.config.join("ghostty");
    // Ghostty reads both when both exist, and the newer name last.
    let newer = folder.join("config.ghostty");
    first_of([newer.clone(), folder.join("config")], &newer)
}

fn ghostty(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let folder = s.config.join("ghostty");
    let path = ghostty_file(s);
    let slug = slugify(&theme.name);
    let value = match single(mode) {
        Some(one) => format!("{slug}-{}", mode_name(one)),
        None => format!("light:{slug}-light,dark:{slug}-dark"),
    };
    let counts = |line: &str| {
        let key = line.trim_start().strip_prefix("theme");
        key.is_some_and(|rest| rest.trim_start().starts_with('='))
    };
    let text = read(&path)?.unwrap_or_default();
    let files = each(theme, mode, files::ghostty);
    let mut changes: Vec<_> = files
        .into_iter()
        .map(|(_, file)| Change {
            path: folder.join("themes").join(file.path),
            content: file.content,
            why: format!("Add the {} theme", theme.name),
        })
        .collect();
    changes.push(Change {
        path,
        content: set_line(&text, counts, &format!("theme = {value}")),
        why: format!("Set theme = {value}"),
    });
    Ok(Plan {
        changes,
        ..Plan::default()
    })
}

fn zed(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let folder = s.config.join("zed");
    let path = folder.join("settings.json");
    let family = files::zed(theme);
    let named = |mode: &str| format!("{} {mode}", theme.name);
    let value: Json = match single(mode) {
        Some(one) => named(mode_name(one)).into(),
        None => map! {
            "mode": "system",
            "light": named("light"),
            "dark": named("dark"),
        },
    };
    let text = read(&path)?.unwrap_or_default();
    Ok(Plan {
        changes: vec![
            Change {
                path: folder.join("themes").join(family.path),
                content: family.content,
                why: format!("Add the {} themes", theme.name),
            },
            Change {
                content: jsonc::set(&text, &[("theme", value)])?,
                path,
                why: format!("Set \"theme\" to {}", theme.name),
            },
        ],
        ..Plan::default()
    })
}

/// Whether VS Code is told to pick its theme by the computer's.
fn follows_computer(settings: &str) -> bool {
    settings
        .split("\"window.autoDetectColorScheme\"")
        .skip(1)
        .filter_map(|rest| rest.trim_start().strip_prefix(':'))
        .any(|value| value.trim_start().starts_with("true"))
}

/// VS Code, or one made from it. They all take the same extensions.
struct Code {
    /// The app it's for.
    id: &'static str,
    program: &'static str,
    /// Where its settings are.
    folder: &'static str,
    /// Where its extensions are, at home.
    extensions: &'static str,
}

static VS_CODE: Code = Code {
    id: "vscode",
    program: "code",
    folder: "Code",
    extensions: ".vscode/extensions",
};
static CURSOR: Code = Code {
    id: "cursor",
    program: "cursor",
    folder: "Cursor",
    extensions: ".cursor/extensions",
};
static VSCODIUM: Code = Code {
    id: "vscodium",
    program: "codium",
    folder: "VSCodium",
    extensions: ".vscode-oss/extensions",
};

/// Those that take ThemeSpace's own extension.
fn code(app: &App) -> Option<&'static Code> {
    [&VS_CODE, &CURSOR, &VSCODIUM]
        .into_iter()
        .find(|code| code.id == app.id)
}

/// Where one made from VS Code has its themes: those someone installed, then its own.
pub fn code_themes(s: &System, app: &str) -> Vec<PathBuf> {
    let mut all = [&VS_CODE, &CURSOR, &VSCODIUM].into_iter();
    let Some(code) = all.find(|code| code.id == app) else {
        return Vec::new();
    };
    let program = code.command(s).and_then(|path| path.canonicalize().ok());
    let above = program.iter().flat_map(|path| path.ancestors().skip(1));
    let mut own =
        above.flat_map(|at| ["resources/app/extensions", "extensions"].map(|f| at.join(f)));
    let own = own.find(|folder| folder.join("theme-defaults").is_dir());
    [s.home.join(code.extensions)]
        .into_iter()
        .chain(own)
        .collect()
}

impl Code {
    /// The command that installs extensions. Some install Cursor with a script of
    /// that name instead, which only opens a window, whatever it's asked.
    fn command(&self, s: &System) -> Option<PathBuf> {
        if self.id != CURSOR.id {
            return s.which(self.program);
        }
        let named = env::split_paths(&s.path).map(|folder| folder.join(self.program));
        // One that was only unpacked is just in the menu of programs.
        let unpacked = s.data.iter().filter_map(|data| {
            let entry = read(&data.join("applications/cursor.desktop")).ok()??;
            let starts = entry.lines().find_map(|line| line.strip_prefix("Exec="))?;
            let folder = Path::new(starts.split(' ').next()?).parent()?;
            Some(folder.join("usr/share/cursor/bin/cursor"))
        });
        named.chain(unpacked).find(|path| {
            // Its own is beside what it runs.
            let own = path.canonicalize().ok().filter(|path| path.is_file());
            let app = own.as_deref().and_then(|own| own.ancestors().nth(2));
            app.is_some_and(|app| app.ends_with("app") || app.join("resources/app").is_dir())
        })
    }

    fn file(&self, s: &System) -> PathBuf {
        let folder = if cfg!(target_os = "macos") {
            s.home.join("Library/Application Support")
        } else if cfg!(windows) {
            variable("APPDATA").unwrap_or_else(|| s.home.join("AppData/Roaming"))
        } else {
            s.config.clone()
        };
        folder.join(self.folder).join("User").join("settings.json")
    }

    fn plan(&self, s: &System, theme: &Theme, mode: Mode, temporary: &Path) -> Result<Plan, Error> {
        let path = self.file(s);
        let slug = slugify(&theme.name);
        let package = temporary.join(format!("{slug}.vsix"));
        let text = read(&path)?.unwrap_or_default();
        let named = |mode: &str| Json::from(format!("{} {mode}", theme.name));
        let mut values = Vec::new();
        match single(mode) {
            None => values.extend([
                ("window.autoDetectColorScheme", true.into()),
                ("workbench.preferredLightColorTheme", named("light")),
                ("workbench.preferredDarkColorTheme", named("dark")),
            ]),
            Some(one) => {
                // Left on, the system's choice would hide this one.
                if follows_computer(&text) {
                    values.push(("window.autoDetectColorScheme", false.into()));
                }
                values.push(("workbench.colorTheme", named(mode_name(one))));
            }
        }
        let extension = files::vscode(theme);
        let identity = format!("{}.{}", extension.publisher, extension.name);
        let (install, remove) = self.commands(s, &package, &identity)?;
        let changes = vec![Change {
            content: jsonc::set(&text, &values)?,
            path,
            why: format!("Set the color theme to {}", theme.name),
        }];
        Ok(Plan {
            changes,
            undo: vec![remove],
            after: vec![install],
            package: Some((package, vsix(theme, extension))),
            ..Plan::default()
        })
    }

    /// What installs this package, and what removes the extension in it.
    fn commands(
        &self,
        s: &System,
        package: &Path,
        identity: &str,
    ) -> Result<(Command, Command), Error> {
        let program = self
            .command(s)
            .ok_or_else(|| Error(format!("The {} command isn't installed.", self.program)))?;
        let command = |args: &[&OsStr], why: &str| Command {
            run: [program.clone()]
                .into_iter()
                .chain(args.iter().map(PathBuf::from))
                .collect(),
            why: why.to_owned(),
        };
        let install = [
            "--install-extension".as_ref(),
            package.as_os_str(),
            "--force".as_ref(),
        ];
        let remove = ["--uninstall-extension".as_ref(), identity.as_ref()];
        Ok((
            command(&install, "install the theme"),
            command(&remove, "remove the theme"),
        ))
    }
}

/// An extension package, so VS Code installs and removes it as its own.
fn vsix(theme: &Theme, extension: files::Extension) -> Vec<u8> {
    let xml = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    };
    let manifest = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011"><Metadata><Identity Language="en-US" Id="{}" Version="{}" Publisher="{}"/><DisplayName>{}</DisplayName><Description xml:space="preserve">{}</Description><Categories>Themes</Categories><Properties><Property Id="Microsoft.VisualStudio.Code.Engine" Value="^1.90.0"/></Properties></Metadata><Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation><Dependencies/><Assets><Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/></Assets></PackageManifest>"#,
        xml(&extension.name),
        extension.version,
        extension.publisher,
        xml(&theme.name),
        xml(&theme.description),
    );
    let types = r#"<?xml version="1.0" encoding="utf-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension=".json" ContentType="application/json"/><Default Extension=".vsixmanifest" ContentType="text/xml"/></Types>"#;
    let mut files = vec![
        ("[Content_Types].xml".to_owned(), types.to_owned()),
        ("extension.vsixmanifest".to_owned(), manifest),
        (
            "extension/package.json".to_owned(),
            files::pretty(&extension.manifest),
        ),
    ];
    let themes = extension.themes.into_iter();
    files.extend(themes.map(|file| (format!("extension/{}", file.path), file.content)));
    let mut zip = ZipWriter::new(io::Cursor::new(Vec::new()));
    let plain = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (path, content) in files {
        zip.start_file(path, plain).expect("every name is new");
        io::Write::write_all(&mut zip, content.as_bytes()).expect("it's in memory");
    }
    zip.finish().expect("it's in memory").into_inner()
}

/// Its folder, and its settings.
fn bat_files(s: &System) -> (PathBuf, PathBuf) {
    let folder = variable("BAT_CONFIG_DIR").unwrap_or_else(|| s.config.join("bat"));
    let file = variable("BAT_CONFIG_PATH").unwrap_or_else(|| folder.join("config"));
    (folder, file)
}

fn bat(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let (folder, path) = bat_files(s);
    let program = s
        .which("bat")
        .ok_or_else(|| Error("bat isn't installed.".to_owned()))?;
    let build = |why: &str| Command {
        run: vec![program.clone(), "cache".into(), "--build".into()],
        why: why.to_owned(),
    };
    let slug = slugify(&theme.name);
    let mut text = read(&path)?.unwrap_or_default();
    let mut set = |key: &str, value: &str| {
        let counts = |line: &str| {
            let rest = line.trim_start().strip_prefix(&format!("--{key}"));
            rest.is_some_and(|rest| rest.starts_with(|c: char| c == '=' || c.is_whitespace()))
        };
        text = set_line(&text, counts, &format!("--{key}=\"{value}\""));
    };
    match single(mode) {
        Some(one) => set("theme", &format!("{slug}-{}", mode_name(one))),
        None => {
            set("theme", "auto");
            set("theme-light", &format!("{slug}-light"));
            set("theme-dark", &format!("{slug}-dark"));
        }
    }
    let files = each(theme, mode, files::bat);
    let mut changes: Vec<_> = files
        .into_iter()
        .map(|(mode, file)| Change {
            path: folder.join("themes").join(file.path),
            content: file.content,
            why: format!("Add the {} {} theme", theme.name, mode_name(mode)),
        })
        .collect();
    changes.push(Change {
        path,
        content: text,
        why: format!("Set --theme to {}", theme.name),
    });
    Ok(Plan {
        changes,
        after: vec![build("read the theme")],
        undo: vec![build("forget the theme")],
        ..Plan::default()
    })
}

fn tmux_file(s: &System) -> PathBuf {
    let usual = s.config.join("tmux/tmux.conf");
    first_of([s.home.join(".tmux.conf"), usual.clone()], &usual)
}

fn tmux(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let folder = s.config.join("tmux");
    let path = tmux_file(s);
    // tmux can't follow the system, so it gets the theme's own preference.
    let mode = single(mode).unwrap_or(theme.default_appearance());
    let colors = theme.colors(mode).ok_or_else(|| lacks(theme, mode))?;
    let file = files::tmux(theme, mode, &colors);
    let themed = folder.join("themes").join(file.path);
    let shown = themed
        .to_str()
        .filter(|p| !p.contains(['"', '\'', '\\', '$', '\n', '#']));
    let Some(shown) = shown else {
        return Err(Error(format!(
            "tmux can't load a theme from {}.",
            themed.display()
        )));
    };
    let ours = |line: &str| {
        let rest = line.trim_start().strip_prefix("source-file");
        rest.is_some_and(|rest| {
            !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')
                && rest.ends_with("# ThemeSpace")
        })
    };
    let text = read(&path)?.unwrap_or_default();
    let content = set_line(
        &text,
        ours,
        &format!("source-file \"{shown}\" # ThemeSpace"),
    );
    Ok(Plan {
        changes: vec![
            Change {
                path: themed,
                content: file.content,
                why: format!("Add the {} theme", theme.name),
            },
            Change {
                path,
                content,
                why: format!("Load the {} theme", theme.name),
            },
        ],
        ..Plan::default()
    })
}

fn lacks(theme: &Theme, mode: Appearance) -> Error {
    Error(format!("{} has no {} mode.", theme.name, mode_name(mode)))
}

/// The mode a theme can really show.
pub fn mode_for(theme: &Theme, asked: Option<Mode>) -> Result<Mode, Error> {
    let own = theme.default_appearance();
    let has = |mode| theme.palette(mode).is_some();
    let both = has(Appearance::Dark) && has(Appearance::Light);
    match asked {
        None if both => Ok(Mode::System),
        None => Ok(match own {
            Appearance::Dark => Mode::Dark,
            Appearance::Light => Mode::Light,
        }),
        Some(mode) => match single(mode) {
            None if !both => Err(Error(format!(
                "{} has only a {} mode.",
                theme.name,
                mode_name(own)
            ))),
            Some(one) if !has(one) => Err(lacks(theme, one)),
            _ => Ok(mode),
        },
    }
}

/// A theme's name as the name of a file, so it can't lead to another folder.
fn file_name(name: &str) -> String {
    let safe = name.replace(|c: char| r#"/\:*?"<>|"#.contains(c), "-");
    match safe.trim_matches(['.', ' ']) {
        "" => slugify(name),
        safe => safe.to_owned(),
    }
}

/// How to make one that's open show it now, if it can be told to.
pub fn reload(s: &System, app: &App, theme: Option<&Path>) -> Vec<Command> {
    let runs = match (app.id, theme) {
        ("ghostty", _) => ghosttys(s, app),
        ("tmux", theme) => {
            let words = match theme {
                Some(theme) => vec!["source-file".into(), theme.to_owned()],
                None => tmux_own(s),
            };
            let run = |tmux| std::iter::once(tmux).chain(words).collect();
            let is_open = !running::of(s, app).is_empty();
            let tmux = s.which("tmux").filter(|_| is_open);
            tmux.map(run).into_iter().collect()
        }
        // Each reads its settings again when it's sent this.
        ("kitty", _) => signal(s, app, 10),
        ("btop", _) => signal(s, app, 12),
        ("helix", _) => signal(s, app, 10),
        ("opencode", _) => signal(s, app, 12),
        // Its other one only reads the colors, and not whether there's a gradient.
        ("cava", _) => signal(s, app, 10),
        ("neovim", theme) => neovims(s, app, theme),
        _ => Vec::new(),
    };
    let command = |run| Command {
        run,
        why: "show it now".to_owned(),
    };
    runs.into_iter().map(command).collect()
}

/// Sends a signal to the open ones, but only to those that listen for it: it would
/// end any other.
fn signal(s: &System, app: &App, number: u32) -> Vec<Vec<PathBuf>> {
    let Some(kill) = s.which("kill") else {
        return Vec::new();
    };
    let all = running::of(s, app).into_iter();
    let all = all.filter(|one| one.listens(number));
    let send = |one: running::Process| {
        vec![
            kill.clone(),
            format!("-{number}").into(),
            one.id.to_string().into(),
        ]
    };
    all.map(send).collect()
}

/// Asks each open Neovim for a colorscheme, over the socket it opens for that. It does
/// so between two keys, so text and half a command stay as they are.
fn neovims(s: &System, app: &App, theme: Option<&Path>) -> Vec<Vec<PathBuf>> {
    let Some(nvim) = s.which("nvim") else {
        return Vec::new();
    };
    let name = theme.and_then(|theme| theme.file_stem()?.to_str());
    let line = match name {
        Some(name) => format!("colorscheme {name}"),
        None => tools::neovim_own(s),
    };
    let line = format!("execute('{}')", line.replace('\'', "''"));
    let ask = |one: running::Process| {
        let folder = one.variable("XDG_RUNTIME_DIR")?;
        let socket = folder.join(format!("nvim.{}.0", one.id));
        let words = ["--remote-expr".into(), line.clone().into()];
        let start = [nvim.clone(), "--server".into(), socket.clone()];
        socket
            .exists()
            .then(|| start.into_iter().chain(words).collect())
    };
    running::of(s, app).into_iter().filter_map(ask).collect()
}

/// An open tmux keeps what a theme set, so this unsets it all and reads the
/// person's own settings again.
fn tmux_own(s: &System) -> Vec<PathBuf> {
    let theme = &Theme::all()[0];
    let mode = theme.default_appearance();
    let file = theme.colors(mode).map(|c| files::tmux(theme, mode, &c));
    let text = file.map(|file| file.content).unwrap_or_default();
    let set = text.lines().filter_map(|line| line.strip_prefix("set -g "));
    let names = set.filter_map(|rest| rest.split(' ').next());
    let unset = |name| ["set", "-gu", name, ";"].map(PathBuf::from);
    let mut words: Vec<_> = names.flat_map(unset).collect();
    words.extend(["set", "-su", plugins::ALIAS, ";"].map(PathBuf::from));
    let own = tmux_file(s);
    if own.exists() {
        words.extend(["source-file".into(), own]);
    }
    words
}

/// Asks each open Ghostty, as one started from a terminal hasn't its name on the
/// bus. Never a signal: a Ghostty from before it had one would end.
fn ghosttys(s: &System, app: &App) -> Vec<Vec<PathBuf>> {
    let open: Vec<_> = running::of(s, app).iter().map(|one| one.id).collect();
    let Some(busctl) = s.which("busctl").filter(|_| !open.is_empty()) else {
        return Vec::new();
    };
    let list = std::process::Command::new(&busctl)
        .args(["--user", "list", "--unique", "--json=short"])
        .output();
    let list = list.map(|list| list.stdout).unwrap_or_default();
    let list: Vec<serde_json::Value> = serde_json::from_slice(&list).unwrap_or_default();
    let is_ours = |one: &&serde_json::Value| {
        let id = one["pid"].as_u64();
        id.is_some_and(|id| open.iter().any(|open| u64::from(*open) == id))
    };
    let ask = |name: &str| {
        let words = [
            "--user",
            "--auto-start=no",
            "--timeout=2",
            "call",
            name,
            "/com/mitchellh/ghostty",
            "org.gtk.Actions",
            "Activate",
            "sava{sv}",
            "reload-config",
            "0",
            "0",
        ];
        let words = words.iter().map(PathBuf::from);
        std::iter::once(busctl.clone()).chain(words).collect()
    };
    let names = list.iter().filter(is_ours);
    names
        .filter_map(|one| one["name"].as_str())
        .map(ask)
        .collect()
}

/// Puts the package where its command looks for it.
pub fn hand_over(plan: &Plan) -> Result<(), Error> {
    if let Some((path, content)) = plan.beside.as_ref().filter(|(path, content)| {
        // An open app may be reading it.
        fs::read(path).ok().as_deref() != Some(content)
    }) {
        let write = || {
            fs::create_dir_all(path.parent().unwrap_or(path))?;
            fs::write(path, content)
        };
        write().map_err(|error: io::Error| {
            Error(format!("Couldn't write {}: {error}.", path.display()))
        })?;
    }
    let Some((path, content)) = &plan.package else {
        return Ok(());
    };
    fs::write(path, content).map_err(|error| Error(format!("Couldn't package the theme: {error}.")))
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;

    use super::*;

    #[test]
    fn the_line_that_counts_changes_and_the_rest_stays() {
        let theme = |line: &str| line.trim_start().starts_with("theme");
        assert_eq!(
            set_line("a = 1\n# theme = x\n theme=old\nb\n", theme, "theme = n"),
            "a = 1\n# theme = x\ntheme = n\nb\n"
        );
        assert_eq!(set_line("", theme, "theme = n"), "theme = n\n");
        assert_eq!(set_line("a", theme, "theme = n"), "a\ntheme = n\n");
    }

    #[test]
    fn the_vs_code_package_holds_its_themes_whatever_they_are_called() {
        let mut theme = Theme::all()[0].clone();
        theme.name = r#"A & B <"x">"#.to_owned();
        theme.description = "<b>&".to_owned();
        let bytes = vsix(&theme, files::vscode(&theme));
        let mut zip = zip::ZipArchive::new(io::Cursor::new(bytes)).unwrap();
        let mut file = |path: &str| {
            let mut text = String::new();
            let mut file = zip.by_name(path).unwrap();
            file.read_to_string(&mut text).unwrap();
            text
        };
        assert!(!file("[Content_Types].xml").is_empty());
        let manifest = file("extension.vsixmanifest");
        assert!(manifest.contains("A &amp; B &lt;&quot;x&quot;&gt;"));
        assert!(!manifest.contains("<b>"));
        let package: serde_json::Value =
            serde_json::from_str(&file("extension/package.json")).unwrap();
        let themes = package["contributes"]["themes"].as_array().unwrap();
        assert_eq!(themes.len(), 2);
        for theme in themes {
            let path = &theme["path"].as_str().unwrap()[2..];
            let text = file(&format!("extension/{path}"));
            assert!(serde_json::from_str::<serde_json::Value>(&text).is_ok());
        }
    }

    #[test]
    fn vs_code_stops_following_the_computer_only_if_it_did() {
        assert!(follows_computer(
            r#"{"window.autoDetectColorScheme" : true}"#
        ));
        assert!(!follows_computer(
            r#"{"window.autoDetectColorScheme": false}"#
        ));
        assert!(!follows_computer(r#"{"a": true}"#));
    }
}
