//! The app wears a theme that isn't kept yet.
use super::*;

/// Between the bar and the edge of the app's window.
const MARGIN: f32 = 16.0;

/// A theme someone brought, until they keep it or go back.
#[derive(Clone, Debug)]
pub(super) struct Trying {
    added: Added,
    /// So the keyboard goes to the bar once.
    focused: bool,
}

impl Trying {
    /// The app's settings, if this theme were kept.
    pub fn settings(&self, ui: &Ui, settings: &Settings) -> Settings {
        let mut settings = settings.clone();
        settings.adopt(self.added.clone(), system_is_dark(ui));
        settings
    }
}

/// What the computer is set to, whatever the app wears.
fn system_is_dark(ui: &Ui) -> bool {
    let ctx = ui.ctx();
    let system = ctx.system_theme();
    system.unwrap_or_else(|| ctx.options(|o| o.fallback_theme)) == egui::Theme::Dark
}

impl AppearancePanel {
    /// The app wears it, until someone keeps it.
    pub(super) fn try_on(&mut self, added: Added) {
        if self.editor.is_some() {
            let text = "Save or close the theme you're making first.";
            self.message = Some(Message::Problem(text.to_owned()));
            return;
        }
        self.close_browser();
        self.trying = Some(Trying {
            added,
            focused: false,
        });
    }

    /// Keeps the theme, or goes back, from the bottom of the app's window.
    pub(super) fn trying_bar(&mut self, ui: &Ui, settings: &mut Settings, colors: &Colors) {
        let Some(mut trying) = self.trying.take() else {
            return;
        };
        let screen = ui.ctx().content_rect();
        let frame = egui::Frame::new()
            .fill(ui.visuals().panel_fill)
            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
            .corner_radius(look::corner(ui))
            .shadow(ui.visuals().window_shadow)
            .inner_margin(egui::Margin {
                left: 16,
                ..egui::Margin::same(8)
            });
        let (mut back, mut keep) = (false, false);
        egui::Area::new(egui::Id::unique("themespace-trying"))
            // Over the app's own windows too.
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::CENTER_BOTTOM)
            .fixed_pos(screen.center_bottom() - vec2(0.0, MARGIN))
            .show(ui.ctx(), |ui| {
                frame.show(ui, |ui| {
                    // As tall as the buttons, so the words line up with theirs.
                    ui.spacing_mut().interact_size.y = look::LINE;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let name = &trying.added.theme.name;
                        let said = words(ui, name, screen.width() - MARGIN * 2.0);
                        if !std::mem::replace(&mut trying.focused, true) {
                            said.request_focus();
                        }
                        ui.add_space(8.0);
                        back = ui.button("Go back").clicked();
                        keep = ui.add(look::primary_words(colors, "Keep")).clicked();
                    });
                });
            });
        if keep {
            let id = settings.adopt(trying.added, system_is_dark(ui));
            self.message = Some(added(settings, &id));
        } else if !back {
            self.trying = Some(trying);
        }
    }
}

/// "Trying" and the theme's name, short enough to leave room for the buttons. The
/// keyboard starts here, so its next stop is "Go back".
fn words(ui: &mut Ui, name: &str, width: f32) -> Response {
    let mut job = egui::text::LayoutJob::default();
    let font = egui::FontSelection::Default;
    for text in [RichText::new("Trying "), look::strong(name)] {
        let color = ui.visuals().text_color();
        text.color(color)
            .append_to(&mut job, ui.style(), font.clone(), Align::Center);
    }
    let buttons = TextStyle::Button.resolve(ui.style()).size * 13.0;
    job.wrap = egui::text::TextWrapping::truncate_at_width((width - buttons).max(60.0));
    let line = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let (rect, said) = ui.allocate_exact_size(line.size(), Sense::focusable_noninteractive());
    said.widget_info(|| WidgetInfo::labeled(Kind::Label, true, format!("Trying {name}")));
    let color = ui.visuals().text_color();
    ui.painter().galley(rect.min, line, color);
    said
}
