//! Files someone picks or drops.
use egui::Context;
use themespace::{Error, IMAGE_SIDE};

use crate::waiting::Waiting;

const THEME_LIMIT: usize = 1024 * 1024;
const IMAGE_LIMIT: usize = 12 * 1024 * 1024;

/// Nothing when they closed the window without picking.
pub(crate) fn pick<T: Send + 'static>(
    ctx: &Context,
    name: &str,
    endings: &[&str],
    read: fn(&[u8]) -> Result<T, Error>,
) -> Waiting<Option<T>> {
    // macOS wants the window made on this thread, and waited for on another.
    let window = rfd::AsyncFileDialog::new()
        .add_filter(name, endings)
        .pick_file();
    Waiting::start(ctx, move || {
        pollster::block_on(async {
            match window.await {
                Some(file) => read(&file.read().await).map(Some),
                None => Ok(None),
            }
        })
    })
}

pub(crate) fn theme(bytes: &[u8]) -> Result<String, Error> {
    if bytes.len() > THEME_LIMIT {
        return Err(Error("Choose a theme file smaller than 1 MB.".to_owned()));
    }
    let text = std::str::from_utf8(bytes);
    text.map(|text| text.trim_start_matches('\u{feff}').to_owned())
        .map_err(|_| Error("That file isn't a theme. Choose a ThemeSpace JSON file.".to_owned()))
}

/// The picture's pixels, small enough to read its colours from.
pub(crate) fn image(bytes: &[u8]) -> Result<Vec<u8>, Error> {
    if bytes.len() > IMAGE_LIMIT {
        return Err(Error("Choose an image smaller than 12 MB.".to_owned()));
    }
    let unreadable =
        || Error("This image could not be read. Choose a PNG, JPG, WebP or GIF.".to_owned());
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| unreadable())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    reader.limits(limits);
    let mut image = reader.decode().map_err(|_| unreadable())?;
    if image.width().max(image.height()) > IMAGE_SIDE {
        image = image.thumbnail(IMAGE_SIDE, IMAGE_SIDE);
    }
    Ok(image.to_rgba8().into_raw())
}

/// Saves `text` where someone chooses. The file's name, or nothing when they
/// closed the window.
pub(crate) fn save(ctx: &Context, name: &str, text: String) -> Waiting<Option<String>> {
    let window = rfd::AsyncFileDialog::new()
        .add_filter("Themes", &["json"])
        .set_file_name(name)
        .save_file();
    Waiting::start(ctx, move || {
        pollster::block_on(async {
            let Some(file) = window.await else {
                return Ok(None);
            };
            let problem =
                |_| Error("That file couldn't be saved. Choose another place.".to_owned());
            file.write(text.as_bytes()).await.map_err(problem)?;
            Ok(Some(file.file_name()))
        })
    })
}
