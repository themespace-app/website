//! Without the `inspect` feature GPUI doesn't say what it drew. Nothing offers to look
//! then.
use gpui_kit::{Bounds, Hsla, Pixels, Point, Window};
use themespace::{Colors, Shade};

pub(crate) fn marker() -> Hsla {
    gpui_kit::transparent_black()
}

pub(crate) struct Drawn;

impl Drawn {
    pub fn read(_: &Window, _: &Colors) -> Self {
        Self
    }
    pub fn under(&self, _: Point<Pixels>) -> Option<(Bounds<Pixels>, Option<&'static Shade>)> {
        None
    }
    pub fn uses(&self, _: &'static Shade) -> Vec<Bounds<Pixels>> {
        Vec::new()
    }
}
