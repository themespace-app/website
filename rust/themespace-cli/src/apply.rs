//! `themespace apply`: which apps, what would change, and doing it.
use std::{path::PathBuf, process::ExitCode};

use serde::Serialize;
use themespace::{Error, Mode};

use crate::{
    Args,
    apps::{APPS, App, Plan, mode_for, name_of},
    ask, can_ask,
    choose::{self, Choice, choose_apps, read_pick},
    confirm, dconf,
    find::find,
    history, print, problem, say,
    system::{System, read},
};

#[derive(Serialize)]
pub struct Changed {
    pub app: String,
    pub path: PathBuf,
    pub action: &'static str,
    pub summary: String,
}

#[derive(Serialize)]
pub struct Run {
    pub app: String,
    pub why: String,
}

/// What would change, or did.
#[derive(Default, Serialize)]
pub struct Steps {
    pub changes: Vec<Changed>,
    pub runs: Vec<Run>,
}

#[derive(Serialize)]
struct Preview<'a> {
    theme: &'a str,
    mode: Mode,
    #[serde(flatten)]
    steps: Steps,
    problems: Vec<Refused>,
}

#[derive(Serialize)]
struct Refused {
    app: &'static str,
    message: String,
}

#[derive(Serialize)]
struct Applied {
    app: &'static str,
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// When it shows, if that isn't at once.
    note: Option<&'static str>,
}

#[derive(Serialize)]
struct Report<'a> {
    theme: &'a str,
    mode: Mode,
    apps: Vec<Applied>,
}

type Planned<'a> = (&'a App, Result<Plan, Error>);

pub fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::System => "system",
        Mode::Light => "light",
        Mode::Dark => "dark",
    }
}

pub fn apply(system: &System, args: &Args) -> Result<ExitCode, Error> {
    let [name] = &args.rest[..] else {
        return problem("Say which theme: themespace apply nord --app ghostty");
    };
    let theme = find(name, args.server(), &system.login_file())?.theme;
    let asked = match args.mode.as_deref() {
        None => None,
        Some("light") => Some(Mode::Light),
        Some("dark") => Some(Mode::Dark),
        Some("system") => Some(Mode::System),
        Some(_) => return problem("--mode is light, dark, or system."),
    };
    let mode = mode_for(&theme, asked)?;
    let chosen = pick(system, args, &theme.name)?;
    let temporary = tempfile::Builder::new()
        .prefix("themespace-")
        .tempdir()
        .map_err(|error| Error(format!("Couldn't make a temporary folder: {error}.")))?;
    let plans: Vec<Planned> = APPS
        .iter()
        .filter(|app| chosen.iter().any(|id| id == app.id))
        .map(|app| (app, (app.plan)(system, &theme, mode, temporary.path())))
        .collect();
    if args.json && args.dry_run {
        print(&Preview {
            theme: &theme.name,
            mode,
            steps: steps(&plans),
            problems: plans.iter().filter_map(refused).collect(),
        });
        return Ok(ExitCode::SUCCESS);
    }
    if args.dry_run {
        show(&plans);
        say("\nNothing was changed.");
        return Ok(ExitCode::SUCCESS);
    }
    if !args.yes {
        show(&plans);
        if !confirm(&format!("\nApply {}?", theme.name)) {
            return problem(if can_ask() {
                "Nothing was changed."
            } else {
                "Add --yes to apply it."
            });
        }
    }
    let mut apps = Vec::new();
    for (app, plan) in &plans {
        let done = plan.as_ref().map_err(Error::clone).and_then(|plan| {
            history::apply(system, app, &theme, mode, plan)?;
            // What sees a change there is the hub's plugin.
            Ok(match app.id {
                "micro" => Some("Shows the next time it runs."),
                _ => app.live.says(),
            })
        });
        if !args.json {
            match &done {
                Ok(Some(note)) => say(format!("✓ {}. {note}", app.name)),
                Ok(None) => say(format!("✓ {}", app.name)),
                Err(error) => say(format!("✗ {}: {error}", app.name)),
            }
        }
        apps.push(Applied {
            app: app.id,
            ok: done.is_ok(),
            message: done.as_ref().err().map(|error| error.0.clone()),
            note: done.unwrap_or_default(),
        });
    }
    let failed = apps.iter().any(|app| !app.ok);
    if args.json {
        print(&Report {
            theme: &theme.name,
            mode,
            apps,
        });
    } else {
        let only = match &plans[..] {
            [(app, _)] => format!(" --app {}", app.id),
            _ => String::new(),
        };
        say(format!("\nTake it back with: themespace undo{only}"));
    }
    Ok(if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

/// The apps someone named, or picks now.
fn pick(system: &System, args: &Args, theme: &str) -> Result<Vec<String>, Error> {
    let here = APPS.iter().filter(|app| (app.found)(system));
    let found: Vec<_> = here.map(|app| app.id).collect();
    let nothing = "None of the apps it can theme are here.";
    let chosen = match choose_apps(&choose::Asked {
        found: &found,
        named: args.app.as_deref(),
        all: args.all,
        yes: args.yes,
        can_ask: !args.json && can_ask(),
    }) {
        Choice::Refuse(why) => return problem(why),
        Choice::Apps(apps) if apps.is_empty() => return problem(nothing),
        Choice::Apps(apps) => return Ok(apps),
        Choice::Ask if found.is_empty() => return problem(nothing),
        Choice::Ask => {
            for (i, id) in found.iter().enumerate() {
                say(format!("  {}. {}", i + 1, name_of(id)));
            }
            let answer = ask(&format!(
                "\nWhich apps get {theme}? Numbers like 1,3, or \"all\": "
            ));
            read_pick(&answer, &found)
        }
    };
    match chosen {
        None => problem("Nothing was changed: that isn't one of the numbers."),
        Some(apps) if apps.is_empty() => problem("Nothing was changed."),
        Some(apps) => Ok(apps),
    }
}

fn refused((app, plan): &Planned) -> Option<Refused> {
    let message = plan.as_ref().err()?.0.clone();
    Some(Refused {
        app: app.id,
        message,
    })
}

fn steps(plans: &[Planned]) -> Steps {
    let mut steps = Steps::default();
    for (app, plan) in plans {
        let Ok(plan) = plan else { continue };
        steps.changes.extend(plan.changes.iter().map(|c| Changed {
            app: app.id.to_owned(),
            path: c.path.clone(),
            action: match read(&c.path) {
                Ok(None) => "create",
                _ => "change",
            },
            summary: c.why.clone(),
        }));
        steps.runs.extend(plan.after.iter().map(|c| Run {
            app: app.id.to_owned(),
            why: c.why.clone(),
        }));
    }
    steps
}

fn show(plans: &[Planned]) {
    for planned in plans {
        say(planned.0.name);
        if let Some(refused) = refused(planned) {
            say(format!("  Can't: {}", refused.message));
        }
        let steps = steps(std::slice::from_ref(planned));
        for c in steps.changes {
            let setting = dconf::named(&c.path).map(|(_, name)| format!("{name} in dconf"));
            let place = setting.unwrap_or_else(|| c.path.display().to_string());
            say(format!("  {} {place}\n         {}", c.action, c.summary));
        }
        for run in steps.runs {
            say(format!("  run    to {}", run.why));
        }
    }
}
