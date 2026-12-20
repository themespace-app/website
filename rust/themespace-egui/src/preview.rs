//! The app wearing a theme that isn't saved yet.
use egui::{Plugin, Ui};
use themespace::Settings;

/// Puts the app's own theme back if the panel stops being drawn while someone
/// is making a theme, such as when they go to another page.
#[derive(Default)]
pub(crate) struct Preview {
    pub real: Option<Settings>,
    pub drawn: bool,
}

impl Plugin for Preview {
    fn debug_name(&self) -> &'static str {
        "themespace-preview"
    }
    fn on_end_pass(&mut self, ui: &mut Ui) {
        if !std::mem::take(&mut self.drawn)
            && let Some(real) = self.real.take()
        {
            crate::apply(ui.ctx(), &real);
        }
    }
}
