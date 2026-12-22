//! Bringing in a theme with a code, a file or pasted JSON.
use super::*;

const EXAMPLE: &str =
    "{\n  \"schemaVersion\": 1,\n  \"name\": \"Rosewood\",\n  \"modes\": { … }\n}";

impl AppearancePanel {
    pub(super) fn import(
        &mut self,
        ui: &mut Ui,
        settings: &mut Settings,
        colors: &Colors,
        mut import: Import,
        height: Option<f32>,
    ) {
        #[cfg(feature = "files")]
        if let Some(answer) = import.file.as_ref().and_then(Waiting::take) {
            import.file = None;
            match answer {
                Ok(Some(text)) => self.add(ui, settings, &text),
                Ok(None) => {}
                Err(error) => self.message = Some(Message::Problem(error.to_string())),
            }
        }
        let waiting = self.is_looking_up() || self.is_signing_in();
        let (mut add, mut cancel) = (false, false);
        let mut content = |this: &mut Self, ui: &mut Ui| {
            if this.message.is_some() {
                this.say(ui);
                ui.add_space(6.0);
            }
            let label = ui.label(look::strong("Theme code or link"));
            let width = ui.available_width();
            let field = look::field(ui, &mut import.code)
                .id_salt("themespace-entry")
                .hint_text("KQMX-HTZR")
                .desired_width(width);
            let field = ui.add_enabled(!waiting, field).labelled_by(label.id);
            if field.changed() {
                this.message = None;
            }
            add |= field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if this.is_looking_up() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Looking it up…");
                });
            } else if !this.is_signing_in() {
                look::quiet(
                    ui,
                    "From a theme's page on ThemeSpace, or someone who shared theirs.",
                );
            }
            #[cfg(feature = "online")]
            this.sign_in(ui, colors);
            ui.add_space(8.0);
            look::divider(
                ui,
                match cfg!(feature = "files") {
                    true => "OR USE A FILE OR JSON",
                    false => "OR USE JSON",
                },
            );
            ui.add_space(4.0);
            #[cfg(feature = "files")]
            {
                this.drop_zone(ui, settings, &mut import, waiting);
                ui.add_space(10.0);
            }
            let label = ui.label(look::strong("Theme JSON"));
            let width = ui.available_width();
            let json = TextEdit::multiline(&mut import.json)
                .id_salt("themespace-json")
                .font(TextStyle::Monospace)
                .margin(egui::Margin::symmetric(12, 10))
                .background_color(look::raised(ui, 0.04))
                .hint_text(RichText::new(EXAMPLE).monospace())
                .desired_rows(7)
                .desired_width(width);
            let json = egui::ScrollArea::vertical()
                .id_salt("themespace-json-scroll")
                .max_height(180.0)
                .show(ui, |ui| ui.add_enabled(!waiting, json))
                .inner
                .labelled_by(label.id);
            if json.changed() {
                this.message = None;
            }
        };
        match height {
            Some(height) => {
                let id = "themespace-import";
                look::scroll(ui, id, height - 60.0, false, |ui| content(self, ui));
            }
            None => content(self, ui),
        }
        ui.add_space(12.0);
        let entry = match import.code.trim() {
            "" => import.json.trim().to_owned(),
            code => code.to_owned(),
        };
        let ready = !waiting && !entry.is_empty();
        look::actions(ui, |ui| {
            // Faded, the accent leaves its text too faint to read.
            let button = match ready {
                true => look::primary(colors, icon::ADD, "Import theme"),
                false => look::button(icon::ADD, "Import theme"),
            };
            add |= ui.add_enabled(ready, button).clicked();
            cancel = !self.is_signing_in() && ui.button("Cancel").clicked();
        });
        if let Some(browser) = &mut self.browser
            && !cancel
        {
            browser.import = Some(import);
        }
        if cancel {
            self.message = None;
            if !self.has_more() {
                self.close_browser();
            }
        } else if add && ready {
            self.add(ui, settings, &entry);
        }
    }

    /// Takes a theme file, chosen or dropped.
    #[cfg(feature = "files")]
    fn drop_zone(&mut self, ui: &mut Ui, settings: &mut Settings, import: &mut Import, off: bool) {
        let over = ui.input(|i| !i.raw.hovered_files.is_empty());
        let mut frame = look::card(ui).inner_margin(egui::Margin::symmetric(16, 12));
        if over {
            frame.stroke = Stroke::new(2.0, ui.visuals().hyperlink_color);
        }
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(look::strong("Theme file"));
                    look::quiet(ui, "Drop a ThemeSpace .json file, or choose one");
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let choose = look::button(icon::IMPORT, "Choose file");
                    let free = !off && import.file.is_none();
                    if ui.add_enabled(free, choose).clicked() {
                        let file = files::pick(ui.ctx(), "Theme", &["json"], files::theme);
                        import.file = Some(file);
                        self.message = None;
                    }
                });
            });
        });
        let dropped = ui.input(|i| i.raw.dropped_files.first().cloned());
        if let Some(file) = dropped
            && !off
        {
            let bytes = file.bytes().map_err(themespace::Error);
            match bytes.and_then(|bytes| files::theme(&bytes)) {
                Ok(text) => self.add(ui, settings, &text),
                Err(error) => self.message = Some(Message::Problem(error.to_string())),
            }
        }
    }

    /// Shows what a code or link holds before the app wears it.
    pub(super) fn show_found(&mut self, added: Added) {
        if self.browser.is_none() {
            self.open_browser();
        }
        if let Some(browser) = &mut self.browser {
            browser.import.get_or_insert_default();
            browser.found = Some(added);
        }
    }

    /// The card of a theme someone brought, before they decide.
    pub(super) fn found(&mut self, ui: &mut Ui, settings: &mut Settings, colors: &Colors) {
        let found = self.browser.as_ref().and_then(|b| b.found.clone());
        let Some(found) = found else {
            return;
        };
        if self.message.is_some() {
            self.say(ui);
            ui.add_space(6.0);
        }
        card::found(ui, &found.theme);
        ui.add_space(12.0);
        look::actions(ui, |ui| {
            if ui.add(look::primary_words(colors, "Try it")).clicked() {
                self.try_on(found);
            } else if ui.add(look::button(icon::ADD, "Add")).clicked() {
                let id = settings.insert_all(vec![found]).remove(0);
                settings.choose(&id);
                self.use_added(settings, &id);
            } else if ui.button("Choose another").clicked() {
                self.message = None;
                if let Some(browser) = &mut self.browser {
                    browser.found = None;
                }
            }
        });
    }

    /// Adds a file's themes, without trying one first.
    #[cfg(feature = "files")]
    pub(super) fn add_all(&mut self, ui: &Ui, settings: &mut Settings, file: &str) {
        match Pasted::read(file) {
            Ok(Pasted::Theme(theme)) => {
                let id = settings.add(*theme, None);
                self.use_added(settings, &id);
            }
            _ => self.add(ui, settings, file),
        }
    }

    /// Brings in what was pasted: a code, a link, or a theme's JSON.
    pub(super) fn add(&mut self, ui: &Ui, settings: &mut Settings, entry: &str) {
        let _ = ui;
        let brought = |theme: Theme, code| Added {
            theme,
            code,
            private: false,
        };
        let problem = match Pasted::read(entry) {
            Err(error) => error.to_string(),
            Ok(Pasted::Theme(theme)) => {
                let added = brought(*theme, None);
                // A link doesn't say what it holds, so its card shows first.
                return match entry.trim_start().starts_with('{') {
                    true => self.try_on(added),
                    false => self.show_found(added),
                };
            }
            Ok(Pasted::Themes(themes)) if themes.is_empty() => {
                "This file has no themes.".to_owned()
            }
            Ok(Pasted::Themes(themes)) => {
                let ids = settings.insert_all(themes);
                self.browser = None;
                let text = match ids.as_slice() {
                    [id] => format!(
                        "Added {}.",
                        settings.find(id).map_or("1 theme", |t| &t.name)
                    ),
                    _ => format!("Added {}.", account::themes(ids.len())),
                };
                return self.message = Some(Message::Done(text));
            }
            Ok(Pasted::Code(code)) => {
                if let Some(theme) = Theme::by_code(&code) {
                    return self.show_found(brought(theme.clone(), Some(code)));
                }
                #[cfg(feature = "online")]
                if self.online {
                    return self.look_up(ui.ctx(), Wanted::Code(code));
                }
                let code = show_code(&code);
                format!("This app has no theme with the code {code}.")
            }
            Ok(Pasted::Published(id)) => {
                #[cfg(feature = "online")]
                if self.online {
                    return self.look_up(ui.ctx(), Wanted::Published(id));
                }
                let _ = id;
                "This app is offline, so it can't open this link. Use the theme's JSON instead."
                    .to_owned()
            }
        };
        self.message = Some(Message::Problem(problem));
    }

    fn use_added(&mut self, settings: &Settings, id: &str) {
        self.browser = None;
        self.trying = None;
        self.message = Some(added(settings, id));
    }
}
