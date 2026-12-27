//! The logos apps came with, from the computer's own menu.
use std::{
    fs,
    path::{Path, PathBuf},
};

use image::{RgbaImage, imageops};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};

use crate::{apps::APPS, system::System};

pub enum Logo {
    Drawing(Box<usvg::Tree>),
    /// Its colors are already multiplied by how opaque they are.
    Picture(RgbaImage),
}

/// Those that come without one.
fn ours(app: &str) -> Option<&'static [u8]> {
    Some(match app {
        "bat" => include_bytes!("../logos/bat.svg"),
        "gitui" => include_bytes!("../logos/gitui.svg"),
        "micro" => include_bytes!("../logos/micro.svg"),
        "opencode" => include_bytes!("../logos/opencode.png"),
        "starship" => include_bytes!("../logos/starship.svg"),
        "tmux" => include_bytes!("../logos/tmux.svg"),
        "zellij" => include_bytes!("../logos/zellij.svg"),
        _ => return None,
    })
}

/// The hub's own.
pub fn hub() -> Option<Logo> {
    Logo::read(include_bytes!("../logos/themespace.png"))
}

/// By its path, or its short name if the hub themes it.
pub fn find(s: &System, program: &str) -> Option<Logo> {
    let known = APPS.iter().find(|app| app.id == program);
    if let Some(app) = known {
        let installed = app.icons.iter().find_map(|icon| named(s, icon));
        return installed.or_else(|| Logo::read(ours(app.id)?));
    }
    named(s, &icon_of(s, Path::new(program))?)
}

/// What the menu says the icon of a program is.
fn icon_of(s: &System, program: &Path) -> Option<String> {
    let folders = s.data.iter().map(|data| data.join("applications"));
    let files = folders.filter_map(|folder| fs::read_dir(folder).ok());
    let entries = files.flatten().flatten().filter_map(|file| {
        let path = file.path();
        let is_entry = path.extension().is_some_and(|e| e == "desktop");
        let text = is_entry.then(|| fs::read_to_string(&path).ok())??;
        // What comes after the first part is about other ways to start it.
        let main = text.split("\n[Desktop Action").next()?;
        let value = |key: &str| {
            let mut lines = main.lines();
            let found = lines.find_map(|line| line.strip_prefix(key)?.strip_prefix('='));
            found.map(|value| value.trim().to_owned())
        };
        Some((starts(&value("Exec")?)?, value("Icon")?))
    });
    let mut near = None;
    for (starts, icon) in entries {
        if starts == program || s.which(starts.to_str()?).as_deref() == Some(program) {
            return Some(icon);
        }
        if starts.file_name() == program.file_name() {
            near.get_or_insert(icon);
        }
    }
    near
}

/// The program in an entry's `Exec`.
fn starts(exec: &str) -> Option<PathBuf> {
    let first = match exec.strip_prefix('"') {
        Some(rest) => rest.split('"').next(),
        None => exec.split_whitespace().next(),
    };
    first.filter(|first| !first.is_empty()).map(PathBuf::from)
}

fn named(s: &System, icon: &str) -> Option<Logo> {
    let read = |path: PathBuf| Logo::read(&fs::read(path).ok()?);
    if Path::new(icon).is_absolute() {
        return read(icon.into());
    }
    // It names one icon, never a place.
    if icon.contains('/') {
        return None;
    }
    const FOLDERS: [&str; 10] = [
        "icons/hicolor/scalable/apps",
        "icons/hicolor/256x256/apps",
        "icons/hicolor/512x512/apps",
        "icons/hicolor/128x128/apps",
        "icons/hicolor/1024x1024/apps",
        "icons/hicolor/64x64/apps",
        "icons/hicolor/48x48/apps",
        "icons",
        "pixmaps",
        // KDE's own apps have theirs only here.
        "icons/breeze/apps/48",
    ];
    s.data.iter().find_map(|data| {
        FOLDERS.iter().find_map(|folder| {
            let at = |ending: &str| data.join(folder).join(format!("{icon}.{ending}"));
            read(at("svg")).or_else(|| read(at("png")))
        })
    })
}

fn premultiply(picture: &mut RgbaImage) {
    for pixel in picture.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        for color in &mut pixel.0[..3] {
            *color = (u16::from(*color) * alpha / 255) as u8;
        }
    }
}

impl Logo {
    fn read(bytes: &[u8]) -> Option<Self> {
        if let Ok(mut picture) = image::load_from_memory(bytes).map(|image| image.to_rgba8()) {
            premultiply(&mut picture);
            return Some(Self::Picture(picture));
        }
        let tree = usvg::Tree::from_data(bytes, &Default::default(), &Default::default()).ok()?;
        Some(Self::Drawing(Box::new(tree)))
    }

    /// Its pixels in a square, premultiplied. It's in the middle if it isn't one.
    pub fn at(&self, size: u32) -> Vec<u8> {
        let fit = |width: f32, height: f32| {
            let scale = size as f32 / width.max(height);
            let left = (size as f32 - width * scale) / 2.0;
            let top = (size as f32 - height * scale) / 2.0;
            (scale, left, top)
        };
        match self {
            Self::Drawing(tree) => {
                let mut square = Pixmap::new(size, size).expect("it's not empty");
                let (scale, left, top) = fit(tree.size().width(), tree.size().height());
                let place = Transform::from_row(scale, 0.0, 0.0, scale, left, top);
                resvg::render(tree, place, &mut square.as_mut());
                square.take()
            }
            Self::Picture(picture) => {
                let (scale, left, top) = fit(picture.width() as f32, picture.height() as f32);
                let sized = |side: u32| ((side as f32 * scale).round() as u32).max(1);
                let (width, height) = (sized(picture.width()), sized(picture.height()));
                let small =
                    imageops::resize(picture, width, height, imageops::FilterType::Triangle);
                let mut square = RgbaImage::new(size, size);
                imageops::replace(&mut square, &small, left as i64, top as i64);
                square.into_raw()
            }
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::{follow::tests::computer, system::write};

    const RED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 5"><rect width="10" height="5" fill="#f00"/></svg>"##;

    fn put(s: &System, path: &str, text: &str) {
        write(&s.data[0].join(path), text).unwrap();
    }

    #[test]
    fn an_app_nobody_told_it_about_has_the_logo_of_its_menu_entry() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &["notes"]);
        let program = folder.path().join("bin/notes");
        let program = program.to_str().unwrap();
        assert!(find(&s, program).is_none());
        put(&s, "icons/hicolor/scalable/apps/org.notes.svg", RED);
        let entry =
            "[Desktop Entry]\nExec=notes %U\nIcon=org.notes\n[Desktop Action x]\nExec=y\nIcon=z\n";
        put(&s, "applications/org.notes.desktop", entry);
        let logo = find(&s, program).unwrap().at(8);
        let pixel = |x: usize, y: usize| &logo[(y * 8 + x) * 4..][..4];
        // It's twice as wide as it's high, so there's nothing above and below.
        assert_eq!(pixel(4, 4), [255, 0, 0, 255]);
        assert_eq!(pixel(4, 0), [0; 4]);
        assert!(find(&s, "/somewhere/else").is_none());
    }

    #[test]
    fn one_the_hub_themes_has_the_installed_logo_or_the_one_here() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &[]);
        assert!(find(&s, "tmux").is_some());
        assert!(find(&s, "ghostty").is_none());
        put(&s, "pixmaps/com.mitchellh.ghostty.svg", RED);
        assert!(find(&s, "ghostty").is_some());
        assert!(
            APPS.iter()
                .all(|app| !app.icons.is_empty() || app.id != "ghostty")
        );
        assert!(hub().is_some());
    }

    #[test]
    fn a_broken_or_odd_icon_is_no_logo() {
        let folder = tempfile::tempdir().unwrap();
        let s = computer(folder.path(), &[]);
        put(&s, "pixmaps/bad.png", "not a picture");
        put(&s, "secret.svg", RED);
        assert!(named(&s, "bad").is_none());
        assert!(named(&s, "../secret").is_none());
    }
}
