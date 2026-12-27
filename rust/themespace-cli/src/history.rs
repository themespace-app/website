//! Changing an app's files, and giving back every byte.
use std::{
    collections::BTreeMap,
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    process::{self, Stdio},
    thread,
    time::{Duration, Instant},
};

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use themespace::{Error, Mode, Theme};

use crate::{
    apps::{APPS, App, Command, Plan, hand_over},
    follow::show_now,
    system::{System, random, read, remove, write},
};

#[derive(Serialize, Deserialize)]
struct Saved {
    path: PathBuf,
    /// Nothing when there was no such file.
    before: Option<String>,
    after: String,
}

/// One app given one theme. Earlier versions wrote these too, so the shape stays.
#[derive(Serialize, Deserialize)]
struct Record {
    app: String,
    theme: String,
    /// Missing in records from before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mode: Option<Mode>,
    at: String,
    files: Vec<Saved>,
    undo: Vec<Command>,
}

impl Record {
    fn time(&self) -> Option<Timestamp> {
        self.at.parse().ok()
    }
}

pub fn run(command: &Command) -> Result<(), Error> {
    run_within(command, None)
}

/// Ends it if it takes longer than that.
pub fn run_within(Command { run, why }: &Command, limit: Option<Duration>) -> Result<(), Error> {
    let [program, args @ ..] = &run[..] else {
        return Ok(());
    };
    let failed = |problem: &str| Err(Error(format!("Couldn't {why}: {problem}")));
    let started = process::Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn();
    let mut started = match started {
        Ok(started) => started,
        Err(error) => return failed(&error.to_string()),
    };
    if let Some(limit) = limit {
        let since = Instant::now();
        while matches!(started.try_wait(), Ok(None)) {
            if since.elapsed() > limit {
                let _ = started.kill();
                let _ = started.wait();
                return failed("it didn't answer");
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
    match started.wait_with_output() {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => {
            let problem = String::from_utf8_lossy(&output.stderr);
            match problem.trim().lines().last() {
                Some(line) => failed(line),
                None => failed(&format!("{} failed", program.display())),
            }
        }
        Err(error) => failed(&error.to_string()),
    }
}

fn give_back(saved: &Saved) -> Result<(), Error> {
    match &saved.before {
        Some(text) => write(&saved.path, text),
        None => remove(&saved.path),
    }
}

/// Kept before anything changes, and private: settings can hold secrets.
fn keep(folder: &Path, record: &Record) -> Result<PathBuf, Error> {
    let stamp = record.at.replace([':', '.'], "-");
    let path = folder.join(format!("{stamp}-{}-{}.json", random(), record.app));
    let mut make = fs::DirBuilder::new();
    make.recursive(true);
    let mut open = fs::OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    {
        std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
        std::os::unix::fs::OpenOptionsExt::mode(&mut open, 0o600);
    }
    let text = serde_json::to_string(record)
        .map_err(|_| Error("One of those paths has letters it can't keep.".to_owned()))?;
    make.create(folder)
        .and_then(|()| open.open(&path)?.write_all(text.as_bytes()))
        .map_err(|error| {
            let _ = fs::remove_file(&path);
            Error(format!(
                "Couldn't keep what was there, so nothing was changed: {error}."
            ))
        })?;
    Ok(path)
}

pub fn apply(s: &System, app: &App, theme: &Theme, mode: Mode, plan: &Plan) -> Result<(), Error> {
    let mut files = Vec::new();
    for change in &plan.changes {
        files.push(Saved {
            before: read(&change.path)?,
            path: change.path.clone(),
            after: change.content.clone(),
        });
    }
    let record = Record {
        app: app.id.to_owned(),
        theme: theme.name.clone(),
        mode: Some(mode),
        at: Timestamp::now()
            .strftime("%Y-%m-%dT%H:%M:%S.%3fZ")
            .to_string(),
        files,
        undo: plan.undo.iter().map(Command::again).collect(),
    };
    let kept = keep(&s.history(), &record)?;
    let mut done = 0;
    let mut change = || {
        for (i, saved) in record.files.iter().enumerate() {
            plan.pause(i);
            write(&saved.path, &saved.after)?;
            done += 1;
        }
        hand_over(plan)?;
        plan.after.iter().try_for_each(run)
    };
    let Err(error) = change() else {
        show_now(s, app, Some((theme, mode)), plan.first());
        return Ok(());
    };
    for saved in record.files[..done].iter().rev() {
        // Without the record nobody could put this one back, so keep it.
        give_back(saved)
            .map_err(|worse| Error(format!("{} {} Try: themespace undo", error.0, worse.0)))?;
    }
    remove(&kept)?;
    Err(error)
}

/// Every record, newest first.
fn records(s: &System) -> Result<Vec<(PathBuf, Record)>, Error> {
    let Ok(folder) = fs::read_dir(s.history()) else {
        return Ok(Vec::new());
    };
    let mut paths: Vec<_> = folder
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect();
    paths.sort_by(|a, b| b.cmp(a));
    let open = |path: PathBuf| {
        let text = read(&path)?.unwrap_or_default();
        let record = serde_json::from_str(&text)
            .map_err(|_| Error(format!("{} is damaged.", path.display())))?;
        Ok((path, record))
    };
    paths.into_iter().map(open).collect()
}

#[derive(Serialize)]
pub struct Wearing {
    pub theme: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<Mode>,
    pub at: String,
}

/// The theme each app was last given.
pub fn applied(s: &System) -> Result<BTreeMap<String, Wearing>, Error> {
    let mut wearing = BTreeMap::new();
    for (_, record) in records(s)? {
        wearing.entry(record.app).or_insert(Wearing {
            theme: record.theme,
            mode: record.mode,
            at: record.at,
        });
    }
    Ok(wearing)
}

pub struct Undone {
    pub app: String,
    pub theme: String,
    /// Put back as it was, or removed because it didn't exist before.
    pub restored: Vec<PathBuf>,
    pub removed: Vec<PathBuf>,
    /// Changed since, so left alone.
    pub kept: Vec<PathBuf>,
    pub runs: Vec<String>,
}

/// How many of the newest records are one `apply`, however many apps it touched.
fn one_step(records: &[&(PathBuf, Record)]) -> usize {
    let Some((_, last)) = records.first() else {
        return 0;
    };
    let together = |i: usize, record: &Record| {
        let apart = match (last.time(), record.time()) {
            (Some(last), Some(this)) => last.duration_since(this),
            _ => SignedDuration::ZERO,
        };
        record.theme == last.theme
            && !records[..i].iter().any(|(_, r)| r.app == record.app)
            && apart <= SignedDuration::from_mins(2)
    };
    let same = |(i, entry): &(usize, &&(PathBuf, Record))| together(*i, &entry.1);
    records.iter().enumerate().take_while(same).count()
}

fn installs(app: &str) -> bool {
    APPS.iter().any(|a| a.id == app && a.installs())
}

/// Takes back the last theme, or an app's last one. Files edited since are left
/// alone. With `dry`, only says what it would do.
pub fn undo(s: &System, only: Option<&str>, dry: bool) -> Result<Vec<Undone>, Error> {
    let all = records(s)?;
    let mine: Vec<_> = all
        .iter()
        .filter(|(_, record)| only.is_none_or(|app| record.app == app))
        .collect();
    let step = &mine[..one_step(&mine)];
    let mut results = Vec::new();
    for (path, record) in step.iter().copied() {
        let mut result = Undone {
            app: record.app.clone(),
            theme: record.theme.clone(),
            restored: Vec::new(),
            removed: Vec::new(),
            kept: Vec::new(),
            runs: Vec::new(),
        };
        for saved in record.files.iter().rev() {
            // One that isn't text any more was changed too.
            let now = read(&saved.path).unwrap_or_else(|_| Some(String::new()));
            let list = match now {
                Some(text) if text == saved.after => {
                    if !dry {
                        give_back(saved)?;
                    }
                    match saved.before {
                        Some(_) => &mut result.restored,
                        None => &mut result.removed,
                    }
                }
                Some(_) => &mut result.kept,
                None => continue,
            };
            list.push(saved.path.clone());
        }
        // An earlier theme of the same name is still using what this would remove.
        let shared = all.iter().any(|(other, r)| {
            let earlier = !step.iter().any(|(path, _)| path == other);
            earlier && r.app == record.app && r.theme == record.theme
        });
        if !shared || !installs(&record.app) {
            for command in &record.undo {
                result.runs.push(command.why.clone());
                if !dry {
                    run(command)?;
                }
            }
        }
        if !dry {
            remove(path)?;
            if let Some(app) = APPS.iter().find(|app| app.id == record.app) {
                show_now(s, app, None, None);
            }
        }
        results.push(result);
    }
    Ok(results)
}

/// For a person's own output.
pub fn show(steps: &[Undone]) -> Vec<String> {
    let mut lines = Vec::new();
    for step in steps {
        lines.push(format!(
            "{}: take back {}",
            crate::apps::name_of(&step.app),
            step.theme
        ));
        let mut add = |what: &str, paths: &[PathBuf], note: &str| {
            let line = |path: &PathBuf| format!("  {what} {}{note}", path.display());
            lines.extend(paths.iter().map(line));
        };
        add("restore", &step.restored, "");
        add("remove ", &step.removed, "");
        add("leave  ", &step.kept, " (you've changed it since)");
        lines.extend(step.runs.iter().map(|why| format!("  run     to {why}")));
    }
    lines
}
