//! Bringing in a theme with a code, a file or pasted JSON.
use std::path::PathBuf;

use gpui_kit::{
    ExternalPaths, PathPromptOptions,
    component::input::{Input, Textarea},
};
use themespace::Error;

use super::*;

pub(super) const EXAMPLE: &str =
    "{\n  \"schemaVersion\": 1,\n  \"name\": \"Rosewood\",\n  \"modes\": { … }\n}";

const THEME_LIMIT: u64 = 1024 * 1024;

/// What to do with a file's text: `add` it, or `add_all`.
type Bring = fn(&mut AppearancePanel, &str, &mut Context<AppearancePanel>);

impl AppearancePanel {
    pub(super) fn import(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Div {
        let waiting = self.is_looking_up() || self.is_signing_in();
        let entry = self.entered(cx);
        let ready = !waiting && !entry.is_empty();
        let status = if self.is_looking_up() {
            Some(
                h_flex()
                    .gap_2()
                    .text_sm()
                    .child(spinner())
                    .child("Looking it up…"),
            )
        } else if !self.is_signing_in() {
            Some(quiet(
                "From a theme's page on ThemeSpace, or someone who shared theirs.",
                cx,
            ))
        } else {
            None
        };
        let fields = v_flex()
            .id("themespace-import-fields")
            .flex_shrink(1.)
            .min_h_0()
            .overflow_y_scrollbar()
            .gap_2()
            .children(self.say(cx))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Theme code or link"),
            )
            .child(
                Input::new(&self.code)
                    .aria_label("Theme code or link")
                    .disabled(waiting),
            )
            .children(status)
            .children(self.signing_in_box(cx))
            .child(
                h_flex()
                    .gap_3()
                    .my_2()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(div().flex_1().h(px(1.)).bg(cx.theme().border))
                    .child("OR USE A FILE OR JSON")
                    .child(div().flex_1().h(px(1.)).bg(cx.theme().border)),
            )
            .child(self.drop_zone(waiting, cx))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Theme JSON"),
            )
            .child(
                div()
                    .font_family(cx.theme().mono_font_family.clone())
                    .child(
                        Textarea::new(&self.json)
                            .aria_label("Theme JSON")
                            .disabled(waiting),
                    ),
            );
        let cancel = (!self.is_signing_in()).then(|| {
            Button::new("themespace-cancel-import")
                .label("Cancel")
                .outline()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.message = None;
                    match this.has_more() {
                        true => {
                            if let Some(browser) = &mut this.browser {
                                browser.importing = false;
                            }
                            cx.notify();
                        }
                        false => this.close_browser(cx),
                    }
                }))
        });
        v_flex()
            .flex_shrink(1.)
            .min_h_0()
            .gap_3()
            .child(fields)
            .child(
                h_flex().justify_end().gap_2().children(cancel).child(
                    Button::new("themespace-import-theme")
                        .icon(icon::add())
                        .label("Import theme")
                        .when(ready, |b| b.primary())
                        .when(!ready, |b| b.outline())
                        .disabled(!ready)
                        .on_click(cx.listener(|this, _, _, cx| this.import_entered(cx))),
                ),
            )
    }

    /// The code if one was typed, or else the JSON.
    fn entered(&self, cx: &App) -> String {
        match self.code.read(cx).value().trim() {
            "" => self.json.read(cx).value().trim().to_owned(),
            code => code.to_owned(),
        }
    }

    pub(super) fn import_entered(&mut self, cx: &mut Context<Self>) {
        let entry = self.entered(cx);
        if entry.is_empty() || self.is_looking_up() || self.is_signing_in() {
            return;
        }
        self.add(&entry, cx);
    }

    /// Takes a theme file, chosen or dropped.
    fn drop_zone(&self, off: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let accent = cx.theme().ring;
        card(cx)
            .id("themespace-theme-file")
            .px_4()
            .py_3()
            .drag_over::<ExternalPaths>(move |d, _, _, _| d.border_2().border_color(accent))
            .on_drop(cx.listener(move |this, paths: &ExternalPaths, _, cx| {
                if let Some(path) = paths.paths().first().filter(|_| !off) {
                    this.read_theme_file(path.clone(), Self::add, cx);
                }
            }))
            .child(
                h_flex()
                    .justify_between()
                    .gap_3()
                    .child(
                        v_flex()
                            .gap(px(3.))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child("Theme file"))
                            .child(quiet("Drop a ThemeSpace .json file, or choose one", cx)),
                    )
                    .child(
                        Button::new("themespace-choose-file")
                            .icon(icon::import())
                            .label("Choose file")
                            .outline()
                            .small()
                            .disabled(off || self.file.is_some())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.choose_theme_file(Self::add, cx);
                            })),
                    ),
            )
    }

    /// Asks for a theme file, and brings in what's in it.
    pub(super) fn choose_theme_file(&mut self, bring: Bring, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Import".into()),
        });
        self.message = None;
        self.file = Some(cx.spawn(async move |this, cx| {
            let path = match chosen.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                _ => None,
            };
            let _ = this.update(cx, |this, cx| {
                this.file = None;
                match path {
                    Some(path) => this.read_theme_file(path, bring, cx),
                    None => cx.notify(),
                }
            });
        }));
        cx.notify();
    }

    fn read_theme_file(&mut self, path: PathBuf, bring: Bring, cx: &mut Context<Self>) {
        let reading = cx
            .background_executor()
            .spawn(async move { theme_file(&path) });
        self.file = Some(cx.spawn(async move |this, cx| {
            let text = reading.await;
            let _ = this.update(cx, |this, cx| {
                this.file = None;
                match text {
                    Ok(text) => bring(this, &text, cx),
                    Err(error) => this.problem(error.to_string(), cx),
                }
            });
        }));
    }

    /// Shows what a code or link holds before the app wears it.
    pub(super) fn show_found(&mut self, added: Added, cx: &mut Context<Self>) {
        self.message = None;
        let browser = self.browser.get_or_insert(Browser {
            tab: Tab::All,
            shown: PAGE,
            importing: true,
            found: None,
        });
        browser.importing = true;
        browser.found = Some(added);
        cx.notify();
    }

    /// The card of a theme someone brought, before they decide.
    pub(super) fn found(&mut self, found: Added, cx: &mut Context<Self>) -> Div {
        let card = self.found_card(&found.theme, cx);
        let (tried, added) = (found.clone(), found);
        v_flex().gap_3().children(self.say(cx)).child(card).child(
            h_flex()
                .justify_end()
                .gap_2()
                .child(
                    Button::new("themespace-another")
                        .label("Choose another")
                        .outline()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.message = None;
                            if let Some(browser) = &mut this.browser {
                                browser.found = None;
                            }
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("themespace-add-found")
                        .icon(icon::add())
                        .label("Add")
                        .outline()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut id = String::new();
                            this.stop_trying(cx);
                            this.change(cx, |s| {
                                id = s.insert_all(vec![added.clone()]).remove(0);
                                s.choose(&id);
                            });
                            this.use_added(&id, cx);
                        })),
                )
                .child(
                    Button::new("themespace-try")
                        .label("Try it")
                        .primary()
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.try_on(tried.clone(), cx)),
                        ),
                ),
        )
    }

    /// Adds a file's themes, without trying one first.
    pub(super) fn add_all(&mut self, file: &str, cx: &mut Context<Self>) {
        match Pasted::read(file) {
            Ok(Pasted::Theme(theme)) => {
                let mut id = String::new();
                self.stop_trying(cx);
                self.change(cx, |s| id = s.add(*theme, None));
                self.use_added(&id, cx);
            }
            _ => self.add(file, cx),
        }
    }

    /// Brings in what was pasted: a code, a link, or a theme's JSON.
    pub(super) fn add(&mut self, entry: &str, cx: &mut Context<Self>) {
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
                    true => self.try_on(added, cx),
                    false => self.show_found(added, cx),
                };
            }
            Ok(Pasted::Themes(themes)) if themes.is_empty() => {
                "This file has no themes.".to_owned()
            }
            Ok(Pasted::Themes(themes)) => {
                let mut ids = Vec::new();
                self.change(cx, |s| ids = s.insert_all(themes));
                self.browser = None;
                let text = match ids.as_slice() {
                    [id] => format!("Added {}.", name_of(settings(cx), id)),
                    _ => format!("Added {}.", account::themes(ids.len())),
                };
                return self.tell(text, cx);
            }
            Ok(Pasted::Code(code)) => {
                if let Some(theme) = Theme::by_code(&code) {
                    return self.show_found(brought(theme.clone(), Some(code)), cx);
                }
                #[cfg(feature = "online")]
                if self.online {
                    return self.look_up(sign_in::Wanted::Code(code), cx);
                }
                format!("This app has no theme with the code {}.", show_code(&code))
            }
            Ok(Pasted::Published(id)) => {
                #[cfg(feature = "online")]
                if self.online {
                    return self.look_up(sign_in::Wanted::Published(id), cx);
                }
                let _ = id;
                "This app is offline, so it can't open this link. Use the theme's JSON instead."
                    .to_owned()
            }
        };
        self.problem(problem, cx);
    }

    pub(super) fn use_added(&mut self, id: &str, cx: &mut Context<Self>) {
        self.browser = None;
        let text = format!("Now using {}.", name_of(settings(cx), id));
        self.tell(text, cx);
    }
}

/// The text of a theme file.
pub(super) fn theme_file(path: &std::path::Path) -> Result<String, Error> {
    let unreadable = || Error("That file couldn't be opened. Choose another.".to_owned());
    let size = std::fs::metadata(path).map_err(|_| unreadable())?.len();
    if size > THEME_LIMIT {
        return Err(Error("Choose a theme file smaller than 1 MB.".to_owned()));
    }
    let bytes = std::fs::read(path).map_err(|_| unreadable())?;
    let text = String::from_utf8(bytes)
        .map_err(|_| Error("That file isn't a theme. Choose a ThemeSpace JSON file.".to_owned()))?;
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}
