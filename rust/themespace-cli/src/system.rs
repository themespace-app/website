//! The computer: where things are kept, and careful reading and writing.
use std::{
    env,
    ffi::OsString,
    fs,
    hash::{BuildHasher as _, Hasher as _, RandomState},
    io::{self, Seek as _, Write as _},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
};

use themespace::Error;

use crate::dconf;

#[derive(Clone)]
pub struct System {
    pub home: PathBuf,
    /// `~/.config`, or where someone moved it.
    pub config: PathBuf,
    /// `~/.local/state`, likewise.
    pub state: PathBuf,
    /// `~/.local/share`, likewise, and then those every person here shares.
    pub data: Vec<PathBuf>,
    /// Where programs are.
    pub path: OsString,
    /// What tells which programs are open, `/proc`.
    pub proc: PathBuf,
    /// The terminals of open windows, `/dev/pts`.
    pub terminals: PathBuf,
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
        let mut data = vec![variable("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share"))];
        let shared = env::var_os("XDG_DATA_DIRS").filter(|dirs| !dirs.is_empty());
        let shared = shared.unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        data.extend(env::split_paths(&shared));
        // Not in the list everywhere.
        data.extend([
            home.join(".local/share/flatpak/exports/share"),
            "/var/lib/flatpak/exports/share".into(),
        ]);
        Ok(Self {
            data,
            config: variable("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config")),
            state: variable("XDG_STATE_HOME").unwrap_or_else(|| home.join(".local/state")),
            home,
            path: env::var_os("PATH").unwrap_or_default(),
            proc: "/proc".into(),
            terminals: "/dev/pts".into(),
        })
    }

    pub fn login_file(&self) -> PathBuf {
        self.config.join("themespace/auth.json")
    }

    pub fn history(&self) -> PathBuf {
        self.state.join("themespace/history")
    }

    /// The full path of a program, if it's installed.
    pub fn which(&self, program: &str) -> Option<PathBuf> {
        let endings: &[&str] = if cfg!(windows) {
            &[".exe", ".cmd", ".bat"]
        } else {
            &[""]
        };
        env::split_paths(&self.path)
            .filter(|folder| !folder.as_os_str().is_empty())
            .flat_map(|folder| {
                let named = |ending: &&str| folder.join(format!("{program}{ending}"));
                endings.iter().map(named).collect::<Vec<_>>()
            })
            .find(|path| path.is_file())
    }
}

/// Starts a program, which goes on after this one.
pub fn start(program: &Path) -> io::Result<()> {
    let mut command = Command::new(program);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut started = command.spawn()?;
    // Someone has to hear that it ended.
    thread::spawn(move || started.wait());
    Ok(())
}

/// What's in a file, or nothing if there's no such file.
pub fn read(path: &Path) -> Result<Option<String>, Error> {
    if let Some((s, name)) = dconf::named(path) {
        return dconf::read(&s, &name);
    }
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

/// An open Zed watches its settings file itself, so it would hear of the first new
/// file put in its place and of nothing after that.
fn is_watched_itself(path: &Path) -> bool {
    path.ends_with("zed/settings.json")
}

/// Into the file that's there, or as it was if that fails.
fn write_into(path: &Path, content: &str) -> io::Result<()> {
    let before = fs::read(path)?;
    let mut file = fs::OpenOptions::new().write(true).open(path)?;
    let mut put = |content: &[u8]| {
        file.rewind()?;
        file.write_all(content)?;
        file.set_len(content.len() as u64)
    };
    put(content.as_bytes()).inspect_err(|_| {
        let _ = put(&before);
    })
}

/// Lets it be run, as a script has to be.
fn runs(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    let _ = path;
    Ok(())
}

/// All or nothing, and with the permissions it had.
pub fn write(path: &Path, content: &str) -> Result<(), Error> {
    if let Some((s, name)) = dconf::named(path) {
        return dconf::write(&s, &name, Some(content));
    }
    let real = target(path);
    if is_watched_itself(path) && write_into(&real, content).is_ok() {
        return Ok(());
    }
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
        } else if content.starts_with("#!") {
            runs(&next)?;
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
    if let Some((s, name)) = dconf::named(path) {
        return dconf::write(&s, &name, None);
    }
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(Error(format!(
            "Couldn't remove {}: {error}.",
            path.display()
        ))),
        _ => Ok(()),
    }
}
