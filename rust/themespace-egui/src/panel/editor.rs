//! Making a theme while the app wears it.
use super::*;

const WIDTH: f32 = 340.0;

#[derive(Clone, Debug)]
pub(super) struct Editor {
    draft: Draft,
    appearance: Appearance,
    /// Every colour, instead of the eight most come from.
    advanced: bool,
    /// The colour codes being typed.
    hex: BTreeMap<&'static str, String>,
    /// What the app shows meanwhile.
    pub worn: Option<Settings>,
    #[cfg(feature = "files")]
    image: Option<Waiting<Option<Vec<u8>>>>,
}

impl Editor {
    pub fn new(draft: Draft, shown: Appearance) -> Self {
        let appearance = match draft.theme().palette(shown) {
            Some(_) => shown,
            None => draft.theme().default_appearance(),
        };
        Self {
            draft,
            appearance,
            advanced: false,
            hex: BTreeMap::new(),
            worn: None,
            #[cfg(feature = "files")]
            image: None,
        }
    }

    /// The app's settings, if this theme were in use.
    pub fn settings(&self, settings: &Settings) -> Settings {
        let mut settings = settings.clone();
        let mut theme = self.draft.theme().clone();
        theme.id = "themespace-draft".to_owned();
        let id = settings.insert(theme, None);
        settings.choose_for(&id, self.appearance);
        settings.mode = match self.appearance {
            Appearance::Light => Mode::Light,
            Appearance::Dark => Mode::Dark,
        };
        settings
    }
}

impl AppearancePanel {
    pub(super) fn editor_window(&mut self, ui: &Ui, settings: &mut Settings, colors: &Colors) {
        if self.editor.is_none() {
            return;
        }
        let screen = ui.ctx().content_rect();
        let corner = pos2(screen.right() - WIDTH - 60.0, screen.top() + 48.0);
        let frame = egui::Frame::new()
            .fill(ui.visuals().panel_fill)
            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
            .corner_radius(look::corner(ui))
            .shadow(ui.visuals().window_shadow)
            .inner_margin(16.0);
        egui::Window::new("themespace-editor")
            .title_bar(false)
            .resizable(false)
            .frame(frame)
            .default_pos(corner)
            .show(ui.ctx(), |ui| {
                ui.set_width(WIDTH);
                self.edit(ui, settings, colors);
            });
    }

    pub(super) fn edit(&mut self, ui: &mut Ui, settings: &mut Settings, colors: &Colors) {
        let Some(mut editor) = self.editor.take() else {
            return;
        };
        let (mut cancel, mut save) = (false, false);
        let changing = editor.draft.is_edit();
        ui.horizontal(|ui| {
            let title = if changing {
                "Edit theme"
            } else {
                "Create theme"
            };
            look::heading(ui, title);
            look::quiet(ui, "The app shows it as you go");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                cancel = look::icon_button(ui, icon::CLOSE, "Close", "Close").clicked();
            });
        });
        ui.add_space(6.0);
        if self.message.is_some() {
            self.say(ui);
            ui.add_space(6.0);
        }
        look::line(ui, |ui| {
            let label = ui.label("Name").id;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let name = look::field(ui, &mut editor.draft.name)
                    .id_salt("themespace-name")
                    .hint_text("Rosewood")
                    .char_limit(80)
                    .desired_width(220.0_f32.min(ui.available_width()));
                if ui.add(name).labelled_by(label).changed() {
                    self.message = None;
                }
            });
        });
        look::line(ui, |ui| {
            ui.label("Appearance");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Right to left, so last comes first.
                for (other, label) in [(Appearance::Dark, "Dark"), (Appearance::Light, "Light")] {
                    // A theme with one half has nothing to switch to.
                    if editor.draft.theme().palette(other).is_some()
                        && look::choice(ui, editor.appearance == other, label).clicked()
                    {
                        editor.appearance = other;
                    }
                }
            });
        });
        #[cfg(feature = "files")]
        self.image_box(ui, &mut editor);
        look::line(ui, |ui| {
            ui.label("Colors");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                look::switch(ui, colors, &mut editor.advanced, "Advanced");
            });
        });
        if self.popup {
            let left = ui.ctx().content_rect().bottom() - ui.cursor().top() - 80.0;
            let height = left.clamp(120.0, 420.0);
            look::scroll(ui, "themespace-colors", height, false, |ui| {
                color_rows(ui, &mut editor);
            });
        } else {
            color_rows(ui, &mut editor);
        }
        ui.add_space(8.0);
        look::actions(ui, |ui| {
            let text = if changing {
                "Save changes"
            } else {
                "Save theme"
            };
            save = ui.add(look::primary(colors, icon::CREATE, text)).clicked();
            cancel |= ui.button("Cancel").clicked();
        });
        if cancel {
            self.message = None;
            return;
        }
        if save {
            match settings.save(editor.draft.clone()) {
                Ok(id) => {
                    let name = settings.find(&id).map_or("", |t| &t.name);
                    self.message = Some(Message::Done(format!("Saved {name}.")));
                    return;
                }
                Err(error) => self.message = Some(Message::Problem(error.to_string())),
            }
        }
        self.editor = Some(editor);
    }

    /// Takes the theme's colours from a picture, chosen or dropped.
    #[cfg(feature = "files")]
    fn image_box(&mut self, ui: &mut Ui, editor: &mut Editor) {
        let mut picked = editor.image.as_ref().and_then(Waiting::take);
        if picked.is_some() {
            editor.image = None;
        }
        let over = ui.input(|i| !i.raw.hovered_files.is_empty());
        let mut frame = look::card(ui).inner_margin(12.0);
        if over {
            frame.stroke = Stroke::new(2.0, ui.visuals().hyperlink_color);
        }
        ui.add_space(2.0);
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(look::strong("From an image"));
                    look::quiet(ui, "It stays on this computer");
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if editor.image.is_some() {
                        ui.spinner();
                    }
                    let choose = look::button(icon::IMAGE, "Choose image");
                    if ui.add_enabled(editor.image.is_none(), choose).clicked() {
                        let endings = ["png", "jpg", "jpeg", "webp", "gif"];
                        let image = files::pick(ui.ctx(), "Image", &endings, files::image);
                        editor.image = Some(image);
                        self.message = None;
                    }
                });
            });
        });
        ui.add_space(2.0);
        if let Some(file) = ui.input(|i| i.raw.dropped_files.first().cloned()) {
            let bytes = file.bytes().map_err(themespace::Error);
            picked = Some(bytes.and_then(|bytes| files::image(&bytes)).map(Some));
        }
        let problem = match picked {
            Some(Ok(Some(pixels))) => editor.draft.use_image(&pixels).err(),
            Some(Err(error)) => Some(error),
            _ => return,
        };
        self.message = problem.map(|error| Message::Problem(error.to_string()));
    }
}

fn color_rows(ui: &mut Ui, editor: &mut Editor) {
    if editor.advanced {
        for group in GROUPS {
            ui.add_space(6.0);
            ui.label(look::strong(group.title));
            for shade in group.shades {
                color_row(ui, editor, shade);
            }
        }
        return;
    }
    let all = || GROUPS.iter().flat_map(|group| group.shades);
    for role in &ROLES {
        if let Some(shade) = all().find(|shade| shade.name == role.name()) {
            color_row(ui, editor, shade);
        }
    }
}

/// What the colour is for, a circle to pick it with, and its code.
fn color_row(ui: &mut Ui, editor: &mut Editor, shade: &Shade) {
    let Some(color) = editor.draft.shade(shade, editor.appearance) else {
        return;
    };
    let text = editor.hex.entry(shade.name).or_default();
    let mut chosen = None;
    look::line(ui, |ui| {
        ui.label(shade.label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let field = ui.add(
                look::field(ui, text)
                    .id_salt(("themespace-hex", shade.name))
                    .font(TextStyle::Monospace)
                    .margin(egui::Margin::symmetric(8, 5))
                    .char_limit(7)
                    .desired_width(84.0),
            );
            field.widget_info(|| {
                WidgetInfo::labeled(Kind::TextInput, true, format!("{} code", shade.label))
            });
            if field.changed() {
                chosen = text.parse().ok();
            }
            // Follow the colour in use, except while someone types.
            if !field.has_focus() && *text != color.to_string() {
                *text = color.to_string();
                ui.ctx().request_repaint();
            }
            let (rect, circle) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
            circle.widget_info(|| {
                WidgetInfo::labeled(Kind::ColorWell, true, format!("{} color", shade.label))
            });
            // A background's own colour would blend into the page.
            let edge = match circle.hovered() || circle.has_focus() {
                true => ui.visuals().text_color(),
                false => look::raised(ui, 0.3),
            };
            let edge = Stroke::new(1.0, edge);
            ui.painter()
                .circle(rect.center(), 10.0, color32(color), edge);
            let id = circle.id.with("picked");
            Popup::menu(&circle)
                .gap(8.0)
                .frame(egui::Frame::menu(ui.style()).inner_margin(12.0))
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    if let Some(picked) = picker::show(ui, id, color32(color)) {
                        let [r, g, b, _] = picked.to_array();
                        chosen = Some(Color { r, g, b });
                    }
                });
        });
    });
    if let Some(chosen) = chosen {
        editor.draft.set_shade(shade, editor.appearance, chosen);
    }
}
