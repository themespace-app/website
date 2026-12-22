//! Files only this person can read.
use std::{
    fs::{self, File},
    io::{self, Write as _},
    path::Path,
    time::SystemTime,
};

fn options() -> fs::OpenOptions {
    #[allow(unused_mut)]
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

/// Makes a folder, if it isn't there.
pub(crate) fn folder(path: &Path) -> io::Result<()> {
    let mut make = fs::DirBuilder::new();
    make.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
    make.create(path)
}

/// Opens a file, and makes it if it isn't there.
pub(crate) fn open(path: &Path) -> io::Result<File> {
    options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

/// Replaces a file whole. It's never readable by anyone else, not even for a moment.
pub(crate) fn write(file: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = file.parent() {
        folder(parent)?;
    }
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut name = file.as_os_str().to_owned();
    name.push(format!(".{}-{stamp}", std::process::id()));
    let written = options()
        .write(true)
        .create_new(true)
        .open(&name)
        .and_then(|mut out| out.write_all(text.as_bytes()))
        .and_then(|()| fs::rename(&name, file));
    if written.is_err() {
        let _ = fs::remove_file(&name);
    }
    written
}
