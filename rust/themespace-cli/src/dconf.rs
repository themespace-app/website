//! The database GNOME's apps keep their settings in. Each setting is a file to the
//! rest of this program, in a folder where the database itself is, so there's never a
//! real one. On a computer made up for a test they are real ones.
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use themespace::Error;

use crate::{running, system::System};

/// Where a setting is, such as `org/gnome/TextEditor/style-scheme`.
pub fn setting(s: &System, name: &str) -> PathBuf {
    s.config.join("dconf/user").join(name)
}

/// Whether it's a setting, and no file someone could open.
pub fn is_one(s: &System, path: &Path) -> bool {
    path.starts_with(s.config.join("dconf/user"))
}

/// The computer it's on and its name, if it's a setting.
pub fn named(path: &Path) -> Option<(System, String)> {
    let s = System::here().ok()?;
    let name = path.strip_prefix(s.config.join("dconf/user")).ok()?;
    let name = name.to_str().filter(|name| !name.is_empty())?;
    Some((s.clone(), format!("/{name}")))
}

fn ask(s: &System, program: &str, words: &[&str]) -> Result<String, Error> {
    let failed = |problem: &str| Error(format!("Couldn't use {program}: {problem}."));
    let program = s.which(program).ok_or_else(|| failed("it isn't here"))?;
    let mut asked = Command::new(program);
    let said = asked.args(words).stdin(Stdio::null()).output();
    let said = said.map_err(|error| failed(&error.to_string()))?;
    if !said.status.success() {
        let problem = String::from_utf8_lossy(&said.stderr).trim().to_owned();
        return Err(failed(&problem));
    }
    Ok(String::from_utf8_lossy(&said.stdout).trim().to_owned())
}

/// As someone would type it, or nothing if it isn't set.
pub fn read(s: &System, name: &str) -> Result<Option<String>, Error> {
    // A computer without it has none of these settings.
    if s.which("dconf").is_none() {
        return Ok(None);
    }
    let value = ask(s, "dconf", &["read", name])?;
    Ok(Some(value).filter(|value| !value.is_empty()))
}

/// Sets it, or takes it away.
pub fn write(s: &System, name: &str, value: Option<&str>) -> Result<(), Error> {
    if !is_ours(s)? {
        return Err(Error(
            "The settings of this session belong to another home, so they were left alone."
                .to_owned(),
        ));
    }
    match value {
        Some(value) => ask(s, "dconf", &["write", name, value]),
        None => ask(s, "dconf", &["reset", name]),
    }
    .map(drop)
}

/// Whoever asks, the session's own service writes, to the home that has.
fn is_ours(s: &System) -> Result<bool, Error> {
    let bus = "org.freedesktop.DBus";
    let call = |words: &[&str]| {
        let mut all = vec!["--user", "--timeout=3", "call", bus, "/", bus];
        all.extend(words);
        ask(s, "busctl", &all)
    };
    call(&["StartServiceByName", "su", "ca.desrt.dconf", "0"])?;
    let id = call(&["GetConnectionUnixProcessID", "s", "ca.desrt.dconf"])?;
    let id = id.strip_prefix("u ").and_then(|id| id.parse().ok());
    Ok(id.is_some_and(|id| running::is_of(s, id)))
}
