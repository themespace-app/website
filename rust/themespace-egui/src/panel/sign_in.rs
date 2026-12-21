//! Codes that ThemeSpace has to open, and signing in for private ones.
use super::*;

impl AppearancePanel {
    pub(super) fn look_up(&mut self, ctx: &egui::Context, wanted: Wanted) {
        let (server, login, asked) = (self.server.clone(), self.login.clone(), wanted.clone());
        self.message = None;
        let answer = Waiting::start(ctx, move || match asked {
            Wanted::Code(code) => online::by_code(&server, &code, login.as_ref()),
            Wanted::Published(id) => Ok(match online::by_id(&server, &id)? {
                Some(found) => Opened::Theme(Box::new(found)),
                None => Opened::Nothing,
            }),
        });
        self.lookup = Some((wanted, answer));
    }

    pub(super) fn finish_lookup(&mut self, settings: &mut Settings) {
        let Some((wanted, answer)) = &self.lookup else {
            return;
        };
        let (wanted, Some(answer)) = (wanted.clone(), answer.take()) else {
            return;
        };
        self.lookup = None;
        // Someone who left the page still gets the theme they asked for.
        self.message = Some(match (answer, wanted) {
            (Ok(Opened::Theme(found)), _) => {
                let id = settings.insert_found(*found);
                settings.choose(&id);
                self.browser = None;
                added(settings, &id)
            }
            (Ok(_), Wanted::Published(_)) => {
                Message::Problem("That theme isn't public anymore.".to_owned())
            }
            (Ok(nothing), Wanted::Code(code)) => {
                let text = nothing.problem(&code).unwrap_or_default();
                if nothing == Opened::SignInEnded {
                    self.sign_out();
                }
                match self.login {
                    None if self.login_file.is_some() => Message::Locked(text, code),
                    _ => Message::Problem(text),
                }
            }
            (Err(error), _) => Message::Problem(error.to_string()),
        });
    }

    /// Another app may have signed in or out while this page wasn't open.
    pub(super) fn came_back(&mut self, ui: &Ui) {
        let now = ui.ctx().cumulative_pass_nr();
        let before = self.drawn_at.replace(now);
        if before.is_none_or(|before| before + 1 < now) {
            self.read_login();
        }
    }

    pub(super) fn read_login(&mut self) {
        let file = self.login_file.as_deref().filter(|_| self.online);
        self.login = file.and_then(|file| Login::load(file, &self.server));
    }

    /// Whose account it is.
    pub(super) fn who(&self) -> Option<String> {
        Some(match self.login.as_ref()?.name() {
            Some(name) => format!("Signed in as {name}"),
            None => "Signed in to ThemeSpace".to_owned(),
        })
    }

    pub(super) fn sign_out(&mut self) {
        self.saved = Saved::default();
        if let (Some(login), Some(file)) = (self.login.take(), self.login_file.clone()) {
            std::thread::spawn(move || login.sign_out(&file));
        }
    }

    /// Offers to sign in, or shows the code to approve.
    pub(super) fn sign_in(&mut self, ui: &mut Ui, colors: &Colors) {
        if let Some(Message::Locked(_, code)) = &self.message {
            let code = code.clone();
            let why = "If it's one of your private themes, sign in to add it.";
            self.offer(ui, colors, why, Some(code));
            return;
        }
        let Some(SigningIn { step, .. }) = &self.signing_in else {
            return;
        };
        let mut cancel = false;
        step_box(ui, |ui| match step {
            Step::Starting(_) => {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0));
                    ui.label("Getting a code from ThemeSpace…");
                    cancel = ui.button("Cancel").clicked();
                });
            }
            Step::Showing(asked, _) | Step::Asking(asked, _) => {
                ui.label(format!(
                    "Check that your browser shows this sign-in code, then approve it. If nothing opened, go to {}.",
                    asked.address()
                ));
                ui.add_space(4.0);
                ui.label(RichText::new(asked.code()).monospace().size(24.0).strong());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(look::primary(colors, icon::RIGHT, "Open browser again"))
                        .clicked()
                    {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(asked.page()));
                    }
                    // It says so for a moment, without moving anything.
                    let id = egui::Id::unique("themespace-copied-sign-in-link");
                    let now = ui.input(|i| i.time);
                    let at = ui.data(|d| d.get_temp::<f64>(id));
                    let recent = at.is_some_and(|at| now - at < 2.0);
                    let label = if recent { "Copied" } else { "Copy link" };
                    if ui.button(label).clicked() {
                        ui.ctx().copy_text(asked.page().to_owned());
                        ui.data_mut(|d| d.insert_temp(id, now));
                        ui.ctx().request_repaint_after_secs(2.0);
                    }
                    cancel = ui.button("Cancel").clicked();
                    ui.add(egui::Spinner::new().size(14.0));
                    ui.label(RichText::new("Waiting for you to approve it…").weak());
                });
            }
        });
        if cancel {
            self.signing_in = None;
        }
    }

    /// `code` is what to open afterwards.
    fn offer(&mut self, ui: &mut Ui, colors: &Colors, why: &str, code: Option<String>) {
        step_box(ui, |ui| {
            look::line(ui, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let sign_in = look::primary(colors, icon::RIGHT, "Sign in");
                    if ui.add(sign_in).clicked() {
                        let server = self.server.clone();
                        let step = Waiting::start(ui.ctx(), move || SignIn::start(&server));
                        let step = Step::Starting(step);
                        self.signing_in = Some(SigningIn { code, step });
                        self.message = None;
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(egui::Label::new(why).wrap());
                    });
                });
            });
        });
    }

    /// On the panel itself, so nobody has to look for it.
    pub(super) fn account_card(&mut self, ui: &mut Ui, colors: &Colors) {
        if self.login_file.is_none() {
            return;
        }
        if self.is_signing_in() {
            self.sign_in(ui, colors);
        } else if let Some(who) = self.who() {
            step_box(ui, |ui| {
                look::line(ui, |ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Sign out").on_hover_text(SIGN_OUT_HINT).clicked() {
                            self.sign_out();
                        }
                        if ui.button("Your themes").clicked() {
                            self.open_browser();
                            if let Some(browser) = &mut self.browser {
                                browser.tab = Tab::Mine;
                            }
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(egui::Label::new(who).truncate());
                        });
                    });
                });
            });
        } else {
            let why = "Sign in to use your ThemeSpace themes here.";
            self.offer(ui, colors, why, None);
        }
        ui.add_space(8.0);
    }

    /// Over the person's own themes: whose account it is, or a way to say.
    pub(super) fn own_account(&mut self, ui: &mut Ui, colors: &Colors) {
        if self.is_signing_in() {
            self.sign_in(ui, colors);
        } else if self.login.is_none() && self.login_file.is_some() {
            let why = "Sign in to see your ThemeSpace themes.";
            self.offer(ui, colors, why, None);
        }
        self.load_saved(ui);
    }

    /// Asks for the account's themes once, and takes them in.
    fn load_saved(&mut self, ui: &Ui) {
        let Some(login) = &self.login else {
            return;
        };
        if let Some(answer) = self.saved.waiting.as_ref().and_then(Waiting::take) {
            self.saved.waiting = None;
            match answer {
                Ok(Some(found)) => self.saved.found = Some(found),
                Ok(None) => {
                    self.sign_out();
                    let ended = "Your ThemeSpace sign-in ended.".to_owned();
                    self.message = Some(Message::Problem(ended));
                }
                Err(error) => self.saved.problem = Some(error.to_string()),
            }
        } else if self.saved.found.is_none()
            && self.saved.problem.is_none()
            && self.saved.waiting.is_none()
        {
            let login = login.clone();
            let saved = Waiting::start(ui.ctx(), move || online::saved(&login));
            self.saved.waiting = Some(saved);
        }
    }

    /// Takes in what happened to a sign-in, and asks again when it's time.
    pub(super) fn finish_sign_in(&mut self, ui: &Ui) {
        let Some(SigningIn { code, step }) = self.signing_in.take() else {
            return;
        };
        let now = ui.input(|i| i.time);
        let later = |asked: SignIn| {
            let next = now + asked.wait().as_secs_f64();
            ui.ctx().request_repaint_after(asked.wait());
            Step::Showing(asked, next)
        };
        let stopped = |error: themespace::Error| Some(Message::Problem(error.to_string()));
        let step = match step {
            Step::Starting(answer) => match answer.take() {
                None => Step::Starting(answer),
                Some(Ok(asked)) => {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(asked.page()));
                    later(asked)
                }
                Some(Err(error)) => return self.message = stopped(error),
            },
            Step::Showing(asked, next) => match &self.login_file {
                Some(file) if now >= next => {
                    let (file, again) = (file.clone(), asked.clone());
                    Step::Asking(
                        asked,
                        Waiting::start(ui.ctx(), move || Ok(again.ask(&file))),
                    )
                }
                _ => {
                    let left = std::time::Duration::from_secs_f64((next - now).max(0.0));
                    ui.ctx().request_repaint_after(left);
                    Step::Showing(asked, next)
                }
            },
            Step::Asking(asked, answer) => match answer.take() {
                None => Step::Asking(asked, answer),
                Some(Ok(Asked::NotYet(asked))) => later(asked),
                Some(Ok(Asked::Approved(login))) => {
                    self.login = Some(login);
                    self.saved = Saved::default();
                    if let Some(code) = code {
                        self.look_up(ui.ctx(), Wanted::Code(code));
                    }
                    return;
                }
                Some(Ok(Asked::Stopped(error)) | Err(error)) => {
                    return self.message = stopped(error);
                }
            },
        };
        self.signing_in = Some(SigningIn { code, step });
    }
}

/// Sets signing in apart from what's around it.
fn step_box(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ui.add_space(4.0);
    look::card(ui).inner_margin(12.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui);
    });
}
