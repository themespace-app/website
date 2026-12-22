//! The round button beside "Add theme": the ThemeSpace account, and every theme
//! made or added here in one file.
use std::path::PathBuf;

use gpui_kit::{
    Anchor,
    component::{
        button::ButtonRounded,
        menu::{DropdownMenu as _, PopupMenuItem},
    },
};

use super::*;

/// As tall as the buttons beside it.
const SIDE: f32 = 28.;

/// What someone chose in its menu.
#[derive(Clone, Copy)]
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
    pub(super) fn has_account(&self) -> bool {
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

    pub(super) fn account_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let signed_in = self.signed_in();
        let account = self.has_account();
        let (name, hint) = match (&signed_in, account) {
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
        let button = Button::new("themespace-account")
            .accessibility_label(name)
            .tooltip(hint)
            .rounded(ButtonRounded::Size(px(SIDE)))
            .size(px(SIDE))
            .small();
        let button = match &signed_in {
            Some(name) => {
                let first = name.as_deref().and_then(|n| n.chars().next());
                let button = button.primary();
                match first {
                    Some(first) => button.child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(first.to_uppercase().to_string()),
                    ),
                    None => button.icon(icon::user()),
                }
            }
            // Dressed as the buttons beside it.
            None if account => button.outline().icon(icon::user()),
            None => button.outline().icon(icon::more()),
        };
        #[cfg(feature = "online")]
        let who = self.who();
        let signing_in = self.is_signing_in();
        let any = !settings(cx).added().is_empty();
        let panel = cx.weak_entity();
        button.dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            let item = |label: &'static str, choice: Choice| {
                let panel = panel.clone();
                PopupMenuItem::new(label).on_click(move |_, window, cx| {
                    let _ = panel.update(cx, |this, cx| this.choose(choice, window, cx));
                })
            };
            let mut menu = menu.min_w(px(210.));
            #[cfg(feature = "online")]
            if account {
                menu = match &who {
                    Some(who) => menu
                        .label(who.clone())
                        .item(item("Themes in your account", Choice::Mine)),
                    None => menu
                        .item(item("Sign in to ThemeSpace", Choice::SignIn).disabled(signing_in)),
                };
                menu = menu.separator();
            }
            let _ = signing_in;
            menu = menu
                .item(item("Export your themes", Choice::Export).disabled(!any))
                .item(item("Import themes", Choice::Import));
            // Last, away from the rest.
            #[cfg(feature = "online")]
            if account && who.is_some() {
                menu = menu.separator().item(item("Sign out", Choice::SignOut));
            }
            menu
        })
    }

    fn choose(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        match choice {
            #[cfg(feature = "online")]
            Choice::SignIn => self.start_sign_in(None, cx),
            #[cfg(feature = "online")]
            Choice::Mine => {
                self.open_browser(window, cx);
                if let Some(browser) = &mut self.browser {
                    browser.tab = Tab::Mine;
                }
            }
            #[cfg(feature = "online")]
            Choice::SignOut => self.sign_out(cx),
            Choice::Export => self.export(cx),
            Choice::Import => self.choose_theme_file(Self::add_all, cx),
        }
        let _ = window;
        cx.notify();
    }

    /// Saves every theme made or added here where someone chooses.
    fn export(&mut self, cx: &mut Context<Self>) {
        let file = settings(cx).export();
        let count = themes(settings(cx).added().len());
        let home = std::env::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let chosen = cx.prompt_for_new_path(&home, Some("themes.json"));
        self.message = None;
        self.file = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = chosen.await else {
                let _ = this.update(cx, |this, _| this.file = None);
                return;
            };
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let saved = cx
                .background_executor()
                .spawn(async move { std::fs::write(&path, file) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.file = None;
                match saved {
                    Ok(()) => this.tell(format!("Saved your {count} to {name}."), cx),
                    Err(_) => {
                        this.problem("That file couldn't be saved. Choose another place.", cx)
                    }
                }
            });
        }));
        cx.notify();
    }
}

/// "1 theme", "3 themes".
pub(super) fn themes(count: usize) -> String {
    match count {
        1 => "1 theme".to_owned(),
        n => format!("{n} themes"),
    }
}
