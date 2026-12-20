//! Codes that ThemeSpace has to open, and signing in for private ones.
use super::*;

impl AppearancePanel {
    pub(super) fn look_up(&mut self, ctx: &egui::Context, code: String) {
        let (server, login, asked) = (self.server.clone(), self.login.clone(), code.clone());
        self.message = None;
        let answer = Waiting::start(ctx, move || {
            online::by_code(&server, &asked, login.as_ref())
        });
        self.lookup = Some((code, answer));
    }

    pub(super) fn finish_lookup(&mut self, settings: &mut Settings) {
        let Some((code, answer)) = &self.lookup else {
            return;
        };
        let (code, Some(answer)) = (code.clone(), answer.take()) else {
            return;
        };
        self.lookup = None;
        // Someone who left the page still gets the theme they asked for.
        self.message = Some(match answer {
            Ok(Opened::Theme(found)) => {
                let id = settings.add(found.theme, Some(found.code));
                self.browser = None;
                added(settings, &id)
            }
            Ok(nothing) => {
                let text = nothing.problem(&code).unwrap_or_default();
                if nothing == Opened::SignInEnded {
                    self.sign_out();
                }
                match self.login {
                    None if self.login_file.is_some() => Message::Locked(text, code),
                    _ => Message::Problem(text),
                }
            }
            Err(error) => Message::Problem(error.to_string()),
        });
    }

    pub(super) fn sign_out(&mut self) {
        if let (Some(login), Some(file)) = (self.login.take(), self.login_file.clone()) {
            std::thread::spawn(move || login.sign_out(&file));
        }
    }

    /// Offers to sign in, or shows the code to approve.
    pub(super) fn sign_in(&mut self, ui: &mut Ui, colors: &Colors) {
        if let Some(Message::Locked(_, code)) = &self.message {
            let code = code.clone();
            step_box(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("If it's one of your private themes, sign in to add it.");
                    if ui
                        .add(look::primary(colors, icon::RIGHT, "Sign in"))
                        .clicked()
                    {
                        let server = self.server.clone();
                        let step = Waiting::start(ui.ctx(), move || SignIn::start(&server));
                        let step = Step::Starting(step);
                        self.signing_in = Some(SigningIn { code, step });
                        self.message = None;
                    }
                });
            });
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
                    return self.look_up(ui.ctx(), code);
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
