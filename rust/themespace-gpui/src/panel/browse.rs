//! "Add a theme": every theme, and a way to bring one in.
use gpui_kit::{Anchor, anchored, deferred, point};

use super::*;

impl AppearancePanel {
    pub(super) fn open_browser(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(feature = "online")]
        {
            self.login_read = None;
            self.saved = Saved::default();
        }
        for input in [&self.search, &self.code] {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.json
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.message = None;
        self.browser = Some(Browser {
            tab: Tab::All,
            shown: PAGE,
            // Everything else is on the first page already.
            importing: !self.has_more(),
            found: None,
        });
        self.circles.clear(cx);
        cx.notify();
    }

    pub(super) fn close_browser(&mut self, cx: &mut Context<Self>) {
        self.browser = None;
        self.message = None;
        cx.notify();
    }

    fn open_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if let Some(browser) = &mut self.browser {
            browser.tab = tab;
            browser.shown = PAGE;
        }
        self.message = None;
        self.load_explore(false, cx);
        cx.notify();
    }

    /// Over the whole window, with the window's middle for itself.
    pub(super) fn browser_window(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        // Importing fits its fields; browsing keeps one size as lists come and go.
        let importing = self.browser.as_ref()?.importing;
        let screen = window.viewport_size();
        let width = (screen.width - px(40.)).min(px(780.));
        let height = (screen.height - px(48.)).min(px(680.));
        let content = self.browse(window, cx);
        let dialog = v_flex()
            .id("themespace-add")
            .occlude()
            .w(width)
            .when(importing, |d| d.max_h(height))
            .when(!importing, |d| d.h(height))
            .p(px(22.))
            .gap_2()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .shadow_lg()
            .test_support()
            // Clicks inside aren't clicks on the shade.
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(content);
        let shade = div()
            .id("themespace-shade")
            .occlude()
            .w(screen.width)
            .h(screen.height)
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui_kit::black().opacity(0.5))
            .on_click(cx.listener(|this, _, _, cx| this.close_browser(cx)))
            .child(dialog);
        Some(
            deferred(
                anchored()
                    .anchor(Anchor::TopLeft)
                    .position(point(px(0.), px(0.)))
                    .child(shade),
            )
            .into_any_element(),
        )
    }

    fn browse(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let Some(browser) = &self.browser else {
            return div();
        };
        let (tab, shown, importing) = (browser.tab, browser.shown, browser.importing);
        let back = (importing && self.has_more()).then(|| {
            icon_button("themespace-back", icon::back(), "Back", "Back").on_click(cx.listener(
                |this, _, _, cx| {
                    if let Some(browser) = &mut this.browser {
                        browser.importing = false;
                        browser.found = None;
                    }
                    this.message = None;
                    cx.notify();
                },
            ))
        });
        let title = match importing {
            true => "Import a theme",
            false => "Add a theme",
        };
        let header = h_flex()
            .gap_2()
            .children(back)
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(div().flex_1())
            .children(self.account_line(cx))
            .child(
                icon_button("themespace-close", icon::close(), "Close", "Close")
                    .on_click(cx.listener(|this, _, _, cx| this.close_browser(cx))),
            );
        let page = v_flex().size_full().min_h_0().gap_2().child(header);
        if let Some(found) = browser.found.clone() {
            return page.child(self.found(found, cx));
        }
        if importing {
            return page.child(self.import(window, cx));
        }
        let search = h_flex()
            .gap_2()
            .child(
                gpui_kit::component::input::Input::new(&self.search)
                    .aria_label("Search themes")
                    .prefix(icon::search().text_color(cx.theme().muted_foreground))
                    .flex_1(),
            )
            .child(
                Button::new("themespace-import")
                    .icon(icon::import())
                    .label("Import")
                    .outline()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(browser) = &mut this.browser {
                            browser.importing = true;
                        }
                        this.message = None;
                        cx.notify();
                    })),
            );
        let tabs = Tab::EVERY
            .into_iter()
            .filter(|tab| *tab != Tab::Explore || self.is_online())
            .map(|other| {
                let label = match other {
                    // Without accounts there's nobody for it to be "mine" to.
                    Tab::Mine if !self.is_online() => "Added",
                    other => other.label(),
                };
                Button::new(SharedString::from(
                    format!("themespace-{other:?}").to_lowercase(),
                ))
                .label(label)
                .ghost()
                .small()
                .selected(tab == other)
                .on_click(cx.listener(move |this, _, _, cx| this.open_tab(other, cx)))
            })
            .collect::<Vec<_>>();
        #[cfg(feature = "online")]
        let account = match tab {
            Tab::Mine if self.online => self.own_account(cx),
            _ => None,
        };
        #[cfg(not(feature = "online"))]
        let account: Option<Div> = None;
        let list = self.list(tab, cx);
        let left = list.len().saturating_sub(shown);
        let query = self.search.read(cx).value().trim().to_owned();
        let cards = self.cards(&list[..shown.min(list.len())], true, cx);
        let elsewhere = (tab == Tab::All && !query.is_empty() && self.is_online()).then(|| {
            h_flex().justify_center().child(
                Button::new("themespace-search-there")
                    .icon(icon::search())
                    .label(format!("Search ThemeSpace for “{query}”"))
                    .outline()
                    .small()
                    .on_click(cx.listener(|this, _, _, cx| this.open_tab(Tab::Explore, cx))),
            )
        });
        let more = (left > 0).then(|| {
            h_flex().child(
                Button::new("themespace-more")
                    .label(format!("Show more ({left} left)"))
                    .outline()
                    .small()
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(browser) = &mut this.browser {
                            browser.shown += PAGE * 2;
                        }
                        cx.notify();
                    })),
            )
        });
        let empty = list.is_empty();
        let nothing = empty.then(|| self.nothing(tab, &query, cx));
        let missing = (!empty && tab == Tab::Mine)
            .then(|| self.missing(cx))
            .flatten();
        page.child(search)
            .child(h_flex().gap_0p5().children(tabs))
            .children(self.say(cx))
            .children(account)
            .child(
                v_flex()
                    .id(SharedString::from(format!("themespace-list-{tab:?}")))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .gap_2()
                    .pb_2()
                    .children(nothing)
                    .when(!empty, |d| d.child(cards))
                    .children(missing)
                    .children(elsewhere)
                    .children(more),
            )
    }

    /// The themes of a tab.
    fn list(&self, tab: Tab, cx: &App) -> Vec<Entry> {
        let query = self.search.read(cx).value();
        let here = settings(cx).search(tab, &query).into_iter();
        let list = here.map(|theme| Entry::here(settings(cx), theme));
        #[cfg(feature = "online")]
        if self.online {
            let there: &[Found] = match tab {
                Tab::All => &[],
                Tab::Mine => self.saved.found.as_deref().unwrap_or_default(),
                Tab::Explore => &self.explore.found,
            };
            // Results of the search before this one are still here at first.
            let there = there.iter().filter(|found| found.theme.matches(&query));
            let kept = |found: &&Found| {
                tab == Tab::Mine
                    && settings(cx)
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
    fn missing(&self, cx: &mut Context<Self>) -> Option<Div> {
        #[cfg(feature = "online")]
        if let Some(problem) = self.saved.problem.clone() {
            return Some(
                h_flex().gap_2().child(quiet(problem, cx)).child(
                    Button::new("themespace-retry-saved")
                        .label("Try again")
                        .outline()
                        .small()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.saved.problem = None;
                            cx.notify();
                        })),
                ),
            );
        } else if self.saved.task.is_some() {
            return Some(
                h_flex()
                    .gap_2()
                    .child(spinner())
                    .child(quiet("Loading your ThemeSpace themes…", cx)),
            );
        }
        let _ = cx;
        None
    }

    /// Why there are no cards.
    fn nothing(&self, tab: Tab, query: &str, cx: &mut Context<Self>) -> Div {
        let space = v_flex().items_center().gap_2().py_8().text_sm();
        #[cfg(feature = "online")]
        if tab == Tab::Mine
            && let Some(missing) = self.missing(cx)
        {
            return space.child(missing);
        }
        #[cfg(feature = "online")]
        if tab == Tab::Explore {
            if let Some(problem) = self.explore.problem.clone() {
                let text = div()
                    .id("themespace-problem")
                    .role(Kind::Status)
                    .aria_label(problem.clone())
                    .child(problem)
                    .test_support();
                return space.child(text).child(
                    Button::new("themespace-retry")
                        .label("Try again")
                        .outline()
                        .small()
                        .on_click(cx.listener(|this, _, _, cx| this.load_explore(false, cx))),
                );
            }
            if self.explore.task.is_some() || self.explore.loaded.as_deref() != Some(query) {
                return space
                    .child(Spinner::new().icon(picture::loader()))
                    .child("Loading themes from ThemeSpace…");
            }
        }
        let (title, hint) = match tab {
            _ if !query.is_empty() => ("No themes found", "Try another name or author."),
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
        space
            .child(heading("").child(status("themespace-nothing", title)))
            .child(quiet("", cx).child(status("themespace-hint", hint)))
    }

    /// Fetches what Explore shows for the search, after typing rests.
    #[cfg(feature = "online")]
    pub(super) fn load_explore(&mut self, typing: bool, cx: &mut Context<Self>) {
        let on_tab = self
            .browser
            .as_ref()
            .is_some_and(|b| b.tab == Tab::Explore && !b.importing);
        let query = self.search.read(cx).value().trim().to_owned();
        if !self.online || !on_tab || self.explore.loaded.as_ref() == Some(&query) {
            return;
        }
        let server = self.server.clone();
        self.explore.problem = None;
        self.explore.task = Some(cx.spawn(async move |this, cx| {
            if typing {
                let rest = std::time::Duration::from_millis(350);
                cx.background_executor().timer(rest).await;
            }
            let asked = query.clone();
            let answer = cx
                .background_executor()
                .spawn(async move { online::explore(&server, &asked) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match answer {
                    Ok(found) => {
                        this.explore.found = found;
                        this.explore.loaded = Some(query);
                    }
                    Err(error) => {
                        this.explore.found.clear();
                        this.explore.loaded = None;
                        this.explore.problem = Some(error.to_string().into());
                    }
                }
                this.explore.task = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}
