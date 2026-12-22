//! A made-up notes app, with the panel as one of its settings pages.
//! `cargo run -p themespace-egui --features online --example demo`
//!
//! `THEMESPACE_SERVER=http://localhost:5173` uses a ThemeSpace of your own, and keeps
//! that sign-in apart from your real one.
use eframe::egui::{
    self, Align, Button, CentralPanel, Frame, Layout, Margin, Panel, RichText, ScrollArea,
    TextEdit, Ui, vec2,
};
use themespace_egui::{AppearancePanel, apply, themespace::Settings};

const NOTES: [(&str, &str); 4] = [
    (
        "Trip to Lisbon",
        "Book the train, and ask Ada about the flat.",
    ),
    ("Reading list", "Three chapters left before Friday."),
    ("Garden", "Tomatoes want more light than the herbs do."),
    ("Standup", "The import is done. Search is next."),
];
const PAGES: [&str; 4] = ["General", "Appearance", "Notifications", "About"];

struct Demo {
    settings: Settings,
    panel: AppearancePanel,
    page: &'static str,
    options: [bool; 6],
    note: usize,
    text: String,
}

impl Demo {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings: Settings = cc
            .storage
            .and_then(|s| serde_json::from_str(&s.get_string("appearance")?).ok())
            .unwrap_or_default();
        // egui's own font has no bold. This one has weights, which the panel uses.
        let mut fonts = egui::FontDefinitions::default();
        let inter = egui::FontData::from_static(include_bytes!("fonts/Inter.ttf"));
        fonts.font_data.insert("Inter".to_owned(), inter.into());
        let first = fonts.families.entry(egui::FontFamily::Proportional);
        first.or_default().insert(0, "Inter".to_owned());
        cc.egui_ctx.set_fonts(fonts);
        apply(&cc.egui_ctx, &settings);
        let mut panel = AppearancePanel::default();
        panel.app_name = "Notes for egui".to_owned();
        if let Ok(server) = std::env::var("THEMESPACE_SERVER") {
            panel.server = server;
            let file = std::env::temp_dir().join("themespace-demo-sign-in.json");
            panel.login_file = Some(file);
        }
        Self {
            settings,
            panel,
            page: "Appearance",
            options: [true, true, false, true, true, false],
            note: 0,
            text: "Train leaves at 9:40, platform 4.\n\nAda has the keys.".to_owned(),
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.label(title("Notes", 17.0));
        ui.add_space(12.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        for page in ["All notes"].into_iter().chain(PAGES) {
            if page == PAGES[0] {
                ui.add_space(14.0);
                ui.label(RichText::new("Settings").weak());
                ui.add_space(2.0);
            }
            let item = Button::selectable(self.page == page, page)
                .min_size(vec2(ui.available_width(), 32.0))
                .right_text("");
            if ui.add(item).clicked() {
                self.page = page;
            }
        }
    }

    fn page(&mut self, ui: &mut Ui) {
        ui.label(title(self.page, 22.0));
        ui.add_space(20.0);
        let [open, spelling, updates, reminders, mentions, sounds] = &mut self.options;
        match self.page {
            // This is all the panel needs. eframe calls `save` below by itself,
            // so whether something changed isn't needed.
            "Appearance" => {
                self.panel.show(ui, &mut self.settings);
            }
            "All notes" => self.notes(ui),
            "General" => {
                row(ui, "Open at login", "Start Notes with the computer.", open);
                row(
                    ui,
                    "Check spelling",
                    "Underline mistakes as you type.",
                    spelling,
                );
                row(
                    ui,
                    "Early updates",
                    "Get new versions before others.",
                    updates,
                );
            }
            "Notifications" => {
                row(ui, "Reminders", "When a note is due.", reminders);
                row(
                    ui,
                    "Mentions",
                    "When someone names you in a note.",
                    mentions,
                );
                row(ui, "Sounds", "Play one with each notification.", sounds);
            }
            _ => {
                ui.label("Notes 1.0, an example app. Only Appearance does something.");
            }
        }
    }

    /// The app itself, for seeing a theme where it's used.
    fn notes(&mut self, ui: &mut Ui) {
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        for (i, (name, about)) in NOTES.iter().enumerate() {
            let fill = match self.note == i {
                true => ui.visuals().selection.bg_fill,
                false => ui.visuals().faint_bg_color,
            };
            let card = Frame::new()
                .fill(fill)
                .stroke(line)
                .corner_radius(ui.visuals().widgets.inactive.corner_radius)
                .inner_margin(14.0);
            let card = card.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(RichText::new(*name).strong()).selectable(false));
                ui.add(egui::Label::new(RichText::new(*about).weak()).selectable(false));
            });
            if card.response.interact(egui::Sense::click()).clicked() {
                self.note = i;
            }
        }
        ui.add_space(12.0);
        ui.label(title(NOTES[self.note].0, 16.0));
        ui.add(
            TextEdit::multiline(&mut self.text)
                .desired_width(f32::INFINITY)
                .margin(12.0),
        );
        ui.horizontal(|ui| {
            let _ = ui.button("Share");
            let _ = ui.button("Delete");
            ui.hyperlink_to("Open in browser", "https://example.com");
            ui.colored_label(ui.visuals().warn_fg_color, "Not synced yet");
        });
    }
}

fn title(text: &str, size: f32) -> RichText {
    RichText::new(text)
        .size(size)
        .strong()
        .variation(b"wght", 600.0)
}

fn row(ui: &mut Ui, name: &str, about: &str, on: &mut bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(name);
            ui.label(RichText::new(about).weak());
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.checkbox(on, "");
        });
    });
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let side = ui.visuals().faint_bg_color;
        Panel::left("pages")
            .resizable(false)
            .exact_size(210.0)
            .frame(Frame::new().fill(side).inner_margin(Margin::same(14)))
            .show(ui, |ui| self.sidebar(ui));
        let back = ui.visuals().panel_fill;
        CentralPanel::default()
            .frame(Frame::new().fill(back))
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .auto_shrink(false)
                    .id_salt(self.page)
                    .show(ui, |ui| {
                        // A column in the middle, as settings usually have.
                        let width = (ui.available_width() - 56.0).min(720.0);
                        let side = (ui.available_width() - width) / 2.0;
                        ui.add_space(28.0);
                        ui.horizontal_top(|ui| {
                            ui.add_space(side);
                            ui.vertical(|ui| {
                                ui.set_width(width);
                                self.page(ui);
                            });
                        });
                        ui.add_space(28.0);
                    });
            });
        // The editor stays over every page while someone makes a theme.
        self.panel.show_editor(ui, &mut self.settings);
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("appearance", serde_json::to_string(&self.settings).unwrap());
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "ThemeSpace demo",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 780.0]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Demo::new(cc)))),
    )
}
