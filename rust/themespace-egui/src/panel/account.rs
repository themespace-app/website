//! The round button beside "Add theme": the ThemeSpace account, and every theme
//! made or added here in one file.
use egui::{Align2, FontId, Vec2};

use super::*;

/// As tall as the buttons beside it.
const SIDE: f32 = 25.0;

/// What someone chose in its menu.
enum Choice {
    #[cfg(feature = "online")]
    SignIn,
    #[cfg(feature = "online")]
    Mine,
    #[cfg(feature = "online")]
    SignOut,
    Export,
    Import,
}

impl AppearancePanel {
    /// Whether there's an account to sign in to here.
    fn has_account(&self) -> bool {
        #[cfg(feature = "online")]
        return self.online && self.login_file.is_some();
        #[cfg(not(feature = "online"))]
        false
    }

    /// `Some` while signed in, with the account's name if it has one.
    fn signed_in(&self) -> Option<Option<String>> {
        #[cfg(feature = "online")]
        if self.has_account() {
            return self.login.as_ref().map(|l| l.name().map(str::to_owned));
        }
        None
    }

    pub(super) fn account_button(&mut self, ui: &mut Ui, settings: &mut Settings, colors: &Colors) {
        let button = self.avatar(ui, colors);
        let mut chosen = None;
        Popup::menu(&button).show(|ui| {
            ui.set_min_width(210.0);
            chosen = self.account_menu(ui, settings);
        });
        match chosen {
            #[cfg(feature = "online")]
            Some(Choice::SignIn) => self.start_sign_in(ui.ctx(), None),
            #[cfg(feature = "online")]
            Some(Choice::Mine) => {
                self.open_browser();
                if let Some(browser) = &mut self.browser {
                    browser.tab = Tab::Mine;
                }
            }
            #[cfg(feature = "online")]
            Some(Choice::SignOut) => self.sign_out(),
            Some(Choice::Export) => self.export(ui, settings),
            Some(Choice::Import) => self.import_all(ui),
            None => {}
        }
    }

    /// The account's first letter, a person, or three dots with no account here.
    fn avatar(&self, ui: &mut Ui, colors: &Colors) -> Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(SIDE), Sense::click());
        let signed_in = self.signed_in();
        let (name, hint) = match (&signed_in, self.has_account()) {
            (Some(Some(name)), _) => ("Account", format!("Signed in as {name}")),
            (Some(None), _) => ("Account", "Signed in to ThemeSpace".to_owned()),
            (None, true) => (
                "Account",
                "Sign in, or export and import your themes".to_owned(),
            ),
            (None, false) => (
                "Export or import themes",
                "Export or import your themes".to_owned(),
            ),
        };
        response.widget_info(|| WidgetInfo::labeled(Kind::Button, ui.is_enabled(), name));
        let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&response));
        let lit = response.hovered() || response.has_focus() || open;
        let painter = ui.painter();
        let (center, radius) = (rect.center(), SIDE / 2.0);
        let visuals = ui.visuals();
        match &signed_in {
            Some(name) => {
                let accent = color32(colors.accent_fill);
                let fill = if lit {
                    accent.gamma_multiply(0.85)
                } else {
                    accent
                };
                painter.circle_filled(center, radius, fill);
                let ink = color32(colors.accent_foreground);
                match name.as_deref().and_then(|n| n.chars().next()) {
                    Some(first) => {
                        let letter = first.to_uppercase().to_string();
                        let font = FontId::proportional(12.5);
                        painter.text(center, Align2::CENTER_CENTER, letter, font, ink);
                    }
                    None => icon::paint(painter, center, 14.0, icon::USER, ink),
                }
            }
            None => {
                // Dressed as the buttons beside it.
                let look = match lit {
                    true => &visuals.widgets.hovered,
                    false => &visuals.widgets.inactive,
                };
                painter.circle_filled(center, radius, look.weak_bg_fill);
                painter.circle_stroke(center, radius - 0.5, look.bg_stroke);
                let color = look.fg_stroke.color;
                let picture = if self.has_account() {
                    icon::USER
                } else {
                    icon::MORE
                };
                icon::paint(painter, center, 14.0, picture, color);
            }
        }
        if response.has_focus() {
            let edge = visuals.widgets.active.bg_stroke;
            painter.circle_stroke(center, radius + 2.0, edge);
        }
        response.on_hover_text(hint)
    }

    fn account_menu(&self, ui: &mut Ui, settings: &Settings) -> Option<Choice> {
        let mut chosen = None;
        #[cfg(feature = "online")]
        let signed_in = self.has_account() && self.login.is_some();
        #[cfg(feature = "online")]
        if self.has_account() {
            match self.who() {
                Some(who) => {
                    ui.add(egui::Label::new(look::strong(who)).truncate());
                    if ui.button("Themes in your account").clicked() {
                        chosen = Some(Choice::Mine);
                    }
                }
                None => {
                    let free = !self.is_signing_in();
                    let sign_in = ui
                        .add_enabled(free, Button::new("Sign in to ThemeSpace"))
                        .on_hover_text("Use the themes saved to your account here");
                    if sign_in.clicked() {
                        chosen = Some(Choice::SignIn);
                    }
                }
            }
            ui.separator();
        }
        let any = !settings.added().is_empty();
        let export = ui
            .add_enabled(any, Button::new("Export your themes"))
            .on_hover_text("Every theme made or added here, in one file")
            .on_disabled_hover_text("Make or add a theme first");
        if export.clicked() {
            chosen = Some(Choice::Export);
        }
        if ui.button("Import themes").clicked() {
            chosen = Some(Choice::Import);
        }
        // Last, away from the rest.
        #[cfg(feature = "online")]
        if signed_in {
            ui.separator();
            let out = ui.button("Sign out").on_hover_text(SIGN_OUT_HINT);
            if out.clicked() {
                chosen = Some(Choice::SignOut);
            }
        }
        chosen
    }

    fn export(&mut self, ui: &Ui, settings: &Settings) {
        let file = settings.export();
        #[cfg(feature = "files")]
        {
            self.saving = Some(files::save(ui.ctx(), "themes.json", file));
            self.message = None;
        }
        #[cfg(not(feature = "files"))]
        {
            ui.ctx().copy_text(file);
            let count = themes(settings.added().len());
            self.message = Some(Message::Done(format!("Copied your {count} as JSON.")));
        }
    }

    fn import_all(&mut self, ui: &Ui) {
        #[cfg(feature = "files")]
        {
            self.opening = Some(files::pick(ui.ctx(), "Themes", &["json"], files::theme));
            self.message = None;
        }
        #[cfg(not(feature = "files"))]
        {
            let _ = ui;
            self.open_browser();
            if let Some(browser) = &mut self.browser {
                browser.import = Some(Import::default());
            }
        }
    }

    /// Takes in a file someone saved or chose from the menu.
    #[cfg(feature = "files")]
    pub(super) fn finish_files(&mut self, ui: &Ui, settings: &mut Settings) {
        if let Some(answer) = self.saving.as_ref().and_then(Waiting::take) {
            self.saving = None;
            self.message = match answer {
                Ok(Some(name)) => {
                    let count = themes(settings.added().len());
                    Some(Message::Done(format!("Saved your {count} to {name}.")))
                }
                Ok(None) => None,
                Err(error) => Some(Message::Problem(error.to_string())),
            };
        }
        if let Some(answer) = self.opening.as_ref().and_then(Waiting::take) {
            self.opening = None;
            match answer {
                Ok(Some(text)) => self.add(ui, settings, &text),
                Ok(None) => {}
                Err(error) => self.message = Some(Message::Problem(error.to_string())),
            }
        }
    }
}

/// "1 theme", "3 themes".
pub(super) fn themes(count: usize) -> String {
    match count {
        1 => "1 theme".to_owned(),
        n => format!("{n} themes"),
    }
}
