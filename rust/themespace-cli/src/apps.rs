//! The apps it can theme, and what it would change in each. Nothing here
//! changes anything.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use themespace::{Appearance, Colors, Error, Mode, Theme, slugify};
use zip::{ZipWriter, write::SimpleFileOptions};

use crate::{
    files::{self, File, Json, map, mode_name},
    jsonc,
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
    /// Run after the files are in place, and what undoing needs instead.
    pub after: Vec<Command>,
    pub undo: Vec<Command>,
    /// What the person still has to do, if anything.
    pub note: Option<String>,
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
    /// The folder is a temporary one, for the package.
    pub plan: fn(&System, &Theme, Mode, &Path) -> Result<Plan, Error>,
}

pub const APPS: [App; 5] = [
    App {
        id: "ghostty",
        name: "Ghostty",
        found: |s| s.which("ghostty").is_some() || s.config.join("ghostty").exists(),
        starts: &["ghostty"],
        icons: &["com.mitchellh.ghostty"],
        file: ghostty_file,
        also: "",
        plan: ghostty,
    },
    App {
        id: "vscode",
        name: "VS Code",
        found: |s| s.which("code").is_some(),
        starts: &["code"],
        icons: &["vscode", "com.visualstudio.code"],
        file: vscode_file,
        also: "Installs one extension, called ThemeSpace hub.",
        plan: vscode,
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
        plan: zed,
    },
    App {
        id: "bat",
        name: "bat",
        found: |s| s.which("bat").is_some(),
        starts: &[],
        icons: &[],
        file: |s| bat_files(s).1,
        also: "Shows from the next time it runs.",
        plan: bat,
    },
    App {
        id: "tmux",
        name: "tmux",
        found: |s| s.which("tmux").is_some(),
        starts: &[],
        icons: &[],
        file: tmux_file,
        also: "It can't tell light from dark, so it always wears the dark one.",
        plan: tmux,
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
        note: Some("Reload it with Ctrl+Shift+, (or Cmd+Shift+, on macOS).".to_owned()),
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

fn vscode_file(s: &System) -> PathBuf {
    let folder = if cfg!(target_os = "macos") {
        s.home.join("Library/Application Support/Code")
    } else if cfg!(windows) {
        variable("APPDATA")
            .unwrap_or_else(|| s.home.join("AppData/Roaming"))
            .join("Code")
    } else {
        s.config.join("Code")
    };
    folder.join("User").join("settings.json")
}

/// Where the hub's extension is, while it's installed. VS Code leaves the folder
/// behind when it removes one, so only its list tells.
pub fn hub_extension(s: &System) -> Option<PathBuf> {
    let folder = s.home.join(".vscode/extensions");
    let name = format!("{}.{}-{}", files::PUBLISHER, slugify(HUB), files::GENERATOR);
    let list = read(&folder.join("extensions.json")).ok()??;
    let path = folder.join(&name);
    (list.contains(&name) && path.exists()).then_some(path)
}

fn vscode(s: &System, theme: &Theme, mode: Mode, temporary: &Path) -> Result<Plan, Error> {
    let path = vscode_file(s);
    let code = s
        .which("code")
        .ok_or_else(|| Error("The code command isn't installed.".to_owned()))?;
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
    let command = |args: [PathBuf; 2], why: &str| Command {
        run: [code.clone()].into_iter().chain(args).collect(),
        why: why.to_owned(),
    };
    let mut install = command(
        ["--install-extension".into(), package.clone()],
        "install the theme",
    );
    install.run.push("--force".into());
    let mut changes = vec![Change {
        content: jsonc::set(&text, &values)?,
        path,
        why: format!("Set the color theme to {}", theme.name),
    }];
    // VS Code reads the hub's again when they change, so once is enough.
    if let Some(installed) = hub_extension(s).filter(|_| theme.name == HUB) {
        changes.extend(extension.themes.into_iter().map(|file| Change {
            path: installed.join(file.path),
            content: file.content,
            why: "Change the colors".to_owned(),
        }));
        return Ok(Plan {
            changes,
            undo: vec![command(
                ["--uninstall-extension".into(), identity.into()],
                "remove the theme",
            )],
            ..Plan::default()
        });
    }
    Ok(Plan {
        changes,
        undo: vec![command(
            ["--uninstall-extension".into(), identity.into()],
            "remove the theme",
        )],
        after: vec![install],
        package: Some((package, vsix(theme, extension))),
        note: None,
    })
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
        note: Some(format!(
            "Reload it with: tmux source-file {}",
            path.display()
        )),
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

/// How to make one that's open show it now, if it can be told to.
pub fn reload(s: &System, app: &App, theme: Option<&Path>) -> Vec<Command> {
    let runs = match (app.id, theme) {
        ("ghostty", _) => ghosttys(s),
        ("tmux", theme) => {
            let words = match theme {
                Some(theme) => vec!["source-file".into(), theme.to_owned()],
                None => tmux_own(s),
            };
            let run = |tmux| std::iter::once(tmux).chain(words).collect();
            s.which("tmux").map(run).into_iter().collect()
        }
        _ => Vec::new(),
    };
    let command = |run| Command {
        run,
        why: "show it now".to_owned(),
    };
    runs.into_iter().map(command).collect()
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
    let own = tmux_file(s);
    if own.exists() {
        words.extend(["source-file".into(), own]);
    }
    words
}

/// Asks each open Ghostty, as one started from a terminal hasn't its name on the
/// bus. Never a signal: a Ghostty from before it had one would end.
fn ghosttys(s: &System) -> Vec<Vec<PathBuf>> {
    let Some(busctl) = s.which("busctl") else {
        return Vec::new();
    };
    let list = std::process::Command::new(&busctl)
        .args(["--user", "list", "--unique", "--json=short"])
        .output();
    let list = list.map(|list| list.stdout).unwrap_or_default();
    let list: Vec<serde_json::Value> = serde_json::from_slice(&list).unwrap_or_default();
    let is_ghostty = |one: &&serde_json::Value| {
        let process = one["process"].as_str();
        process.is_some_and(|process| process.contains("ghostty"))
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
    let names = list.iter().filter(is_ghostty);
    names
        .filter_map(|one| one["name"].as_str())
        .map(ask)
        .collect()
}

/// Puts the package where its command looks for it.
pub fn hand_over(plan: &Plan) -> Result<(), Error> {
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
