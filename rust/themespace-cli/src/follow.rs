//! Keeps an app in the pair the hub gives it, and gives back what it had. It's one
//! file per app, apart from the history of `themespace apply`.
use std::{
    fs,
    io::Write as _,
    ops::Range,
    path::{Path, PathBuf},
    thread,
};

use serde::{Deserialize, Serialize};
use themespace::{Error, Mode, hub::Pair};

use crate::{
    apps::{App, Command, HUB, desktop::warp_again, hand_over, lost_extension, reload},
    history::run,
    jsonc,
    system::{System, read, remove, write},
};

/// A file the hub changed.
#[derive(Clone, Serialize, Deserialize)]
struct Held {
    path: PathBuf,
    /// Without the hub. Nothing when there was no such file.
    before: Option<String>,
    /// Just before it was last written, in case that never happened.
    was: Option<String>,
    after: String,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    pair: Pair,
    files: Vec<Held>,
    undo: Vec<Command>,
}

impl Held {
    /// What the file would be without the hub, whatever someone did to it since.
    fn without(&self, now: Option<&str>) -> Option<String> {
        let now = now?;
        if now == self.after || Some(now) == self.was.as_deref() {
            return self.before.clone();
        }
        let before = self.before.as_deref().unwrap_or_default();
        let is_json = |ending| ending == "json" || ending == "sublime-settings";
        let back = match self.path.extension().is_some_and(is_json) {
            true => jsonc::take_back(before, &self.after, now).ok(),
            false => put_back(before, &self.after, now),
        };
        let back = back.unwrap_or_else(|| now.to_owned());
        // Nothing of anyone's is left in one the hub made.
        let empty = matches!(back.trim(), "" | "{}");
        (self.before.is_some() || !empty).then_some(back)
    }
}

/// Takes back the lines that changed, if they're still there as they were written.
fn put_back(before: &str, after: &str, now: &str) -> Option<String> {
    let [before, after] = [before, after].map(|t| t.split('\n').collect::<Vec<_>>());
    let mut now: Vec<_> = now.split('\n').map(str::to_owned).collect();
    for (b, a) in changes(&before, &after) {
        if a == (0..0) {
            let next = |line: &String| after.first().is_some_and(|next| line == next);
            let at = now.iter().position(next).unwrap_or(0);
            now.splice(at..at, before[b].iter().map(|line| (*line).to_owned()));
            continue;
        }
        // With as many of the lines above as it takes for there to be one such place.
        let fewest = usize::from(a.is_empty());
        let places = |above: usize| {
            let ours = &after[a.start - above..a.end];
            let is_here = |i: &usize| {
                let here = now[*i..].iter().take(ours.len());
                here.map(|line| &**line).eq(ours.iter().copied())
            };
            (0..now.len()).filter(is_here).collect::<Vec<_>>()
        };
        let found = (fewest..=a.start).map(|above| (above, places(above)));
        let (above, places) = found.into_iter().find(|(_, places)| places.len() < 2)?;
        let at = places.first()? + above;
        now.splice(
            at..at + a.len(),
            before[b].iter().map(|line| (*line).to_owned()),
        );
    }
    Some(now.join("\n"))
}

/// Which lines became which, the last first.
fn changes(before: &[&str], after: &[&str]) -> Vec<(Range<usize>, Range<usize>)> {
    let same = |(a, b): &(&&str, &&str)| a == b;
    let head = before.iter().zip(after).take_while(same).count();
    let (b, a) = (&before[head..], &after[head..]);
    let tail = b.iter().rev().zip(a.iter().rev()).take_while(same).count();
    let (b, a) = (&b[..b.len() - tail], &a[..a.len() - tail]);
    // How many lines are the same from each pair of places to the ends.
    let wide = a.len() + 1;
    let mut same = vec![
        0_u32;
        if b.len() * wide > 4_000_000 {
            0
        } else {
            (b.len() + 1) * wide
        }
    ];
    if same.is_empty() {
        return vec![(head..head + b.len(), head..head + a.len())];
    }
    for i in (0..b.len()).rev() {
        for j in (0..a.len()).rev() {
            same[i * wide + j] = match b[i] == a[j] {
                true => same[(i + 1) * wide + j + 1] + 1,
                false => same[(i + 1) * wide + j].max(same[i * wide + j + 1]),
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut found: Vec<(Range<usize>, Range<usize>)> = Vec::new();
    while i < b.len() || j < a.len() {
        if i < b.len() && j < a.len() && b[i] == a[j] {
            (i, j) = (i + 1, j + 1);
            continue;
        }
        let from = (i, j);
        while (i < b.len() || j < a.len()) && !(i < b.len() && j < a.len() && b[i] == a[j]) {
            let down =
                i < b.len() && (j == a.len() || same[(i + 1) * wide + j] >= same[i * wide + j + 1]);
            if down { i += 1 } else { j += 1 }
        }
        found.push((head + from.0..head + i, head + from.1..head + j));
    }
    found.reverse();
    found
}

fn folder(s: &System) -> PathBuf {
    s.state.join("themespace/hub")
}

fn file(s: &System, app: &App) -> PathBuf {
    folder(s).join(format!("{}.json", app.id))
}

fn kept(s: &System, app: &App) -> Result<Option<Kept>, Error> {
    let path = file(s, app);
    let Some(text) = read(&path)? else {
        return Ok(None);
    };
    let kept = serde_json::from_str(&text);
    kept.map(Some).map_err(|_| {
        Error(format!(
            "What {} had before the hub is damaged: {}",
            app.name,
            path.display()
        ))
    })
}

/// Only for the person: settings can hold secrets.
fn keep(s: &System, app: &App, kept: &Kept) -> Result<(), Error> {
    let failed = |error: std::io::Error| {
        Error(format!(
            "Couldn't keep what was there, so nothing was changed: {error}."
        ))
    };
    let text = serde_json::to_string(kept)
        .map_err(|_| Error("One of those paths has letters it can't keep.".to_owned()))?;
    let mut next = tempfile::NamedTempFile::new_in(folder(s)).map_err(failed)?;
    next.write_all(text.as_bytes()).map_err(failed)?;
    let done = next.persist(file(s, app));
    done.map(drop).map_err(|error| failed(error.error))
}

fn put(path: &Path, text: Option<&str>) -> Result<(), Error> {
    match text {
        Some(text) => write(path, text),
        None => remove(path),
    }
}

/// Two hub windows never change one app at once.
fn alone(s: &System, app: &App) -> Result<fs::File, Error> {
    let lock = || {
        let mut make = fs::DirBuilder::new();
        make.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
        make.create(folder(s))?;
        let file = fs::File::create(folder(s).join(format!("{}.lock", app.id)))?;
        file.lock()?;
        Ok(file)
    };
    lock().map_err(|error: std::io::Error| Error(format!("Couldn't start: {error}.")))
}

/// Whether the hub has changed this app's settings.
pub fn is_kept(s: &System, app: &App) -> bool {
    file(s, app).exists()
}

/// Makes an app wear a pair, or what it had before the hub. It does nothing when
/// that's so already.
pub fn follow(s: &System, app: &App, pair: Option<&Pair>) -> Result<(), Error> {
    if pair.is_none() && !is_kept(s, app) {
        return Ok(());
    }
    let _lock = alone(s, app)?;
    let kept = kept(s, app)?;
    match (pair, kept) {
        (None, None) => Ok(()),
        (Some(pair), Some(kept)) if kept.pair == *pair => Ok(()),
        (Some(pair), kept) => dress(s, app, pair, kept),
        (None, Some(kept)) => give_back(s, app, &kept),
    }
}

fn dress(s: &System, app: &App, pair: &Pair, last: Option<Kept>) -> Result<(), Error> {
    let temporary = tempfile::Builder::new()
        .prefix("themespace-")
        .tempdir()
        .map_err(|error| Error(format!("Couldn't make a temporary folder: {error}.")))?;
    let plan = (app.plan)(s, &pair.as_one(HUB), Mode::System, temporary.path())?;
    let mut files = Vec::new();
    for change in &plan.changes {
        let now = read(&change.path)?;
        let held = last.iter().flat_map(|last| &last.files);
        let held = held.into_iter().find(|held| held.path == change.path);
        files.push(Held {
            path: change.path.clone(),
            before: match held {
                Some(held) => held.without(now.as_deref()),
                None => now.clone(),
            },
            was: now,
            after: change.content.clone(),
        });
    }
    let next = Kept {
        pair: pair.clone(),
        files,
        undo: plan.undo.iter().map(Command::again).collect(),
    };
    keep(s, app, &next)?;
    let changed = |held: &&Held| held.was.as_ref() != Some(&held.after);
    let change = || {
        for (i, held) in next.files.iter().enumerate() {
            if i + 1 == next.files.len() {
                thread::sleep(plan.wait);
            }
            if changed(&held) {
                write(&held.path, &held.after)?;
            }
        }
        hand_over(&plan)?;
        plan.after.iter().try_for_each(run)
    };
    if let Err(error) = change() {
        for held in next.files.iter().filter(changed) {
            put(&held.path, held.was.as_deref())?;
        }
        match &last {
            Some(last) => keep(s, app, last)?,
            None => remove(&file(s, app))?,
        }
        return Err(error);
    }
    show_now(s, app, plan.changes.first().map(|change| &*change.path));
    Ok(())
}

fn give_back(s: &System, app: &App, kept: &Kept) -> Result<(), Error> {
    for held in kept.files.iter().rev() {
        // One that isn't text any more is someone else's now.
        let Ok(now) = read(&held.path) else {
            continue;
        };
        let back = held.without(now.as_deref());
        if back != now {
            put(&held.path, back.as_deref())?;
        }
    }
    // Someone may have removed the extension already.
    if !lost_extension(s, app) {
        kept.undo.iter().try_for_each(run)?;
    }
    remove(&file(s, app))?;
    show_now(s, app, None);
    Ok(())
}

/// It isn't open, or can't be told: then it shows when it next starts.
pub fn show_now(s: &System, app: &App, theme: Option<&Path>) {
    for command in reload(s, app, theme) {
        let _ = run(&command);
    }
    if app.id == "warp" && theme.is_some() {
        let _ = warp_again(s);
    }
}

#[cfg(all(test, unix))]
pub mod tests {
    use std::{os::unix::fs::PermissionsExt as _, path::Component};

    use themespace::Theme;

    use super::*;
    use crate::{apps::APPS, history};

    /// A computer of its own, whose programs only write down what they were asked.
    pub fn computer(folder: &Path, programs: &[&str]) -> System {
        let bin = folder.join("bin");
        fs::create_dir_all(&bin).unwrap();
        // What tells Cursor's own command from a script.
        fs::create_dir_all(folder.join("resources/app")).unwrap();
        let log = folder.join("ran");
        for program in programs {
            let path = bin.join(program);
            let text = format!(
                "#!/bin/sh\necho \"{program} $*\" >> '{}'\n[ ! -e '{}' ] || {{ echo no luck >&2; exit 1; }}\n",
                log.display(),
                bin.join(format!("{program}-fails")).display(),
            );
            fs::write(&path, text).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        System {
            home: folder.join("home"),
            config: folder.join("home/.config"),
            state: folder.join("home/.local/state"),
            data: vec![folder.join("home/.local/share")],
            path: bin.into(),
        }
    }

    fn pair(light: &str, dark: &str) -> Pair {
        let find = |id: &str| Theme::all().iter().find(|t| t.id == id).unwrap().clone();
        Pair {
            light: find(light),
            dark: find(dark),
        }
    }

    fn app(id: &str) -> &'static App {
        APPS.iter().find(|app| app.id == id).unwrap()
    }

    /// Every file under a folder, but for what the hub keeps.
    fn all(folder: &Path) -> Vec<(PathBuf, String)> {
        let mut found = Vec::new();
        for entry in fs::read_dir(folder).into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                found.extend(all(&path));
            } else if !path
                .display()
                .to_string()
                .contains(".local/state/themespace")
            {
                found.push((path.clone(), fs::read_to_string(&path).unwrap()));
            }
        }
        found.sort();
        found
    }

    const SETTINGS: [(&str, &str, &str); 17] = [
        (
            "warp",
            "warp-terminal/settings.toml",
            "# mine\n[appearance]\nx = 1\n\n[appearance.themes]\ntheme = \"dracula\"\n",
        ),
        (
            "konsole",
            "konsolerc",
            "[General]\nConfigVersion=1\n\n[Desktop Entry]\nDefaultProfile=Gone.profile\n",
        ),
        (
            "sublime",
            "sublime-text/Packages/User/Preferences.sublime-settings",
            "// mine\n{\n\t\"font_size\": 11, // big\n\t\"color_scheme\": \"Mariana.sublime-color-scheme\",\n}\n",
        ),
        (
            "vesktop",
            "vesktop/settings/settings.json",
            "{\n    \"autoUpdate\": true,\n    \"enabledThemes\": [\n        \"mine.css\"\n    ]\n}",
        ),
        (
            "ghostty",
            "ghostty/config",
            "font-size = 12\ntheme = mine\n",
        ),
        (
            "zed",
            "zed/settings.json",
            "{\n  // mine\n  \"theme\": \"One\"\n}\n",
        ),
        ("tmux", "tmux/tmux.conf", "set -g mouse on\n"),
        (
            "alacritty",
            "alacritty/alacritty.toml",
            "[general]\nlive_config_reload = true\n\n[colors.primary]\nbackground = \"#111111\"\n\n[font]\nsize = 9 # small\n",
        ),
        (
            "foot",
            "foot/foot.ini",
            "font=mono:size=9\n[colors]\nbackground=111111\n[mouse]\nhide-when-typing=yes\n",
        ),
        (
            "wezterm",
            "wezterm/wezterm.lua",
            "local wezterm = require(\"wezterm\")\nlocal c = {}\nc.font_size = 9\nreturn c\n",
        ),
        (
            "zellij",
            "zellij/config.kdl",
            "theme \"mine\"\nkeybinds {\n  theme \"not one\"\n}\nmouse_mode true\n",
        ),
        (
            "starship",
            "starship.toml",
            "palette = \"mine\"\nadd_newline = false\n\n[palettes.mine]\nred = \"#ff0000\"\n\n[character]\nsuccess_symbol = \"x\"\n",
        ),
        ("neovim", "nvim/init.lua", "vim.o.number = true\n"),
        (
            "helix",
            "helix/config.toml",
            "theme = \"mine\"\n\n[editor]\nmouse = false\n",
        ),
        (
            "btop",
            "btop/btop.conf",
            "color_theme = \"Default\"\ntruecolor = true\n",
        ),
        (
            "lazygit",
            "lazygit/config.yml",
            "git:\n  paging: {}\ngui:\n  theme:\n    activeBorderColor:\n      - red\n  mouseEvents: true\n",
        ),
        (
            "rofi",
            "rofi/config.rasi",
            "configuration { modi: \"run\"; }\n@theme \"mine\"\n",
        ),
    ];

    /// To see one in the real app: `WEAR="kitty nord dracula"`, light then dark, or
    /// only `kitty` to give it back. It changes the settings under `HOME`.
    #[test]
    #[ignore = "changes the settings of real apps"]
    fn wear() {
        let asked = std::env::var("WEAR").expect("WEAR says which app");
        let asked: Vec<_> = asked.split_whitespace().collect();
        let pair = asked.get(1).map(|light| pair(light, asked[2]));
        follow(&System::here().unwrap(), app(asked[0]), pair.as_ref()).unwrap();
    }

    #[test]
    fn an_app_gets_every_byte_back_after_many_themes() {
        for (id, file, text) in SETTINGS {
            let folder = tempfile::tempdir().unwrap();
            let s = computer(folder.path(), &["ghostty", "tmux", "busctl"]);
            write(&s.config.join(file), text).unwrap();
            let before = all(&s.home);
            follow(&s, app(id), Some(&pair("nord", "dracula"))).unwrap();
            let one = all(&s.home);
            assert_ne!(one, before, "{id}");
            follow(&s, app(id), Some(&pair("gruvbox", "gruvbox"))).unwrap();
            let two = all(&s.home);
            // The same files, in other colors.
            assert_eq!(one.len(), two.len(), "{id}");
            assert_ne!(one, two, "{id}");
            follow(&s, app(id), None).unwrap();
            assert_eq!(all(&s.home), before, "{id}");
            assert!(!is_kept(&s, app(id)));
        }
    }

    #[test]
    fn what_someone_changed_since_stays() {
        for (id, file, text) in SETTINGS {
            let folder = tempfile::tempdir().unwrap();
            let s = computer(folder.path(), &["ghostty", "tmux"]);
            let path = s.config.join(file);
            write(&path, text).unwrap();
            follow(&s, app(id), Some(&pair("nord", "nord"))).unwrap();
            let edit = |text: &str| match id {
                "zed" | "sublime" | "vesktop" => text.replacen('{', "{\n  \"vim\": true,", 1),
                "wezterm" | "neovim" => format!("-- new\n{text}"),
                "zellij" | "rofi" => format!("// new\n{text}"),
                _ => format!("# new\n{text}"),
            };
            let now = read(&path).unwrap().unwrap();
            fs::write(&path, edit(&now)).unwrap();
            // It isn't lost with the next theme either.
            follow(&s, app(id), Some(&pair("dracula", "dracula"))).unwrap();
            let next = read(&path).unwrap().unwrap();
            match id {
                // Its colors are in the same file.
                "alacritty" | "foot" | "lazygit" | "starship" => assert_ne!(next, edit(&now)),
                _ => assert_eq!(next, edit(&now), "{id}"),
            }
            assert!(next.contains("new\n") || next.contains("vim"), "{id}");
            follow(&s, app(id), None).unwrap();
            assert_eq!(read(&path).unwrap().unwrap(), edit(text), "{id}");
        }
    }

    /// What those that have to be opened once would have made.
    fn opened(s: &System) -> Vec<(PathBuf, String)> {
        let vault = s.home.join("Notes");
        fs::create_dir_all(vault.join(".obsidian")).unwrap();
        let list = format!(r#"{{"vaults":{{"a":{{"path":{vault:?},"open":true}}}}}}"#);
        write(&s.config.join("obsidian/obsidian.json"), &list).unwrap();
        for version in ["9.1", "26.1"] {
            let path = s.config.join("smartgit").join(version);
            write(&path.join("light-patch.theme"), "# mine\n").unwrap();
        }
        write(&s.state.join("gitcomet/session.json"), GITCOMET).unwrap();
        all(&s.home)
    }

    const GITCOMET: &str = r#"{"version":6,"theme_mode":null,"sidebar_width":null}"#;

    #[test]
    fn the_newest_smartgit_every_vault_and_gitcomet_wear_it() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &[]);
        let had = opened(&s);
        for id in ["smartgit", "obsidian", "gitcomet"] {
            assert!((app(id).found)(&s), "{id}");
            follow(&s, app(id), Some(&pair("nord", "dracula"))).unwrap();
        }
        let read = |path: PathBuf| read(&path).unwrap().unwrap();
        let old = read(s.config.join("smartgit/9.1/light-patch.theme"));
        let new = read(s.config.join("smartgit/26.1/light-patch.theme"));
        assert!(old == "# mine\n" && new.contains("background1="));
        let vault = s.home.join("Notes/.obsidian");
        assert!(read(vault.join("appearance.json")).contains("\"cssTheme\": \"ThemeSpace hub\""));
        assert!(vault.join("themes/ThemeSpace hub/manifest.json").exists());
        let session = s.state.join("gitcomet/session.json");
        assert!(read(session.clone()).contains(r#""theme_mode":"themespace_hub_dark""#));
        for id in ["smartgit", "obsidian", "gitcomet"] {
            follow(&s, app(id), None).unwrap();
        }
        assert_eq!(all(&s.home), had);
        assert_eq!(read(session), GITCOMET);
    }

    #[test]
    fn every_app_can_be_given_a_theme_before_it_has_settings() {
        for app in APPS.iter() {
            let folder = tempfile::tempdir().unwrap();
            let s = computer(folder.path(), &["code", "cursor", "codium", "bat"]);
            let had = opened(&s);
            follow(&s, app, Some(&pair("nord", "dracula"))).unwrap();
            assert!(all(&s.home) != had, "{}", app.id);
            // Every place in a file was filled.
            for (path, text) in all(&s.home) {
                assert!(!text.contains("{{"), "{}", path.display());
            }
            follow(&s, app, None).unwrap();
            assert_eq!(all(&s.home), had, "{}", app.id);
        }
    }

    #[test]
    fn apply_stays_in_an_apps_own_folders_and_undo_gives_all_back() {
        for name in ["a/../../../b", "..", r#"*/ "x": 'y' {{"#, "Ros\u{200d}é 🌹"] {
            for mode in [Mode::Dark, Mode::Light, Mode::System] {
                for app in APPS.iter() {
                    let folder = tempfile::tempdir().unwrap();
                    let programs = ["code", "cursor", "codium", "bat", "tmux"];
                    let s = computer(folder.path(), &programs);
                    let mut had = opened(&s);
                    for (id, path, text) in SETTINGS {
                        if id == app.id {
                            write(&s.config.join(path), text).unwrap();
                            had = all(&s.home);
                        }
                    }
                    let mut theme = pair("nord", "dracula").as_one("x");
                    name.clone_into(&mut theme.name);
                    let plan = (app.plan)(&s, &theme, mode, folder.path()).unwrap();
                    for change in &plan.changes {
                        let up = change.path.components().any(|c| c == Component::ParentDir);
                        assert!(!up, "{}: {}", app.id, change.path.display());
                        assert!(change.path.starts_with(&s.home), "{}", app.id);
                    }
                    history::apply(&s, app, &theme, mode, &plan).unwrap();
                    assert!(all(&s.home) != had, "{}", app.id);
                    history::undo(&s, None, false).unwrap();
                    assert_eq!(all(&s.home), had, "{}: {name}", app.id);
                }
            }
        }
    }

    #[test]
    fn what_someone_took_out_or_changed_around_ours_stays() {
        let before = "a\nb\nc\nd\ne\n";
        let after = "a\nX\nc\ne\nY\n";
        assert_eq!(put_back(before, after, after).unwrap(), before);
        let now = "0\na\nX\nc\nnew\ne\nY\n";
        // Where a line went, only the one above it tells.
        assert_eq!(
            put_back(before, after, now).unwrap(),
            "0\na\nb\nc\nd\nnew\ne\n"
        );
        assert!(put_back(before, after, "a\nZ\nc\ne\nY\n").is_none());
    }

    #[test]
    fn vs_code_installs_one_extension_and_then_only_its_colors_change() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["code"]);
        let code = app("vscode");
        follow(&s, code, Some(&pair("nord", "nord"))).unwrap();
        // What the real one would have done.
        let extensions = s.home.join(".vscode/extensions");
        let name = "themespace-local.themespace-hub-0.1.0";
        let themes = extensions.join(name).join("themes");
        fs::create_dir_all(&themes).unwrap();
        let list = extensions.join("extensions.json");
        fs::write(&list, format!(r#"[{{"relativeLocation":"{name}"}}]"#)).unwrap();
        follow(&s, code, Some(&pair("gruvbox", "dracula"))).unwrap();
        let ran = || fs::read_to_string(folder.path().join("ran")).unwrap();
        assert_eq!(ran().matches("--install-extension").count(), 1);
        let dark = fs::read_to_string(themes.join("themespace-hub-dark.json")).unwrap();
        let color = pair("dracula", "dracula").dark;
        let color = color.palette(themespace::Appearance::Dark).unwrap();
        assert!(dark.contains(&color.background.to_string()));
        follow(&s, code, None).unwrap();
        assert!(ran().ends_with("--uninstall-extension themespace-local.themespace-hub\n"));
        assert_eq!(read(&(code.file)(&s)).unwrap(), None);
        // It leaves the folder behind, and still has to install it again.
        fs::write(&list, "[]").unwrap();
        follow(&s, code, Some(&pair("nord", "nord"))).unwrap();
        assert_eq!(ran().matches("--install-extension").count(), 2);
    }

    #[test]
    fn a_script_called_cursor_is_never_asked() {
        let folder = tempfile::tempdir().unwrap();
        let mut s = computer(folder.path(), &["cursor"]);
        let script = tempfile::tempdir().unwrap();
        let other = computer(script.path(), &["cursor"]);
        fs::remove_dir_all(script.path().join("resources")).unwrap();
        assert!(!(app("cursor").found)(&other));
        s.path = std::env::join_paths([&other.path, &s.path]).unwrap();
        follow(&s, app("cursor"), Some(&pair("nord", "nord"))).unwrap();
        assert!(folder.path().join("ran").exists());
        assert!(!script.path().join("ran").exists());
    }

    #[test]
    fn a_cursor_thats_only_in_the_menu_is_found() {
        let folder = tempfile::tempdir().unwrap();
        let mut s = computer(folder.path(), &[]);
        assert!(!(app("cursor").found)(&s));
        let unpacked = folder.path().join("opt");
        let own = unpacked.join("usr/share/cursor/bin/cursor");
        write(&own, "").unwrap();
        fs::create_dir_all(unpacked.join("usr/share/cursor/resources/app")).unwrap();
        let entry = format!("[Desktop Entry]\nExec={}/AppRun %F\n", unpacked.display());
        s.data.push(folder.path().join("share"));
        write(&s.data[1].join("applications/cursor.desktop"), &entry).unwrap();
        assert!((app("cursor").found)(&s));
    }

    #[test]
    fn vesktop_from_flatpak_keeps_its_settings_in_its_own_folder() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &[]);
        let own = s.home.join(".var/app/dev.vencord.Vesktop/config/vesktop");
        let text = r#"{"autoUpdate":true}"#;
        write(&own.join("settings/settings.json"), text).unwrap();
        let had = all(&s.home);
        assert!((app("vesktop").found)(&s));
        follow(&s, app("vesktop"), Some(&pair("nord", "dracula"))).unwrap();
        let settings = read(&own.join("settings/settings.json")).unwrap().unwrap();
        assert!(settings.contains("enabledThemes"));
        assert!(!s.config.join("vesktop").exists());
        follow(&s, app("vesktop"), None).unwrap();
        assert_eq!(all(&s.home), had);
    }

    #[test]
    fn zed_keeps_the_settings_file_it_watches() {
        use std::os::unix::fs::MetadataExt as _;
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &[]);
        let path = (app("zed").file)(&s);
        write(&path, "{}").unwrap();
        let watched = || fs::metadata(&path).unwrap().ino();
        let before = watched();
        follow(&s, app("zed"), Some(&pair("nord", "nord"))).unwrap();
        assert!(read(&path).unwrap().unwrap().contains(HUB));
        follow(&s, app("zed"), None).unwrap();
        assert_eq!(read(&path).unwrap().unwrap(), "{}");
        assert_eq!(watched(), before);
    }

    #[test]
    fn an_open_tmux_lets_go_of_the_theme() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["tmux"]);
        let own = (app("tmux").file)(&s);
        write(&own, "set -g mouse on\n").unwrap();
        follow(&s, app("tmux"), Some(&pair("nord", "nord"))).unwrap();
        let theme = s.config.join("tmux/themes/themespace-hub-dark.conf");
        let theme = read(&theme).unwrap().unwrap();
        follow(&s, app("tmux"), None).unwrap();
        let ran = fs::read_to_string(folder.path().join("ran")).unwrap();
        let last = ran.lines().last().unwrap();
        for line in theme.lines().filter(|line| line.starts_with("set")) {
            let name = line.split(' ').nth(2).unwrap();
            assert!(last.contains(&format!("set -gu {name} ;")), "{name}");
        }
        assert!(last.ends_with(&format!("; source-file {}", own.display())));
    }

    #[test]
    fn every_open_ghostty_is_told() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["busctl"]);
        let list = r#"[{"name":":1.4","process":"zed"},{"name":":1.7","process":"ghostty"},{"name":":1.9","process":"ghostty"}]"#;
        let busctl = folder.path().join("bin/busctl");
        let mut text = fs::read_to_string(&busctl).unwrap();
        text.push_str(&format!("[ \"$2\" != list ] || echo '{list}'\n"));
        fs::write(&busctl, text).unwrap();
        follow(&s, app("ghostty"), Some(&pair("nord", "nord"))).unwrap();
        let ran = fs::read_to_string(folder.path().join("ran")).unwrap();
        let told: Vec<_> = ran
            .lines()
            .filter(|l| l.contains("reload-config"))
            .collect();
        assert_eq!(told.len(), 2, "{ran}");
        assert!(told[0].contains(" :1.7 ") && told[1].contains(" :1.9 "));
    }

    #[test]
    fn one_that_fails_keeps_what_it_had() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["code"]);
        let settings = (app("vscode").file)(&s);
        write(&settings, "{ \"a\": 1 }").unwrap();
        let stop = folder.path().join("bin/code-fails");
        fs::write(&stop, "").unwrap();
        let error = follow(&s, app("vscode"), Some(&pair("nord", "nord"))).unwrap_err();
        assert!(error.0.contains("no luck"), "{error}");
        assert_eq!(read(&settings).unwrap().unwrap(), "{ \"a\": 1 }");
        assert!(!is_kept(&s, app("vscode")));
        fs::remove_file(stop).unwrap();
        follow(&s, app("vscode"), Some(&pair("nord", "nord"))).unwrap();
        assert!(read(&settings).unwrap().unwrap().contains(HUB));
    }

    #[test]
    fn what_it_keeps_is_only_for_the_person() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["ghostty"]);
        follow(&s, app("ghostty"), Some(&pair("nord", "nord"))).unwrap();
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&file(&s, app("ghostty"))), 0o600);
        assert_eq!(mode(&super::folder(&s)), 0o700);
    }
}
