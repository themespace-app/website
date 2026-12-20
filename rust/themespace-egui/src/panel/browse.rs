//! "Add a theme": every theme, and a way to bring one in.
use super::*;

impl AppearancePanel {
    pub(super) fn open_browser(&mut self) {
        #[cfg(feature = "online")]
        {
            // Another app may have signed in or out since.
            let file = self.login_file.as_deref().filter(|_| self.online);
            self.login = file.and_then(|file| Login::load(file, &self.server));
            self.saved = Saved::default();
        }
        self.message = None;
        self.browser = Some(Browser {
            shown: PAGE,
            // Everything else is on the first page already.
            import: (!self.has_more()).then(Import::default),
            ..Browser::default()
        });
    }

    pub(super) fn close_browser(&mut self) {
        self.browser = None;
        self.message = None;
        #[cfg(feature = "online")]
        {
            self.signing_in = None;
        }
    }

    pub(super) fn browser_window(&mut self, ui: &Ui, settings: &mut Settings, colors: &Colors) {
        if self.browser.is_none() {
            return;
        }
        let importing = self.browser.as_ref().is_some_and(|b| b.import.is_some());
        let screen = ui.ctx().content_rect().size();
        let size = (screen - vec2(40.0, 48.0)).min(vec2(780.0, 680.0));
        let frame = egui::Frame::new()
            .fill(ui.visuals().panel_fill)
            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
            .corner_radius(look::corner(ui))
            .shadow(ui.visuals().window_shadow)
            .inner_margin(egui::Margin {
                // The themes run on to the window's edge.
                bottom: if importing { 22 } else { 1 },
                ..egui::Margin::same(22)
            });
        let shade = egui::Color32::from_black_alpha(130);
        let window = egui::Modal::new(egui::Id::unique("themespace-add"))
            .frame(frame)
            .backdrop_color(shade)
            .show(ui.ctx(), |ui| {
                ui.set_width(size.x - 44.0);
                self.browse(
                    ui,
                    settings,
                    colors,
                    Some(size.y - if importing { 44.0 } else { 23.0 }),
                );
            });
        if window.should_close() {
            self.close_browser();
        }
    }

    /// `height` is how tall it may be in a window of its own.
    pub(super) fn browse(
        &mut self,
        ui: &mut Ui,
        settings: &mut Settings,
        colors: &Colors,
        height: Option<f32>,
    ) {
        let Some(mut browser) = self.browser.take() else {
            return;
        };
        let top = ui.cursor().top();
        let mut close = false;
        ui.horizontal(|ui| {
            let importing = browser.import.is_some();
            if (importing && self.has_more()) || height.is_none() {
                let back = look::icon_button(ui, icon::BACK, "Back", "Back");
                if back.clicked() {
                    close = !importing || !self.has_more();
                    browser.import = None;
                    self.message = None;
                    #[cfg(feature = "online")]
                    {
                        self.signing_in = None;
                    }
                }
            }
            let title = match importing {
                true => "Import a theme",
                false => "Add a theme",
            };
            let size = TextStyle::Body.resolve(ui.style()).size * 1.3;
            ui.label(look::strong(title).size(size));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if height.is_some() {
                    close |= look::icon_button(ui, icon::CLOSE, "Close", "Close").clicked();
                }
                #[cfg(feature = "online")]
                self.account(ui);
            });
        });
        ui.add_space(8.0);
        if close {
            return self.close_browser();
        }
        let left = |ui: &Ui| height.map(|h| (h - (ui.cursor().top() - top)).max(120.0));
        self.browser = Some(browser);
        let Some(browser) = &mut self.browser else {
            return;
        };
        if let Some(import) = browser.import.take() {
            return self.import(ui, settings, colors, import, left(ui));
        }
        let mut browser = std::mem::take(browser);
        look::line(ui, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let import = look::button(icon::IMPORT, "Import").min_size(vec2(0.0, look::LINE));
                if ui.add(import).clicked() {
                    browser.import = Some(Import::default());
                    self.message = None;
                }
                let glass = egui::Atom::paint(vec2(16.0, 16.0), |ui: &Ui, args| {
                    let color = ui.visuals().weak_text_color();
                    icon::paint(ui.painter(), args.rect.center(), 15.0, icon::SEARCH, color);
                });
                let width = ui.available_width();
                let search = ui.add(
                    look::field(ui, &mut browser.query)
                        .id_salt("themespace-search")
                        .prefix(glass)
                        .hint_text("Search names and authors")
                        .desired_width(width),
                );
                search
                    .widget_info(|| WidgetInfo::labeled(Kind::SearchInput, true, "Search themes"));
                if !std::mem::replace(&mut browser.focused, true) {
                    search.request_focus();
                }
                if search.changed() {
                    browser.shown = PAGE;
                    #[cfg(feature = "online")]
                    {
                        self.explore.typed_at = ui.input(|i| i.time);
                    }
                }
            });
        });
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for tab in Tab::EVERY {
                if tab == Tab::Explore && !self.is_online() {
                    continue;
                }
                let label = match tab {
                    // Without accounts there's nobody for it to be "mine" to.
                    Tab::Mine if !self.is_online() => "Added",
                    tab => tab.label(),
                };
                if look::choice(ui, browser.tab == tab, label).clicked() {
                    browser.tab = tab;
                    browser.shown = PAGE;
                    self.message = None;
                }
            }
        });
        self.say(ui);
        ui.add_space(4.0);
        #[cfg(feature = "online")]
        match browser.tab {
            Tab::Explore if self.online => self.load_explore(ui, &browser.query),
            Tab::Mine if self.online => self.own_account(ui, colors),
            _ => {}
        }
        let list = self.list(settings, browser.tab, &browser.query);
        let id = ("themespace-list", browser.tab);
        let mut cards = |this: &mut Self, ui: &mut Ui| {
            let shown = &list[..browser.shown.min(list.len())];
            let picked = this.grid(ui, settings, shown, true);
            if list.is_empty() {
                this.nothing(ui, browser.tab, &browser.query);
            } else if browser.tab == Tab::Mine {
                this.missing(ui);
            }
            let query = browser.query.trim();
            if browser.tab == Tab::All && !query.is_empty() && this.is_online() {
                ui.add_space(8.0);
                let search = format!("Search ThemeSpace for “{query}”");
                ui.vertical_centered(|ui| {
                    if ui.add(look::button(icon::SEARCH, &search)).clicked() {
                        browser.tab = Tab::Explore;
                    }
                });
            }
            if list.len() > browser.shown {
                ui.add_space(4.0);
                let more = format!("Show more ({} left)", list.len() - browser.shown);
                if ui.button(more).clicked() {
                    browser.shown += PAGE * 2;
                }
            }
            if height.is_some() {
                ui.add_space(22.0);
            }
            picked
        };
        let picked = match left(ui) {
            Some(height) => look::scroll(ui, id, height, true, |ui| cards(self, ui)),
            None => cards(self, ui),
        };
        self.browser = Some(browser);
        if let Some((i, act)) = picked {
            self.act(ui, settings, &list[i], act);
        }
    }

    #[cfg(feature = "online")]
    fn account(&mut self, ui: &mut Ui) {
        let Some(login) = &self.login else {
            return;
        };
        let who = match login.name() {
            Some(name) => format!("Signed in as {name}"),
            None => "Signed in to ThemeSpace".to_owned(),
        };
        let out = ui.button("Sign out").on_hover_text(SIGN_OUT_HINT);
        ui.add(egui::Label::new(RichText::new(who).weak()).truncate());
        if out.clicked() {
            self.sign_out();
        }
    }

    /// The themes of a tab.
    fn list(&self, settings: &Settings, tab: Tab, query: &str) -> Vec<Entry> {
        let here = settings.search(tab, query).into_iter();
        let list = here.map(|theme| Entry::here(settings, theme));
        #[cfg(feature = "online")]
        if self.online {
            let there: &[Found] = match tab {
                Tab::All => &[],
                Tab::Mine => self.saved.found.as_deref().unwrap_or_default(),
                Tab::Explore => &self.explore.found,
            };
            // Results of the search before this one are still here at first.
            let there = there.iter().filter(|found| found.theme.matches(query));
            let kept = |found: &&Found| {
                tab == Tab::Mine
                    && settings
                        .added()
                        .iter()
                        .any(|a| a.code.as_ref() == Some(&found.code))
            };
            return list
                .chain(there.filter(|f| !kept(f)).map(Entry::from))
                .collect();
        }
        list.collect()
    }

    /// Says that the account's themes aren't in the list yet, or why.
    fn missing(&mut self, ui: &mut Ui) {
        #[cfg(feature = "online")]
        if let Some(problem) = self.saved.problem.clone() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(problem).weak());
                if ui.button("Try again").clicked() {
                    self.saved.problem = None;
                }
            });
        } else if self.saved.waiting.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Loading your ThemeSpace themes…").weak());
            });
        }
        let _ = ui;
    }

    /// Why there are no cards.
    fn nothing(&mut self, ui: &mut Ui, tab: Tab, query: &str) {
        ui.add_space(24.0);
        #[cfg(feature = "online")]
        if tab == Tab::Mine && (self.saved.problem.is_some() || self.saved.waiting.is_some()) {
            return self.missing(ui);
        }
        #[cfg(feature = "online")]
        if tab == Tab::Explore {
            if let Some(problem) = self.explore.problem.clone() {
                ui.vertical_centered(|ui| {
                    ui.label(problem);
                    if ui.button("Try again").clicked() {
                        self.explore.problem = None;
                        self.explore.loaded = None;
                    }
                });
                return;
            }
            if self.explore.loaded.as_deref() != Some(query.trim()) {
                ui.vertical_centered(|ui| {
                    ui.spinner();
                    ui.label("Loading themes from ThemeSpace…");
                });
                return;
            }
        }
        let (title, hint) = match tab {
            _ if !query.trim().is_empty() => ("No themes found", "Try another name or author."),
            Tab::Mine if !self.is_online() => (
                "Nothing added yet",
                "Import a theme, or close this and create one.",
            ),
            Tab::Mine => (
                "No themes of your own yet",
                "Import one, or close this and create one.",
            ),
            _ => (
                "Nothing published yet",
                "Publish the first on themespace.app.",
            ),
        };
        ui.vertical_centered(|ui| {
            ui.label(look::strong(title));
            ui.label(RichText::new(hint).weak());
        });
    }

    /// Starts a search once typing rests, and takes in the answer.
    #[cfg(feature = "online")]
    fn load_explore(&mut self, ui: &Ui, query: &str) {
        let query = query.trim();
        if let Some((asked, waiting)) = &self.explore.waiting
            && let Some(answer) = waiting.take()
        {
            let asked = asked.clone();
            self.explore.waiting = None;
            match answer {
                Ok(found) => {
                    self.explore.found = found;
                    self.explore.problem = None;
                }
                Err(error) => {
                    self.explore.found.clear();
                    self.explore.problem = Some(error.to_string());
                }
            }
            self.explore.loaded = Some(asked);
        }
        if self.explore.loaded.as_deref() == Some(query) || self.explore.waiting.is_some() {
            return;
        }
        let rested = ui.input(|i| i.time) - self.explore.typed_at;
        if self.explore.loaded.is_some() && rested < REST {
            let rest = std::time::Duration::from_secs_f64(REST - rested);
            ui.ctx().request_repaint_after(rest);
            return;
        }
        self.explore.problem = None;
        let (server, asked) = (self.server.clone(), query.to_owned());
        let wanted = asked.clone();
        let waiting = Waiting::start(ui.ctx(), move || online::explore(&server, &wanted));
        self.explore.waiting = Some((asked, waiting));
    }
}
