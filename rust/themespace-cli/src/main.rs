//! Puts ThemeSpace themes on the apps someone picks, and takes them back.
//! `cli/README.md` is the contract, and `cli/tests` hold it to that.
mod apply;
mod apps;
mod catalog;
mod choose;
mod dconf;
mod files;
mod find;
mod follow;
mod history;
mod jsonc;
mod logos;
mod pick;
mod picks;
mod plugins;
mod running;
mod system;
mod templates;
mod window;

use std::{
    env,
    io::{self, IsTerminal as _, Write as _},
    process::{Command, ExitCode, Stdio},
    thread,
};

use serde::Serialize;
use themespace::{
    Catalog, Error,
    online::{self, Asked, Login, SignIn, Stopped},
    slugify,
};

use crate::{
    apps::APPS,
    find::{all, find},
    history::{Undone, Wearing, applied, undo},
    system::System,
};

const HELP: &str = "Put a ThemeSpace theme on the apps you pick.

  themespace apply <theme> --app <names>   Theme these apps
  themespace apply <theme>                 Pick the apps from a list
  themespace apply <theme> --all           Theme every app it finds here
  themespace undo --app <name>             Take an app's last theme back
  themespace undo                          Take the last apply back
  themespace status                        Which theme each app wears
  themespace list                          Themes you can apply
  themespace apps                          Apps it can theme, and which you have
  themespace catalog <file> [themes]       Make the themes an app offers, or fetch
                                           the ones in the file again
  themespace login                         Sign in, to use your saved themes
  themespace logout                        Sign out
  themespace whoami                        Whose account this is
  themespace hub                           Open the hub: your apps that share themes,
                                           to group so they change theme together
  themespace pick --app <name>             Themes for an app in the hub
  themespace pick <theme> --app <name>     Put one on it and the rest of its group

<theme> is a code such as SHJLK, a starter's name, a .theme.json file, or a
published theme's name or link from themespace.app.

  --app <names>     Only these apps, separated by commas
  --all             Every app it can theme that's here
  --mode <mode>     light, dark, or system (the default, when a theme has both)
  --dry-run         Show what would change, and change nothing
  --yes             Change them without asking (needs --app or --all)
  --json            Machine-readable output (apply and undo also need
                    --dry-run or --yes)
  --server <url>    Another ThemeSpace

Files you've edited since are never overwritten by undo.";

/// A line for whoever is reading. If nobody is any more, that's fine.
fn say(text: impl std::fmt::Display) {
    let _ = writeln!(io::stdout(), "{text}");
}

fn print(value: &(impl Serialize + ?Sized)) {
    say(serde_json::to_string_pretty(value).expect("plain JSON"));
}

fn problem<T>(text: impl Into<String>) -> Result<T, Error> {
    Err(Error(text.into()))
}

/// Someone is at a terminal to answer.
fn can_ask() -> bool {
    io::stdin().is_terminal()
}

fn ask(question: &str) -> String {
    print!("{question}");
    let _ = io::stdout().flush();
    let mut answer = String::new();
    let _ = io::stdin().read_line(&mut answer);
    answer.trim().to_owned()
}

fn confirm(question: &str) -> bool {
    can_ask() && {
        let answer = ask(&format!("{question} [y/N] ")).to_lowercase();
        answer == "y" || answer == "yes"
    }
}

#[derive(Default)]
struct Args {
    command: Option<String>,
    rest: Vec<String>,
    app: Option<Vec<String>>,
    all: bool,
    mode: Option<String>,
    dry_run: bool,
    yes: bool,
    json: bool,
    lines: bool,
    server: Option<String>,
    help: bool,
    version: bool,
}

impl Args {
    fn read() -> Result<Self, lexopt::Error> {
        use lexopt::prelude::*;
        let mut args = Self::default();
        let mut parser = lexopt::Parser::from_env();
        while let Some(arg) = parser.next()? {
            match arg {
                Value(word) if args.command.is_none() => args.command = Some(word.string()?),
                Value(word) => args.rest.push(word.string()?),
                Long("app") => {
                    let names = parser.value()?.string()?;
                    let names = names.split(',').map(str::trim).filter(|n| !n.is_empty());
                    args.app = Some(names.map(str::to_owned).collect());
                }
                Long("all") => args.all = true,
                Long("mode") => args.mode = Some(parser.value()?.string()?),
                Long("dry-run") => args.dry_run = true,
                Short('y') | Long("yes") => args.yes = true,
                Long("json") => args.json = true,
                Long("lines") => args.lines = true,
                Long("server") => args.server = Some(parser.value()?.string()?),
                Short('h') | Long("help") => args.help = true,
                Short('v') | Long("version") => args.version = true,
                _ => return Err(arg.unexpected()),
            }
        }
        Ok(args)
    }

    fn server(&self) -> &str {
        self.server.as_deref().unwrap_or(online::SERVER)
    }
}

fn main() -> ExitCode {
    let done = Args::read()
        .map_err(|error| Error(format!("{error}. Try: themespace --help")))
        .and_then(|args| start(&args));
    done.unwrap_or_else(|error| {
        let _ = writeln!(io::stderr(), "{error}");
        ExitCode::FAILURE
    })
}

fn start(args: &Args) -> Result<ExitCode, Error> {
    if args.version {
        say(env!("CARGO_PKG_VERSION"));
        return Ok(ExitCode::SUCCESS);
    }
    let Some(command) = args.command.as_deref().filter(|_| !args.help) else {
        say(HELP);
        return Ok(ExitCode::SUCCESS);
    };
    // Nobody is there to answer a question, so it must already be answered.
    if args.json && matches!(command, "apply" | "undo") && !args.dry_run && !args.yes {
        return problem("--json needs --dry-run or --yes.");
    }
    let named = args.app.iter().flatten();
    if let Some(unknown) = named
        .into_iter()
        .find(|n| !APPS.iter().any(|a| a.id == **n))
    {
        let known: Vec<_> = APPS.iter().map(|app| app.id).collect();
        return problem(format!(
            "It can't theme \"{unknown}\". It knows: {}.",
            known.join(", ")
        ));
    }
    let system = System::here()?;
    match command {
        "apply" => return apply::apply(&system, args),
        "login" => return log_in(&system, args),
        "apps" => apps(&system, args.json),
        "status" => status(&system, args.json)?,
        "list" => list(args.server()),
        "logout" => log_out(&system, args.json),
        "whoami" => who(&system, args.json)?,
        "undo" => take_back(&system, args)?,
        "hub" => window::open(system, args.server())?,
        "pick" => pick::pick(&system, args)?,
        "catalog" => make_catalog(&system, args)?,
        _ => return problem(format!("There's no \"{command}\". Try: themespace --help")),
    }
    Ok(ExitCode::SUCCESS)
}

#[derive(Serialize)]
struct Listed {
    id: &'static str,
    name: &'static str,
    found: bool,
    #[serde(flatten)]
    wearing: Option<Wearing>,
}

fn apps(system: &System, json: bool) {
    let list = APPS.each_ref().map(|app| Listed {
        id: app.id,
        name: app.name,
        found: (app.found)(system),
        wearing: None,
    });
    if json {
        return print(&list[..]);
    }
    for app in list {
        let mark = if app.found { "✓" } else { " " };
        say(format!("{mark} {:10} {}", app.id, app.name));
    }
}

fn status(system: &System, json: bool) -> Result<(), Error> {
    let mut wearing = applied(system)?;
    let list = APPS.each_ref().map(|app| Listed {
        id: app.id,
        name: app.name,
        found: (app.found)(system),
        wearing: wearing.remove(app.id),
    });
    if json {
        print(&list[..]);
        return Ok(());
    }
    for app in list {
        let mark = if app.found { "✓" } else { " " };
        let theme = match app.wearing {
            Some(Wearing { theme, mode, .. }) => match mode {
                Some(mode) => format!("{theme} ({})", apply::mode_name(mode)),
                None => theme,
            },
            None if app.found => "its own theme".to_owned(),
            None => "not here".to_owned(),
        };
        say(format!("{mark} {:10} {theme}", app.id));
    }
    Ok(())
}

fn list(server: &str) {
    for theme in Catalog::themespace().themes() {
        say(format!("{:16} {}", theme.id, theme.name));
    }
    match online::explore(server, "") {
        Err(_) => say("\nCouldn't reach ThemeSpace for published themes."),
        Ok(published) if published.is_empty() => {}
        Ok(published) => {
            say("\nPublished");
            for found in published {
                let theme = found.theme;
                let id = slugify(&theme.name);
                say(format!("{id:16} {}, by {}", theme.name, theme.author));
            }
        }
    }
}

/// Opens the sign-in page when someone is at a desktop to see it.
fn open_page(url: &str) {
    let set = |name| env::var_os(name).is_some_and(|v| !v.is_empty());
    let mut command = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut command = Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else if set("DISPLAY") || set("WAYLAND_DISPLAY") {
        Command::new("xdg-open")
    } else {
        return;
    };
    command.arg(url).stdin(Stdio::null());
    // If it can't, the link is on screen anyway.
    let _ = command.stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Code<'a> {
    code: String,
    url: &'a str,
    expires_in: u64,
}

#[derive(Serialize)]
struct Outcome {
    outcome: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

fn log_in(system: &System, args: &Args) -> Result<ExitCode, Error> {
    let line = |text: serde_json::Result<String>| say(text.expect("plain JSON"));
    let file = system.login_file();
    let mut waiting = SignIn::for_command(args.server())?;
    let (code, url) = (waiting.code(), waiting.page());
    if args.json {
        line(serde_json::to_string(&Code {
            code,
            url,
            expires_in: waiting.left().as_secs_f64().round() as u64,
        }));
    } else {
        say(format!(
            "Your code is {code}\n\nCheck it matches and approve it here:\n{url}\n"
        ));
        if io::stdout().is_terminal() {
            open_page(url);
        }
    }
    let (outcome, name) = loop {
        thread::sleep(waiting.wait());
        match waiting.ask(&file) {
            Asked::NotYet(next) => waiting = next,
            Asked::Approved(login) => break ("approved", login.name().map(str::to_owned)),
            Asked::Stopped(Stopped::Failed, error) => return Err(error),
            Asked::Stopped(Stopped::TurnedDown, _) if !args.json => {
                return problem("That sign-in was turned down.");
            }
            Asked::Stopped(Stopped::RanOut, _) if !args.json => {
                return problem("The code ran out. Try again: themespace login");
            }
            Asked::Stopped(Stopped::TurnedDown, _) => break ("denied", None),
            Asked::Stopped(Stopped::RanOut, _) => break ("expired", None),
        }
    };
    if args.json {
        line(serde_json::to_string(&Outcome { outcome, name }));
    } else {
        match name {
            Some(name) => say(format!("Signed in as {name}.")),
            None => say("Signed in."),
        }
    }
    Ok(if outcome == "approved" {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn log_out(system: &System, json: bool) {
    let file = system.login_file();
    let login = Login::open(&file);
    let ended = login.as_ref().is_none_or(|login| login.sign_out(&file));
    if json {
        return print(&serde_json::json!({ "ended": ended, "signedIn": false }));
    }
    match login {
        None => {
            // One it can't read is no use either.
            let _ = system::remove(&file);
            say("You weren't signed in.");
        }
        Some(_) if ended => say("Signed out."),
        Some(login) => {
            let host = login.server().split_once("://").map_or("", |(_, h)| h);
            say(format!(
                "Signed out here. Couldn't reach {host} to end it there; it ends by itself after 90 days, or on your account page."
            ));
        }
    }
}

fn who(system: &System, json: bool) -> Result<(), Error> {
    let name = match Login::open(&system.login_file()) {
        Some(login) => login.account()?,
        None => None,
    };
    match name {
        Some(name) if json => print(&serde_json::json!({ "name": name, "signedIn": true })),
        None if json => print(&serde_json::json!({ "signedIn": false })),
        Some(name) => say(name),
        None => say("Not signed in. Try: themespace login"),
    }
    Ok(())
}

fn take_back(system: &System, args: &Args) -> Result<(), Error> {
    let only = match args.app.as_deref() {
        Some([_, _, ..]) => return problem("Undo one app at a time, or all of the last apply."),
        Some([one]) => Some(one.as_str()),
        _ => None,
    };
    let preview = undo(system, only, true)?;
    if args.json && args.dry_run {
        print(&steps(&preview));
        return Ok(());
    }
    if !args.json && preview.is_empty() {
        say("Nothing to undo.");
        return Ok(());
    }
    let show = || history::show(&preview).iter().for_each(say);
    if args.dry_run {
        show();
        say("\nNothing was changed.");
        return Ok(());
    }
    if !args.yes && can_ask() {
        show();
        if !confirm("\nTake it back?") {
            return problem("Nothing was changed.");
        }
    }
    let done = undo(system, only, false)?;
    if args.json {
        print(&steps(&done));
        return Ok(());
    }
    for step in done {
        say(format!(
            "{}: took back {}.",
            apps::name_of(&step.app),
            step.theme
        ));
        for path in step.kept {
            say(format!(
                "  Left {}: you've changed it since.",
                path.display()
            ));
        }
    }
    Ok(())
}

/// What `undo --json` prints.
fn steps(steps: &[Undone]) -> apply::Steps {
    let mut all = apply::Steps::default();
    for step in steps {
        let put_back = format!("Put back what was there before {}", step.theme);
        let remove = format!("Remove this file, added for {}", step.theme);
        for (paths, action, summary) in [
            (&step.restored, "restore", put_back.as_str()),
            (&step.removed, "remove", remove.as_str()),
            (&step.kept, "keep", "Changed since, so it's left alone"),
        ] {
            all.changes.extend(paths.iter().map(|path| apply::Changed {
                app: step.app.clone(),
                path: path.clone(),
                action,
                summary: summary.to_owned(),
            }));
        }
        all.runs.extend(step.runs.iter().map(|why| apply::Run {
            app: step.app.clone(),
            why: why.clone(),
        }));
    }
    all
}

fn make_catalog(system: &System, args: &Args) -> Result<(), Error> {
    let [file, themes @ ..] = &args.rest[..] else {
        return problem("Say which file: themespace catalog themes.json nord KQMX-HTZR");
    };
    let login = system.login_file();
    let done = catalog::write_catalog(file, themes, |name| match name {
        "themespace" => Ok(all(&Catalog::themespace())),
        "tinted" => Ok(all(&Catalog::tinted())),
        name => Ok(vec![find(name, args.server(), &login)?]),
    })?;
    if args.json {
        print(&done);
        return Ok(());
    }
    let what = if done.written {
        "Wrote"
    } else {
        "Nothing changed in"
    };
    say(format!("{what} {file}: {} themes.", done.themes.len()));
    for name in done.changed {
        say(format!("  {name} is new or changed."));
    }
    for name in done.gone {
        say(format!("  {name} is gone."));
    }
    Ok(())
}
