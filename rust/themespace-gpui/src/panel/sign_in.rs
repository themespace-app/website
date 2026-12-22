//! Codes and links that ThemeSpace has to open, and signing in for private ones.
use std::time::Duration;

use themespace::online::{Asked, Opened, Stopped};

use super::*;

/// What was pasted that only ThemeSpace can open.
#[derive(Clone)]
pub(super) enum Wanted {
    Code(String),
    /// The ID in a link to a published theme.
    Published(String),
}

impl AppearancePanel {
    pub(super) fn look_up(&mut self, wanted: Wanted, cx: &mut Context<Self>) {
        let (server, login, asked) = (self.server.clone(), self.login.clone(), wanted.clone());
        let answer = cx.background_executor().spawn(async move {
            match asked {
                Wanted::Code(code) => online::by_code(&server, &code, login.as_ref()),
                Wanted::Published(id) => Ok(match online::by_id(&server, &id)? {
                    Some(found) => Opened::Theme(Box::new(found)),
                    None => Opened::Nothing,
                }),
            }
        });
        self.message = None;
        self.lookup = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // The panel may be gone by now.
            let _ = this.update(cx, |this, cx| {
                this.lookup = None;
                // Someone who closed the window still gets the theme they asked for.
                let message = match (answer, wanted) {
                    (Ok(Opened::Theme(found)), _) => {
                        let added = Added {
                            theme: found.theme,
                            code: Some(found.code),
                            private: found.private,
                        };
                        return this.show_found(added, cx);
                    }
                    (Ok(_), Wanted::Published(_)) => {
                        Message::Problem("That theme isn't public anymore.".into())
                    }
                    (Ok(nothing), Wanted::Code(code)) => {
                        let text = nothing.problem(&code).unwrap_or_default().into();
                        if nothing == Opened::SignInEnded {
                            this.sign_out(cx);
                        }
                        match this.login {
                            None if this.login_file.is_some() => Message::Locked(text, code),
                            _ => Message::Problem(text),
                        }
                    }
                    (Err(error), _) => Message::Problem(error.to_string().into()),
                };
                this.message = Some(message);
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// Reads the sign-in again when it may have changed.
    pub(super) fn read_login(&mut self) {
        let now = (self.login_file.clone(), self.server.clone());
        if self.login_read.as_ref() == Some(&now) {
            return;
        }
        let file = self.login_file.as_deref().filter(|_| self.online);
        self.login = file.and_then(|file| Login::load(file, &self.server));
        self.login_read = Some(now);
    }

    /// Whose account it is.
    pub(super) fn who(&self) -> Option<String> {
        Some(match self.login.as_ref()?.name() {
            Some(name) => format!("Signed in as {name}"),
            None => "Signed in to ThemeSpace".to_owned(),
        })
    }

    pub(super) fn sign_out(&mut self, cx: &mut Context<Self>) {
        self.saved = Saved::default();
        if let (Some(login), Some(file)) = (self.login.take(), self.login_file.clone()) {
            let forget = async move { login.sign_out(&file) };
            cx.background_executor().spawn(forget).detach();
        }
        cx.notify();
    }

    /// Over "Add a theme": whose account it is, and a way out.
    pub(super) fn account_line(&self, cx: &mut Context<Self>) -> Option<Div> {
        let who = SharedString::from(self.who().filter(|_| self.has_account())?);
        Some(
            h_flex()
                .min_w_0()
                .gap_2()
                .child(
                    div()
                        .id("themespace-who")
                        .role(Kind::Status)
                        .aria_label(who.clone())
                        .min_w_0()
                        .truncate()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(who)
                        .test_support(),
                )
                .child(
                    Button::new("themespace-sign-out")
                        .label("Sign out")
                        .outline()
                        .small()
                        .on_click(cx.listener(|this, _, _, cx| this.sign_out(cx))),
                ),
        )
    }

    /// Asks for a code to approve, opens the browser at it, and once it's approved
    /// opens `code`, the private theme someone wanted.
    pub(super) fn start_sign_in(&mut self, code: Option<String>, cx: &mut Context<Self>) {
        let Some(file) = self.login_file.clone() else {
            return;
        };
        let (server, app) = (self.server.clone(), self.app_name.clone());
        let task = cx.spawn(async move |this, cx| {
            let work = cx.background_executor().clone();
            let start = work.spawn(async move { SignIn::start(&server, &app) });
            let mut answer = match start.await {
                Ok(asked) => Asked::NotYet(asked),
                Err(error) => Asked::Stopped(Stopped::Failed, error),
            };
            let mut opened = false;
            while let Asked::NotYet(asked) = answer {
                let shown = asked.clone();
                let showing = this.update(cx, |this, cx| {
                    if !opened {
                        cx.open_url(shown.page());
                    }
                    if let Some(signing_in) = &mut this.signing_in {
                        signing_in.shown = Some(shown);
                    }
                    cx.notify();
                });
                if showing.is_err() {
                    return;
                }
                opened = true;
                work.timer(asked.wait()).await;
                let file = file.clone();
                answer = work.spawn(async move { asked.ask(&file) }).await;
            }
            let _ = this.update(cx, |this, cx| {
                match answer {
                    Asked::Approved(login) => {
                        this.login = Some(login);
                        this.saved = Saved::default();
                        if let Some(code) = code {
                            this.look_up(Wanted::Code(code), cx);
                        }
                    }
                    Asked::Stopped(_, error) => {
                        this.message = Some(Message::Problem(error.to_string().into()));
                    }
                    Asked::NotYet(_) => {}
                }
                cx.notify();
                // Last, because it drops this task.
                this.signing_in = None;
            });
        });
        self.message = None;
        self.signing_in = Some(SigningIn {
            shown: None,
            copied: None,
            _task: task,
        });
        cx.notify();
    }

    /// Offers to sign in for a private code, or shows the code to approve.
    pub(super) fn signing_in_box(&self, cx: &mut Context<Self>) -> Option<Div> {
        if let Some(Message::Locked(_, code)) = &self.message {
            let why = "If it's one of your private themes, sign in to add it.";
            return Some(self.offer(why, Some(code.clone()), cx));
        }
        let signing_in = self.signing_in.as_ref()?;
        let cancel = Button::new("themespace-cancel-sign-in")
            .label("Cancel")
            .outline()
            .small()
            .on_click(cx.listener(|this, _, _, cx| {
                this.signing_in = None;
                cx.notify();
            }));
        let Some(asked) = &signing_in.shown else {
            return Some(
                step_box(cx).child(
                    h_flex()
                        .gap_2()
                        .child(spinner())
                        .child(quiet("", cx).flex_1().child(status(
                            "themespace-getting",
                            "Getting a code from ThemeSpace…",
                        )))
                        .child(cancel),
                ),
            );
        };
        let (code, page) = (asked.code(), asked.page().to_owned());
        let copied = signing_in.copied.is_some();
        let link = page.clone();
        Some(
            step_box(cx)
                .child(
                    h_flex()
                        .gap_2()
                        .child(spinner())
                        .child(quiet("Approve this code in your browser to sign in", cx)),
                )
                // The code first and biggest, to check against the browser's.
                .child(
                    h_flex()
                        .min_h(px(44.))
                        .gap_2()
                        .child(
                            div()
                                .id("themespace-sign-in-code")
                                .role(Kind::Status)
                                .aria_label(code.clone())
                                .flex_1()
                                .font_family(cx.theme().mono_font_family.clone())
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(28.))
                                .child(code)
                                .test_support(),
                        )
                        .child(
                            Button::new("themespace-open-page")
                                .icon(icon::right())
                                .label("Open browser")
                                .primary()
                                .small()
                                .on_click(move |_, _, cx| cx.open_url(&page)),
                        )
                        .child(
                            Button::new("themespace-copy-link")
                                .label(if copied { "Copied" } else { "Copy link" })
                                .outline()
                                .small()
                                .min_w(px(84.))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    copy(link.clone(), cx);
                                    this.show_copied(cx);
                                })),
                        )
                        .child(cancel),
                ),
        )
    }

    /// "Copy link" says so for a moment, without moving anything.
    fn show_copied(&mut self, cx: &mut Context<Self>) {
        let Some(signing_in) = &mut self.signing_in else {
            return;
        };
        signing_in.copied = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = this.update(cx, |this, cx| {
                if let Some(signing_in) = &mut this.signing_in {
                    signing_in.copied = None;
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// `code` is what to open afterwards.
    fn offer(&self, why: &'static str, code: Option<String>, cx: &mut Context<Self>) -> Div {
        step_box(cx).child(
            h_flex()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .child(status("themespace-why", why)),
                )
                .child(
                    Button::new("themespace-sign-in")
                        .icon(icon::right())
                        .label("Sign in")
                        .primary()
                        .small()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.start_sign_in(code.clone(), cx);
                        })),
                ),
        )
    }

    /// Over the person's own themes: a way to sign in, and their themes once they have.
    pub(super) fn own_account(&mut self, cx: &mut Context<Self>) -> Option<Div> {
        self.load_saved(cx);
        if self.is_signing_in() {
            return self.signing_in_box(cx);
        }
        if self.login.is_none() && self.login_file.is_some() {
            let why = "Sign in to see your ThemeSpace themes.";
            return Some(self.offer(why, None, cx));
        }
        None
    }

    /// Asks for the account's themes once.
    fn load_saved(&mut self, cx: &mut Context<Self>) {
        let Some(login) = self.login.clone() else {
            return;
        };
        if self.saved.found.is_some() || self.saved.problem.is_some() || self.saved.task.is_some() {
            return;
        }
        let asked = cx
            .background_executor()
            .spawn(async move { online::saved(&login) });
        self.saved.task = Some(cx.spawn(async move |this, cx| {
            let answer = asked.await;
            let _ = this.update(cx, |this, cx| {
                this.saved.task = None;
                match answer {
                    Ok(Some(found)) => this.saved.found = Some(found),
                    Ok(None) => {
                        this.sign_out(cx);
                        this.problem("Your ThemeSpace sign-in ended.", cx);
                    }
                    Err(error) => this.saved.problem = Some(error.to_string().into()),
                }
                cx.notify();
            });
        }));
    }
}

/// Sets signing in apart from what's around it.
fn step_box(cx: &App) -> Div {
    card(cx).gap_2().px_4().py_3()
}
