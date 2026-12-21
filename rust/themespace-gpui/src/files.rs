//! Pictures someone picks or drops, to make a theme from.
use themespace::{Error, IMAGE_SIDE};

const IMAGE_LIMIT: usize = 12 * 1024 * 1024;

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
