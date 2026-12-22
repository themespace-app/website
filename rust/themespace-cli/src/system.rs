//! The computer: where things are kept, and careful reading and writing.
use std::{
    env, fs,
    hash::{BuildHasher as _, Hasher as _, RandomState},
    io::{self, Write as _},
    path::{Path, PathBuf},
};

use themespace::Error;

pub struct System {
    pub home: PathBuf,
    /// `~/.config`, or where someone moved it.
    pub config: PathBuf,
    /// `~/.local/state`, likewise.
    pub state: PathBuf,
}

/// A variable that's set to something.
pub fn variable(name: &str) -> Option<PathBuf> {
    env::var_os(name).filter(|v| !v.is_empty()).map(Into::into)
}

impl System {
    pub fn here() -> Result<Self, Error> {
        let home = env::home_dir()
            .filter(|home| !home.as_os_str().is_empty())
            .ok_or_else(|| Error("Couldn't find your home folder. Set HOME.".to_owned()))?;
        Ok(Self {
            config: variable("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config")),
            state: variable("XDG_STATE_HOME").unwrap_or_else(|| home.join(".local/state")),
            home,
        })
    }

    pub fn login_file(&self) -> PathBuf {
        self.config.join("themespace/auth.json")
    }

    pub fn history(&self) -> PathBuf {
        self.state.join("themespace/history")
    }
}

/// The full path of a program, if it's installed.
pub fn which(program: &str) -> Option<PathBuf> {
    let endings: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ".bat"]
    } else {
        &[""]
    };
    env::split_paths(&env::var_os("PATH")?)
        .filter(|folder| !folder.as_os_str().is_empty())
        .flat_map(|folder| {
            let named = |ending: &&str| folder.join(format!("{program}{ending}"));
            endings.iter().map(named).collect::<Vec<_>>()
        })
        .find(|path| path.is_file())
}

/// What's in a file, or nothing if there's no such file.
pub fn read(path: &Path) -> Result<Option<String>, Error> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => Err(Error(format!(
            "{} isn't plain text, so it was left alone.",
            path.display()
        ))),
        Err(error) => Err(Error(format!("Couldn't read {}: {error}.", path.display()))),
    }
}

/// Eight characters nobody else is using.
pub fn random() -> String {
    format!("{:08x}", RandomState::new().build_hasher().finish() as u32)
}

/// Through links, so a config kept elsewhere stays linked.
fn target(path: &Path) -> PathBuf {
    if let Ok(real) = fs::canonicalize(path) {
        return real;
    }
    match (path.parent().map(fs::canonicalize), path.file_name()) {
        (Some(Ok(folder)), Some(name)) => folder.join(name),
        _ => path.to_owned(),
    }
}

/// All or nothing, and with the permissions it had.
pub fn write(path: &Path, content: &str) -> Result<(), Error> {
    let real = target(path);
    let mut next = real.clone().into_os_string();
    next.push(format!(".{}.tmp", random()));
    let next = PathBuf::from(next);
    let write = || {
        if let Some(folder) = real.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut file = fs::File::create_new(&next)?;
        file.write_all(content.as_bytes())?;
        if let Ok(before) = fs::metadata(&real) {
            fs::set_permissions(&next, before.permissions())?;
        }
        drop(file);
        fs::rename(&next, &real)
    };
    write().map_err(|error: io::Error| {
        let _ = fs::remove_file(&next);
        Error(format!("Couldn't write {}: {error}.", path.display()))
    })
}

/// Removes a file, if it's there.
pub fn remove(path: &Path) -> Result<(), Error> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(Error(format!(
            "Couldn't remove {}: {error}.",
            path.display()
        ))),
        _ => Ok(()),
    }
}
