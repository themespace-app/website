//! A made-up notes app's settings, with the panel as one of the pages.
//! `cargo run -p themespace-egui --features online --example demo`
use eframe::egui::{
    self, Align, Button, CentralPanel, Frame, Layout, Margin, Panel, RichText, ScrollArea, Ui, vec2,
};
use themespace_egui::{AppearancePanel, apply, themespace::Settings};

const PAGES: [&str; 4] = ["General", "Appearance", "Notifications", "About"];

struct Demo {
    settings: Settings,
    panel: AppearancePanel,
    page: &'static str,
    options: [bool; 6],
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
        Self {
            settings,
            panel: AppearancePanel::default(),
            page: "Appearance",
            options: [true, true, false, true, true, false],
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.label(title("Settings", 17.0));
        ui.add_space(12.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        for page in PAGES {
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
