//! Keeps an app in the pair the hub gives it, and gives back what it had. It's one
//! file per app, apart from the history of `themespace apply`.
use std::{
    fs,
    io::{self, Write as _},
    ops::Range,
    path::{Path, PathBuf},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use themespace::{Appearance, Error, Mode, Theme, hub::Pair};

use crate::{
    apps::{
        App, Command, HUB, How, Shows,
        desktop::{obsidian_again, warp_again},
        hand_over, panel, reload,
    },
    history::{run, run_within},
    jsonc,
    picks::{self, Pick},
    plugins,
    running::{self, PATIENCE},
    system::{System, read, remove, write},
};

/// How long the panel takes to change several settings.
pub const SETTLING: Duration = Duration::from_millis(400);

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
    /// When it got its first theme, and this one, in seconds since 1970.
    #[serde(default)]
    first: u64,
    #[serde(default)]
    at: u64,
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

/// Removes the folders that were made for a file and are empty now, up to the one with
/// ThemeSpace's name.
fn leave_folders(file: &Path) {
    let is_ours = |folder: &&Path| {
        let name = folder.file_name().unwrap_or_default();
        name.to_string_lossy()
            .to_lowercase()
            .starts_with("themespace")
    };
    let above: Vec<_> = file.ancestors().skip(1).take(3).collect();
    if let Some(last) = above.iter().position(is_ours) {
        for folder in &above[..=last] {
            // One with something in it stays.
            let _ = fs::remove_dir(folder);
        }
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

/// What someone picked in its settings, in place of the hub's theme.
fn pick_in(s: &System, app: &App, held: &Held, now: Option<&str>) -> Option<Pick> {
    let is_it = app.picks && held.path == (app.file)(s);
    picks::picked(now.filter(|_| is_it)?).ok()?
}

/// A file as the hub left it, but for what someone changed that isn't the theme.
fn unpicked(s: &System, app: &App, held: &Held, now: Option<&str>) -> Option<String> {
    let now = now?;
    Some(if !app.picks {
        now.to_owned()
    } else if held.path == (app.file)(s) {
        picks::without(now, &held.after).unwrap_or_else(|_| now.to_owned())
    } else {
        panel::without(&held.path, now, &held.after)
    })
}

/// What someone picked in ThemeSpace's panel inside an app, since the hub gave it a theme.
pub fn picked_in_panel(s: &System, app: &App) -> Option<Pair> {
    let kept = kept(s, app).ok()??;
    panel::picked(s, app, &kept.pair)
}

/// Takes that in. The panel put it on itself, and it may have a newer one by now, so
/// nothing is written.
pub fn adopt(s: &System, app: &App, pair: &Pair) -> Result<(), Error> {
    let lock = alone(s, app)?;
    let Some(mut kept) = kept(s, app)? else {
        drop(lock);
        return follow(s, app, Some(pair));
    };
    kept.pair = pair.clone();
    keep(s, app, &kept)
}

fn written(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|about| about.modified()).ok()
}

/// Whether which theme it has on was only just written, so there may be more.
pub fn is_settling(s: &System, app: &App) -> bool {
    let age = written(&(app.file)(s)).and_then(|at| at.elapsed().ok());
    age.is_some_and(|age| age < SETTLING)
}

/// Whether the panel has yet to tell the app what it has on.
fn is_ahead(s: &System, app: &App) -> bool {
    let panel = panel::settings(s, app).and_then(|path| written(&path));
    let settings = written(&(app.file)(s));
    panel.zip(settings).is_some_and(|(panel, at)| panel > at)
}

/// The files that say what someone picked inside it.
pub fn picked_in(s: &System, app: &App) -> Vec<PathBuf> {
    let panel = panel::settings(s, app);
    panel.into_iter().chain([(app.file)(s)]).collect()
}

/// What someone picked inside an app the hub gave a theme. It fails while its settings
/// can't be read, as when they're being written.
pub fn picked(s: &System, app: &App) -> Result<Option<Pick>, Error> {
    if !app.picks || !is_kept(s, app) {
        return Ok(None);
    }
    if is_settling(s, app) || is_ahead(s, app) {
        return Err(Error("Its settings are being changed.".to_owned()));
    }
    let settings = read(&(app.file)(s))?;
    settings.map_or(Ok(None), |settings| picks::picked(&settings))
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
    let plan = app.dress(s, pair, temporary.path())?;
    let mut files = Vec::new();
    for change in &plan.changes {
        let now = read(&change.path)?;
        let held = last.iter().flat_map(|last| &last.files);
        let held = held.into_iter().find(|held| held.path == change.path);
        files.push(Held {
            path: change.path.clone(),
            before: match held {
                Some(held) => held.without(unpicked(s, app, held, now.as_deref()).as_deref()),
                None => now.clone(),
            },
            was: now,
            after: change.content.clone(),
        });
    }
    let at = SystemTime::now().duration_since(UNIX_EPOCH);
    let at = at.map_or(0, |at| at.as_secs());
    let next = Kept {
        pair: pair.clone(),
        first: last.as_ref().map_or(at, |last| last.first),
        at,
        files,
        undo: match &last {
            // It's only the hub's to remove if the hub installed it, now or before.
            Some(last) if plan.undo.is_empty() => &last.undo,
            _ => &plan.undo,
        }
        .iter()
        .map(Command::again)
        .collect(),
    };
    keep(s, app, &next)?;
    let changed = |held: &&Held| held.was.as_ref() != Some(&held.after);
    let is_stale = |held: &Held| read(&held.path).ok().is_some_and(|now| now != held.was);
    let change = || {
        for (i, held) in next.files.iter().enumerate() {
            // The app may have written its settings meanwhile, which stay.
            if plan.pause(i) && next.files[i..].iter().any(is_stale) {
                return Ok(false);
            }
            if changed(&held) {
                write(&held.path, &held.after)?;
            }
        }
        hand_over(&plan)?;
        plan.after.iter().try_for_each(run)?;
        Ok(true)
    };
    let done = change();
    if matches!(done, Ok(false)) {
        return dress(s, app, pair, Some(next));
    }
    if let Err(error) = done {
        for held in next.files.iter().filter(changed) {
            // It may not have come this far.
            if is_stale(held) {
                put(&held.path, held.was.as_deref())?;
            }
        }
        match &last {
            Some(last) => keep(s, app, last)?,
            None => remove(&file(s, app))?,
        }
        return Err(error);
    }
    let worn = pair.as_one(HUB);
    show_now(s, app, Some((&worn, Mode::System)), plan.first());
    Ok(())
}

fn give_back(s: &System, app: &App, kept: &Kept) -> Result<(), Error> {
    for held in kept.files.iter().rev() {
        // One that isn't text any more is someone else's now.
        let Ok(now) = read(&held.path) else {
            continue;
        };
        let pick = pick_in(s, app, held, now.as_deref());
        let mut back = held.without(unpicked(s, app, held, now.as_deref()).as_deref());
        if let Some(pick) = pick {
            let own = back.as_deref().unwrap_or_default();
            back = picks::keep(own, &pick).ok().or(back);
        }
        if back != now {
            put(&held.path, back.as_deref())?;
        }
        if back.is_none() {
            leave_folders(&held.path);
        }
    }
    // Someone may have removed the extension already.
    if !panel::is_gone(s, app) {
        kept.undo.iter().try_for_each(run)?;
    }
    remove(&file(s, app))?;
    if app.id == "zellij" {
        let _ = fs::remove_file(s.data[0].join(plugins::ZELLIJ_AT));
    }
    panel::forget(s, app);
    show_now(s, app, None, None);
    Ok(())
}

/// Shows it in those that are open, or their own colors, given its first file. One that
/// can't be told shows it when it next starts.
pub fn show_now(s: &System, app: &App, worn: Option<(&Theme, Mode)>, file: Option<&Path>) {
    let tell = || {
        let all = reload(s, app, file);
        for command in &all {
            let _ = run_within(command, Some(PATIENCE));
        }
        !all.is_empty()
    };
    // While it's still busy with the last time, it misses this one.
    if tell() && app.id == "kitty" {
        thread::sleep(Duration::from_millis(500));
        tell();
        // It would take painted colors for its own.
        thread::sleep(Duration::from_millis(300));
    }
    if app.live.how == How::Painted {
        let colors = worn.map(|(theme, mode)| {
            let mode = match mode {
                Mode::Light => Appearance::Light,
                // Only kitty can tell them apart by itself.
                Mode::System if app.id == "kitty" => running::appearance(s),
                _ => Appearance::Dark,
            };
            let has = theme.palette(mode).is_some();
            (
                theme,
                if has {
                    mode
                } else {
                    theme.default_appearance()
                },
            )
        });
        running::paint(s, app, colors);
    }
    let _ = match app.id {
        "warp" if worn.is_some() => warp_again(s),
        "obsidian" if worn.is_some() => obsidian_again(s, app),
        _ => Ok(()),
    };
}

/// Whether one is open that only shows this theme once it's restarted.
pub fn is_behind(s: &System, app: &App) -> bool {
    if !app.live.needs_restart() {
        return false;
    }
    let Ok(Some(kept)) = kept(s, app) else {
        return false;
    };
    let since = match app.live.change {
        Shows::Restart => kept.at,
        _ => kept.first,
    };
    // It can only be told to a second or two.
    let is_older = |one: &running::Process| one.started + 2 < since;
    running::of(s, app).iter().any(is_older)
}

/// Closes an app and opens it again, in the theme it should wear.
pub fn restart(
    s: &System,
    app: &App,
    pair: Option<&Pair>,
    start: fn(&Path) -> io::Result<()>,
) -> Result<(), Error> {
    if !running::close(s, app) {
        let text = "It's still open. Close it yourself, and open it again.";
        return Err(Error(text.to_owned()));
    }
    // It may have written its settings over ours while it closed.
    if let Some(pair) = pair {
        let _lock = alone(s, app)?;
        let kept = kept(s, app)?;
        dress(s, app, pair, kept)?;
    }
    let program = app.starts.iter().find_map(|name| s.which(name));
    let started = program.map(|program| start(&program));
    match started {
        Some(Ok(())) => Ok(()),
        _ => Err(Error("It's closed, but couldn't be opened.".to_owned())),
    }
}

#[cfg(all(test, unix))]
pub mod tests {
    use std::{os::unix::fs::PermissionsExt as _, path::Component};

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
            proc: folder.join("proc"),
            terminals: folder.join("pts"),
        }
    }

    /// An open program of this computer, started a day after the last.
    pub fn opens(s: &System, id: u32, name: &str) -> PathBuf {
        let at = s.proc.join(id.to_string());
        let home = format!(
            "HOME={}\0XDG_RUNTIME_DIR={}\0",
            s.home.display(),
            s.proc.display()
        );
        write(&at.join("environ"), &home).unwrap();
        write(&at.join("comm"), &format!("{name}\n")).unwrap();
        let ticks = id * 100;
        let stat = format!("{id} (a) b) S {}{ticks} 0", "0 ".repeat(18));
        write(&at.join("stat"), &stat).unwrap();
        write(&s.proc.join("stat"), "cpu 1\nbtime 1000\n").unwrap();
        // It listens to every signal.
        write(&at.join("status"), "SigCgt:\tffffffffffffffff\n").unwrap();
        at
    }

    /// Gives it a window, and says where what's sent there goes.
    fn window(s: &System, program: &Path, number: u32) -> PathBuf {
        fs::create_dir_all(program.join("fd")).unwrap();
        std::os::unix::fs::symlink("/dev/ptmx", program.join(format!("fd/{number}"))).unwrap();
        let about = format!("pos:\t0\ntty-index:\t{number}\n");
        write(&program.join(format!("fdinfo/{number}")), &about).unwrap();
        let shown = s.terminals.join(number.to_string());
        write(&shown, "").unwrap();
        shown
    }

    fn ran(folder: &Path) -> String {
        read(&folder.join("ran")).unwrap().unwrap_or_default()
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
                found.push((
                    path.clone(),
                    String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned(),
                ));
            }
        }
        found.sort();
        found
    }

    const SETTINGS: [(&str, &str, &str); 25] = [
        (
            "claude",
            "../.claude/settings.json",
            "{\n  \"theme\": \"dark-ansi\",\n  \"permissions\": {\n    \"allow\": [\"Bash(ls)\"]\n  }\n}\n",
        ),
        (
            "opencode",
            "opencode/cli.json",
            "{\n  // mine\n  \"theme\": {\n    \"name\": \"nord\"\n  },\n  \"mouse\": true\n}\n",
        ),
        (
            "yazi",
            "yazi/theme.toml",
            "[flavor]\ndark = \"mine\" # good\n\n[mgr]\nborder_symbol = \"|\"\n",
        ),
        (
            "k9s",
            "k9s/config.yaml",
            "k9s:\n  refreshRate: 2\n  ui:\n    logoless: true\n    skin: mine\n  thresholds:\n    cpu:\n      critical: 90\n",
        ),
        (
            "micro",
            "micro/settings.json",
            "{\n    \"autosu\": true,\n    \"colorscheme\": \"simple\"\n}\n",
        ),
        (
            "vim",
            "../.vimrc",
            "set number\nset background=dark\ncolorscheme desert\n\" done\n",
        ),
        (
            "lazydocker",
            "lazydocker/config.yml",
            "gui:\n  scrollHeight: 2\n  theme:\n    activeBorderColor:\n      - green\nlogs:\n  since: 60m\n",
        ),
        (
            "cava",
            "cava/config",
            "[general]\nbars = 0\n\n[color]\n; mine\nforeground = red\n\n[smoothing]\nmonstercat = 1\n",
        ),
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

    /// Whose whole file, or setting, is the hub's while it has a theme.
    const WHOLE: [(&str, &str, &str); 6] = [
        (
            "gitui",
            "gitui/theme.ron",
            "(\n    line_break: Some(\"\"),\n    tag_fg: Some(\"Red\"),\n)\n",
        ),
        (
            "eza",
            "eza/theme.yml",
            "filekinds:\n  normal: { foreground: Red }\n",
        ),
        (
            "gnome-terminal",
            "dconf/user/org/gnome/terminal/legacy/profiles:/default",
            "'5f3a9c1e-2b7d-4c06-9e1a-7d4b8f0c6a21'",
        ),
        (
            "gnome-terminal",
            "dconf/user/org/gnome/terminal/legacy/profiles:/:b1dcc9dd-5262-4d8d-a863-c897e6d979b9/background-color",
            "'#010203'",
        ),
        (
            "gnome-text-editor",
            "dconf/user/org/gnome/TextEditor/style-scheme",
            "'kate'",
        ),
        (
            "gedit",
            "dconf/user/org/gnome/gedit/preferences/editor/style-scheme-for-dark-theme-variant",
            "'oblivion'",
        ),
    ];

    /// To see one in the real app: `WEAR="kitty nord dracula"`, light then dark, or
    /// only `kitty` to give it back. `restart` after a pair opens it again, and `vscode
    /// picked` says what someone picked in it. It changes the settings under `HOME`.
    #[test]
    #[ignore = "changes the settings of real apps"]
    fn wear() {
        let asked = std::env::var("WEAR").expect("WEAR says which app");
        let asked: Vec<_> = asked.split_whitespace().collect();
        let (s, app) = (System::here().unwrap(), app(asked[0]));
        if asked.get(1) == Some(&"picked") {
            let pick = picked(&s, app).unwrap();
            let themes = pick.as_ref().map(|pick| picks::themes(&s, app.id, pick));
            let themes = themes.map(|themes| {
                themes.map(|all| all.iter().map(|(_, t)| t.to_json()).collect::<Vec<_>>())
            });
            println!("PICKED {:?} {themes:?}", pick.map(|pick| pick.name()));
            return;
        }
        let pair = asked.get(1).map(|light| pair(light, asked[2]));
        follow(&s, app, pair.as_ref()).unwrap();
        println!("BEHIND {}", is_behind(&s, app));
        if asked.last() == Some(&"restart") {
            restart(&s, app, pair.as_ref(), crate::system::start).unwrap();
            println!("BEHIND {}", is_behind(&s, app));
        }
    }

    #[test]
    fn an_app_gets_every_byte_back_after_many_themes() {
        for (id, file, text) in SETTINGS.into_iter().chain(WHOLE) {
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
                "zed" | "sublime" | "vesktop" | "claude" | "opencode" | "micro" => {
                    text.replacen('{', "{\n  \"vim\": true,", 1)
                }
                "wezterm" | "neovim" => format!("-- new\n{text}"),
                "zellij" | "rofi" => format!("// new\n{text}"),
                "vim" => format!("\" new\n{text}"),
                _ => format!("# new\n{text}"),
            };
            let now = read(&path).unwrap().unwrap();
            fs::write(&path, edit(&now)).unwrap();
            // It isn't lost with the next theme either.
            follow(&s, app(id), Some(&pair("dracula", "dracula"))).unwrap();
            let next = read(&path).unwrap().unwrap();
            match id {
                // Its colors are in the same file.
                "alacritty" | "foot" | "lazygit" | "starship" | "lazydocker" | "cava" => {
                    assert_ne!(next, edit(&now))
                }
                _ => assert_eq!(next, edit(&now), "{id}"),
            }
            assert!(next.contains("new\n") || next.contains("vim"), "{id}");
            follow(&s, app(id), None).unwrap();
            assert_eq!(read(&path).unwrap().unwrap(), edit(text), "{id}");
        }
    }

    #[test]
    fn only_gnome_terminals_default_profile_changes() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &[]);
        let (_, default, text) = WHOLE[2];
        write(&s.config.join(default), text).unwrap();
        let had = all(&s.home);
        follow(&s, app("gnome-terminal"), Some(&pair("nord", "dracula"))).unwrap();
        let mine = s.config.join(
            "dconf/user/org/gnome/terminal/legacy/profiles:/:5f3a9c1e-2b7d-4c06-9e1a-7d4b8f0c6a21",
        );
        let new = all(&s.home).into_iter().filter(|one| !had.contains(one));
        assert!(
            new.map(|(path, _)| path)
                .all(|path| path.starts_with(&mine))
        );
        let color = read(&mine.join("background-color")).unwrap();
        assert_eq!(color.unwrap(), "'#282a36'");
    }

    #[test]
    fn an_editor_that_would_lose_what_was_typed_stays_open() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["kill"]);
        opens(&s, 7, "gedit");
        opens(&s, 8, "gnome-text-edit");
        let set = s
            .config
            .join("dconf/user/org/gnome/TextEditor/restore-session");
        write(&set, "false").unwrap();
        for id in ["gedit", "gnome-text-editor"] {
            assert!(!running::close(&s, app(id)), "{id}");
        }
        assert_eq!(ran(folder.path()), "");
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
            // Every place in a file was filled. Lazygit fills its own, with a dot.
            for (path, text) in all(&s.home) {
                let text = match app.id {
                    "lazygit" => text.replace("{{.", "").replace("{{ .", ""),
                    _ => text,
                };
                assert!(!text.contains("{{"), "{}", path.display());
            }
            follow(&s, app, None).unwrap();
            assert_eq!(all(&s.home), had, "{}", app.id);
            assert!(!has_folder(&s.home), "{}", app.id);
        }
    }

    /// Whether one of ThemeSpace's is left in an app's settings.
    fn has_folder(at: &Path) -> bool {
        let inside = fs::read_dir(at).unwrap().map(|one| one.unwrap().path());
        inside.filter(|path| path.is_dir()).any(|path| {
            let name = path.file_name().unwrap().to_string_lossy().to_lowercase();
            // What the hub keeps for itself, and shares.
            let is_hubs = path.ends_with(".local/state/themespace")
                || path.ends_with(".local/share/themespace");
            !is_hubs && (name.starts_with("themespace") || has_folder(&path))
        })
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
                    for (id, path, text) in SETTINGS.into_iter().chain(WHOLE) {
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

    /// What the real VS Code does with a package: unpack it, and list it.
    fn unpacked(s: &System, version: &str) -> PathBuf {
        let extensions = s.home.join(".vscode/extensions");
        let name = format!("themespace.themespace-{version}");
        let themes = extensions.join(&name).join("dist/themes");
        for mode in ["light", "dark"] {
            write(
                &themes.join(format!("{mode}.json")),
                "{\"name\": \"Comfy\"}",
            )
            .unwrap();
        }
        let list = format!(
            r#"[{{"identifier": {{"id": "themespace.themespace"}}, "version": "{version}", "relativeLocation": "{name}"}}]"#
        );
        write(&extensions.join("extensions.json"), &list).unwrap();
        themes
    }

    /// What VS Code does with a setting: at the end, or in the place it has.
    fn choose_in_vs_code(path: &Path, values: &[(&str, &str)]) {
        let mut text = read(path).unwrap().unwrap();
        for (key, value) in values {
            let line = |line: &&str| line.contains(&format!("\"{key}\""));
            let old = text.lines().find(line).map(str::to_owned);
            text = match old {
                Some(old) => {
                    let end = if old.ends_with(',') { "," } else { "" };
                    text.replace(&old, &format!("  \"{key}\": {value}{end}"))
                }
                None => {
                    let kept = text.trim_end().trim_end_matches('}').trim_end();
                    let kept = kept.trim_end_matches(',');
                    format!("{kept},\n  \"{key}\": {value}\n}}\n")
                }
            };
        }
        write(path, &text).unwrap();
    }

    fn panel_of(s: &System) -> PathBuf {
        s.config
            .join("Code/User/globalStorage/themespace.themespace/settings.json")
    }

    #[test]
    fn vs_code_installs_one_extension_and_then_only_its_colors_change() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["code"]);
        let code = app("vscode");
        follow(&s, code, Some(&pair("nord", "nord"))).unwrap();
        let themes = unpacked(&s, "0.1.0");
        follow(&s, code, Some(&pair("gruvbox", "dracula"))).unwrap();
        let ran = || fs::read_to_string(folder.path().join("ran")).unwrap();
        assert_eq!(ran().matches("--install-extension").count(), 1);
        let dark = fs::read_to_string(themes.join("dark.json")).unwrap();
        let color = pair("dracula", "dracula").dark;
        let color = color.palette(themespace::Appearance::Dark).unwrap();
        assert!(dark.contains(&color.background.to_string()));
        follow(&s, code, None).unwrap();
        assert!(ran().ends_with("--uninstall-extension themespace.themespace\n"));
        assert_eq!(read(&(code.file)(&s)).unwrap(), None);
        assert!(!panel_of(&s).parent().unwrap().exists());
        // It leaves the folder behind, and still has to install it again.
        fs::write(s.home.join(".vscode/extensions/extensions.json"), "[]").unwrap();
        follow(&s, code, Some(&pair("nord", "nord"))).unwrap();
        assert_eq!(ran().matches("--install-extension").count(), 2);
    }

    #[test]
    fn an_extension_someone_had_stays_with_what_they_made_in_it() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["code"]);
        let code = app("vscode");
        let ran = || fs::read_to_string(folder.path().join("ran")).unwrap_or_default();
        let own = serde_json::json!({
            "mode": "dark", "changes": {}, "added": [],
            "light": pair("github", "nord").light, "dark": pair("github", "nord").dark,
        });
        write(&panel_of(&s), &own.to_string()).unwrap();
        let had = "{\n  \"workbench.colorTheme\": \"ThemeSpace Dark\"\n}\n";
        write(&(code.file)(&s), had).unwrap();
        // An older one is brought up to date.
        unpacked(&s, "0.0.9");
        follow(&s, code, Some(&pair("nord", "nord"))).unwrap();
        assert_eq!(ran().matches("--install-extension").count(), 1);
        let themes = unpacked(&s, "0.1.0");
        follow(&s, code, Some(&pair("nord", "dracula"))).unwrap();
        assert!(
            !read(&themes.join("dark.json"))
                .unwrap()
                .unwrap()
                .contains("Comfy")
        );
        // They chose dark only.
        assert_eq!(read(&(code.file)(&s)).unwrap().unwrap(), had);

        let read_own = || -> serde_json::Value {
            serde_json::from_str(&read(&panel_of(&s)).unwrap().unwrap()).unwrap()
        };
        let mut now = read_own();
        now["added"] = serde_json::json!([{"theme": pair("nord", "nord").dark}]);
        now["dark"] = serde_json::json!(pair("nord", "gruvbox").dark);
        now["mode"] = "light".into();
        write(&panel_of(&s), &now.to_string()).unwrap();
        follow(&s, code, None).unwrap();
        assert!(!ran().contains("--uninstall-extension"));
        let left = read_own();
        assert_eq!(left["added"], now["added"]);
        assert_eq!((&left["dark"], &left["mode"]), (&own["dark"], &own["mode"]));
        assert_eq!(read(&(code.file)(&s)).unwrap().unwrap(), had);
    }

    /// The panel's Light, Dark and System change VS Code's own settings.
    #[test]
    fn light_and_dark_chosen_in_the_panel_stay_until_the_hub_lets_go() {
        for own in [
            "{\n  // mine\n  \"editor.fontSize\": 13\n}\n",
            "{\n  \"workbench.colorTheme\": \"Comfy\",\n  \"editor.fontSize\": 13\n}\n",
        ] {
            let folder = tempfile::tempdir().unwrap();
            let s = computer(folder.path(), &["code"]);
            let code = app("vscode");
            let path = (code.file)(&s);
            write(&path, own).unwrap();
            follow(&s, code, Some(&pair("nord", "nord"))).unwrap();
            unpacked(&s, "0.1.0");
            let dark = [
                ("workbench.colorTheme", "\"ThemeSpace Dark\""),
                ("window.autoDetectColorScheme", "false"),
            ];
            choose_in_vs_code(&path, &dark);
            let chosen = read(&path).unwrap();
            for next in ["dracula", "gruvbox"] {
                follow(&s, code, Some(&pair("nord", next))).unwrap();
                assert_eq!(read(&path).unwrap(), chosen);
            }
            follow(&s, code, None).unwrap();
            assert_eq!(read(&path).unwrap().unwrap(), own);
        }
    }

    #[test]
    fn a_theme_for_dark_only_reaches_the_panel_whole() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["code"]);
        let mut dark: serde_json::Value =
            serde_json::from_str(&pair("nord", "nord").dark.to_json()).unwrap();
        dark["modes"].as_object_mut().unwrap().remove("light");
        dark["defaultAppearance"] = "dark".into();
        let dark = Theme::from_json(&dark.to_string()).unwrap();
        let both = Pair {
            light: dark.clone(),
            dark,
        };
        let code = app("vscode");
        follow(&s, code, Some(&both)).unwrap();
        let mut now: serde_json::Value =
            serde_json::from_str(&read(&panel_of(&s)).unwrap().unwrap()).unwrap();
        assert!(now["light"]["modes"]["light"].is_object());
        assert_eq!(picked_in_panel(&s, code), None);
        // Another for dark leaves light as the hub had it.
        now["dark"] = serde_json::json!(pair("nord", "dracula").dark);
        write(&panel_of(&s), &now.to_string()).unwrap();
        let picked = picked_in_panel(&s, code).unwrap();
        assert_eq!((picked.light, &*picked.dark.id), (both.light, "dracula"));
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
    fn what_someone_picked_in_vs_code_stays_once_the_hub_lets_go() {
        for own in [
            "",
            "{\n  // mine\n  \"workbench.colorTheme\": \"Comfy\",\n}\n",
        ] {
            let folder = tempfile::tempdir().unwrap();
            let s = computer(folder.path(), &["code"]);
            let app = app("vscode");
            let path = (app.file)(&s);
            if !own.is_empty() {
                write(&path, own).unwrap();
            }
            let pick = || {
                let text = read(&path).unwrap().unwrap();
                write(&path, &text.replace("ThemeSpace Dark", "Deep")).unwrap();
            };
            follow(&s, app, Some(&pair("github", "nord"))).unwrap();
            thread::sleep(SETTLING);
            assert_eq!(picked(&s, app).unwrap(), None);
            pick();
            thread::sleep(SETTLING);
            assert_eq!(picked(&s, app).unwrap().unwrap().name(), "Deep");

            // One the hub replaces is gone for good.
            follow(&s, app, Some(&pair("github", "dracula"))).unwrap();
            thread::sleep(SETTLING);
            assert_eq!(picked(&s, app).unwrap(), None);
            pick();
            follow(&s, app, None).unwrap();
            let left = read(&path).unwrap().unwrap();
            match own {
                "" => assert_eq!(left, "{\n  \"workbench.colorTheme\": \"Deep\"\n}\n"),
                own => assert_eq!(left, own.replace("Comfy", "Deep")),
            }
            thread::sleep(SETTLING);
            assert_eq!(picked(&s, app).unwrap(), None);
        }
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
    fn every_app_does_what_was_measured_in_the_real_one() {
        let rows = include_str!("../data/behavior.json");
        let rows: serde_json::Map<String, serde_json::Value> = serde_json::from_str(rows).unwrap();
        let known = |id: &String| APPS.iter().any(|app| app.id == id);
        assert!(rows.keys().all(known), "one that isn't an app");
        let mut unmeasured = Vec::new();
        for app in &APPS {
            let how = "Measure it with bench/live.py";
            let row = rows
                .get(app.id)
                .unwrap_or_else(|| panic!("{}: {how}", app.id));
            if row["why"].is_string() {
                unmeasured.push(app.id);
                continue;
            }
            assert!(
                row["version"].is_string() && row["on"].is_string(),
                "{}",
                app.id
            );
            let shown = |moment: &str| match &row[moment] {
                took if took.is_number() => Shows::AtOnce,
                said => match said.as_str() {
                    Some("return") => Shows::OnReturn,
                    Some("fresh") => Shows::Fresh,
                    Some("restart") => Shows::Restart,
                    _ => panic!("{} {moment}: {how}", app.id),
                },
            };
            let says = [app.live.first, app.live.change, app.live.own];
            assert_eq!(["first", "change", "own"].map(shown), says, "{}", app.id);
            // One with another name, as `themespace apply` gives, is no worse.
            // An open micro only knows the names that were there when it started.
            let named = if app.id == "micro" {
                Shows::Fresh
            } else {
                app.live.change
            };
            assert_eq!(shown("named"), named, "{}", app.id);
            let needs = app.live.change == Shows::Restart && app.can_restart();
            assert_eq!(row["restarted"] == true, needs, "{}", app.id);
        }
        // Each has why in its row. Adding one here is a decision.
        assert_eq!(unmeasured, ["vesktop"]);
    }

    #[test]
    fn only_open_windows_of_this_home_are_painted() {
        for id in ["foot", "konsole", "kitty"] {
            let folder = tempfile::tempdir().unwrap();
            let s = computer(folder.path(), &["kill"]);
            let shown = window(&s, &opens(&s, 7, id), 3);
            let other = opens(&s, 8, id);
            let others = window(&s, &other, 4);
            write(&other.join("environ"), "HOME=/home/someone\0").unwrap();
            let editor = window(&s, &opens(&s, 9, "vim"), 5);
            follow(&s, app(id), Some(&pair("github", "nord"))).unwrap();
            let text = read(&shown).unwrap().unwrap();
            assert!(text.contains("\x1b]11;#2e3440\x1b\\"), "{id}: {text:?}");
            assert_eq!(text.matches("\x1b]4;").count(), 16);
            assert_eq!(read(&others).unwrap().unwrap(), "");
            assert_eq!(read(&editor).unwrap().unwrap(), "");
            write(&shown, "").unwrap();
            follow(&s, app(id), None).unwrap();
            let text = read(&shown).unwrap().unwrap();
            assert!(text.contains("\x1b]111\x1b\\"), "{id}: {text:?}");
        }
    }

    #[test]
    fn a_window_that_cant_take_it_holds_nothing_up() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &[]);
        let shown = window(&s, &opens(&s, 7, "foot"), 3);
        fs::remove_file(&shown).unwrap();
        // Nobody reads it, so to open it the usual way would wait forever.
        let made = std::process::Command::new("mkfifo").arg(&shown).status();
        assert!(made.unwrap().success());
        follow(&s, app("foot"), Some(&pair("nord", "nord"))).unwrap();
    }

    #[test]
    fn an_open_neovim_is_asked_and_one_that_never_answers_is_left() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["nvim"]);
        let own = (app("neovim").file)(&s);
        write(&own, "vim.cmd.colorscheme('mine')\n").unwrap();
        opens(&s, 7, "nvim");
        // It has no socket.
        opens(&s, 8, "nvim");
        write(&s.proc.join("nvim.7.0"), "").unwrap();
        follow(&s, app("neovim"), Some(&pair("nord", "nord"))).unwrap();
        let ran_now = ran(folder.path());
        assert_eq!(ran_now.lines().count(), 1, "{ran_now}");
        assert!(
            ran_now.contains("nvim.7.0 --remote-expr execute('colorscheme themespace-hub-auto')")
        );
        fs::write(
            folder.path().join("bin/nvim"),
            "#!/bin/sh\necho \"$*\" > \"$0-said\"\nexec sleep 60\n",
        )
        .unwrap();
        let since = std::time::Instant::now();
        follow(&s, app("neovim"), None).unwrap();
        assert!(since.elapsed() < Duration::from_secs(10));
        let said = read(&folder.path().join("bin/nvim-said")).unwrap().unwrap();
        assert!(
            said.contains("execute('lua vim.cmd.colorscheme(''mine'')')"),
            "{said}"
        );
    }

    #[test]
    fn a_restart_closes_it_puts_the_theme_in_and_opens_it() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["gitcomet"]);
        opened(&s);
        let session = (app("gitcomet").file)(&s);
        let at = opens(&s, 7, "gitcomet");
        assert!(!is_behind(&s, app("gitcomet")), "it has its own theme");
        let worn = pair("nord", "nord");
        follow(&s, app("gitcomet"), Some(&worn)).unwrap();
        assert!(is_behind(&s, app("gitcomet")));
        // As it closes, it writes what it had.
        let kill = folder.path().join("bin/kill");
        let text = format!(
            "#!/bin/sh\necho \"kill $*\" >> '{}'\necho '{GITCOMET}' > '{}'\nrm -r '{}'\n",
            folder.path().join("ran").display(),
            session.display(),
            at.display(),
        );
        fs::write(&kill, text).unwrap();
        fs::set_permissions(&kill, fs::Permissions::from_mode(0o755)).unwrap();
        restart(&s, app("gitcomet"), Some(&worn), |program| {
            fs::write(program.with_extension("opened"), "")
        })
        .unwrap();
        assert_eq!(ran(folder.path()), "kill -15 7\n");
        assert!(folder.path().join("bin/gitcomet.opened").exists());
        assert!(
            read(&session)
                .unwrap()
                .unwrap()
                .contains("themespace_hub_dark")
        );
        assert!(!is_behind(&s, app("gitcomet")));
        follow(&s, app("gitcomet"), None).unwrap();
        assert_eq!(read(&session).unwrap().unwrap().trim(), GITCOMET);
    }

    #[test]
    fn a_restart_only_opens_one_that_closed() {
        let folder = tempfile::tempdir().unwrap();
        // This one's `kill` does nothing.
        let s = computer(folder.path(), &["gitcomet", "kill"]);
        opened(&s);
        opens(&s, 7, "gitcomet");
        let error = restart(&s, app("gitcomet"), None, |_| panic!("it's open")).unwrap_err();
        assert!(error.0.contains("still open"), "{error}");
        // What ended but is still listed doesn't count.
        let stat = s.proc.join("7/stat");
        fs::write(
            &stat,
            fs::read_to_string(&stat).unwrap().replace(") S", ") Z"),
        )
        .unwrap();
        assert!(restart(&s, app("gitcomet"), None, |_| Ok(())).is_ok());
    }

    #[test]
    fn an_open_obsidian_gets_its_theme_written_again() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &[]);
        opened(&s);
        opens(&s, 7, "obsidian");
        std::os::unix::fs::symlink("here-7", s.config.join("obsidian/SingletonLock")).unwrap();
        let since = std::time::SystemTime::now() + Duration::from_millis(900);
        follow(&s, app("obsidian"), Some(&pair("nord", "nord"))).unwrap();
        let theme = s
            .home
            .join("Notes/.obsidian/themes/ThemeSpace hub/theme.css");
        assert!(fs::metadata(theme).unwrap().modified().unwrap() > since);
    }

    #[test]
    fn an_open_tmux_lets_go_of_the_theme() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["tmux"]);
        opens(&s, 7, "tmux: server");
        let own = (app("tmux").file)(&s);
        write(&own, "set -g mouse on\n").unwrap();
        follow(&s, app("tmux"), Some(&pair("nord", "nord"))).unwrap();
        let theme = s.config.join("tmux/themes/themespace-hub-dark.conf");
        let theme = read(&theme).unwrap().unwrap();
        follow(&s, app("tmux"), None).unwrap();
        let ran = fs::read_to_string(folder.path().join("ran")).unwrap();
        let last = ran.lines().last().unwrap();
        for line in theme.lines().filter(|line| line.starts_with("set")) {
            let mut words = line.split(' ').skip(1);
            let (kind, name) = (words.next().unwrap(), words.next().unwrap());
            assert!(last.contains(&format!("set {kind}u {name} ;")), "{name}");
        }
        assert!(last.ends_with(&format!("; source-file {}", own.display())));
    }

    #[test]
    fn every_open_ghostty_is_told() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["busctl"]);
        let list = r#"[{"name":":1.4","pid":4},{"name":":1.7","pid":7},{"name":":1.8","pid":8},{"name":":1.9","pid":9}]"#;
        opens(&s, 7, "ghostty");
        opens(&s, 9, "ghostty");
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
        assert!(
            read(&settings)
                .unwrap()
                .unwrap()
                .contains("ThemeSpace Dark")
        );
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
