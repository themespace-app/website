//! A theme's card.
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
#[cfg(feature = "online")]
use themespace::{theme_link, upload_link};

use super::*;

impl AppearancePanel {
    pub(super) fn cards(
        &mut self,
        list: &[Entry],
        browsing: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let cards: Vec<_> = list
            .iter()
            .map(|entry| self.card(entry, browsing, cx))
            .collect();
        div().grid().grid_cols(3).gap(px(10.)).children(cards)
    }

    fn card(&mut self, entry: &Entry, browsing: bool, cx: &mut Context<Self>) -> Div {
        let theme = &entry.theme;
        let id = |part: &str| SharedString::from(format!("theme-{}{part}", theme.id));
        let used = |appearance, cx: &App| settings(cx).uses(&theme.id, appearance);
        let both = used(Appearance::Light, cx) && used(Appearance::Dark, cx);
        let circles: Vec<_> = [Appearance::Light, Appearance::Dark]
            .into_iter()
            .filter_map(|appearance| {
                let image = self.circles.get(theme, appearance)?;
                let word = word(appearance);
                let selected = used(appearance, cx);
                let entry = entry.clone();
                let hovered = cx.theme().muted_foreground;
                Some(
                    div()
                        .id(id(&format!("-{word}")))
                        .role(Kind::Button)
                        .aria_label(format!("Use {} for {word}", theme.name))
                        .aria_selected(selected)
                        .tab_index(0)
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(picture::CIRCLE + 12.))
                        .rounded_full()
                        .border_2()
                        .border_color(gpui_kit::transparent_black())
                        .when(!selected, |d| d.hover(|d| d.border_color(hovered)))
                        .focus_visible(|d| d.border_color(hovered))
                        .cursor_pointer()
                        .child(picture::circle_image(image))
                        .when(selected, |d| {
                            // Its own border would be drawn over the badge.
                            d.child(picture::ring(cx))
                                .child(picture::badge(appearance, cx))
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            // The card under it would use both.
                            cx.stop_propagation();
                            this.act(&entry, Act::Use(Some(appearance)), window, cx);
                        }))
                        .test_support(),
                )
            })
            .collect();
        let name = v_flex()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .truncate()
                    .child(theme.name.clone()),
            )
            .when(browsing, |d| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .truncate()
                        .child(format!("By {}", theme.author)),
                )
            });
        let focus = cx.theme().ring;
        let actions = self.library.then(|| self.actions(entry, cx));
        let card = v_flex()
            .id(id(""))
            .role(Kind::Button)
            .aria_label(theme.name.clone())
            .aria_selected(both)
            .tab_index(0)
            .min_w_0()
            .pt_3()
            .pb_2()
            .pl_3()
            .pr_2()
            .gap_2()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().secondary.opacity(0.4))
            .hover(|d| d.bg(cx.theme().secondary))
            .focus_visible(|d| d.border_color(focus))
            .cursor_pointer()
            .child(h_flex().justify_center().gap_2().children(circles))
            .child(
                h_flex()
                    .min_h(px(28.))
                    .gap_1()
                    .child(name)
                    .children(actions),
            );
        let entry = entry.clone();
        div().min_w_0().child(
            card.on_click(cx.listener(move |this, _, window, cx| {
                this.act(&entry, Act::Use(None), window, cx);
            }))
            .test_support(),
        )
    }

    /// A theme someone brought: its circles, name and author.
    pub(super) fn found_card(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let circles: Vec<_> = [Appearance::Light, Appearance::Dark]
            .into_iter()
            .filter_map(|appearance| self.circles.get(theme, appearance))
            .map(|image| gpui_kit::img(image).size(px(72.)))
            .collect();
        card(cx)
            .items_center()
            .p_4()
            .child(h_flex().gap_2().mb_2().children(circles))
            .child(
                div()
                    .max_w_full()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(status("themespace-found", theme.name.clone())),
            )
            .child(
                div()
                    .max_w_full()
                    .truncate()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!("By {}", theme.author)),
            )
    }

    /// The icons on a card: customize, edit, share, remove.
    fn actions(&self, entry: &Entry, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let Entry { theme, code, .. } = entry;
        let name = &theme.name;
        let tag = |part: &str| format!("theme-{}-{part}", theme.id);
        let own = settings(cx).added().iter().any(|a| a.theme.id == theme.id);
        let panel = cx.weak_entity();
        let owned = entry.clone();
        let on = move |act: Act| {
            let (panel, entry) = (panel.clone(), owned.clone());
            move |window: &mut Window, cx: &mut App| {
                let _ = panel.update(cx, |this, cx| this.act(&entry, act.clone(), window, cx));
            }
        };
        let customize = {
            let act = on(Act::Customize);
            icon_button(
                tag("customize"),
                icon::customize(),
                "Customize as new theme",
                format!("Customize {name} as new theme"),
            )
            .on_click(move |_, window, cx| act(window, cx))
        };
        let edit = own.then(|| {
            let act = on(Act::Edit);
            icon_button(tag("edit"), icon::edit(), "Edit", format!("Edit {name}"))
                .on_click(move |_, window, cx| act(window, cx))
        });
        let online = self.is_online();
        let upload = own && online && code.is_none();
        let share = if code.is_some() || upload {
            let private = entry.private;
            let code = code.clone();
            let on = on.clone();
            icon_button(
                tag("share"),
                icon::share(),
                "Share",
                format!("Share {name}"),
            )
            .dropdown_menu(move |menu, _, _| {
                let item = |label: &'static str, act: Act| {
                    let act = on(act);
                    PopupMenuItem::new(label).on_click(move |_, window, cx| act(window, cx))
                };
                let mut menu = menu;
                if let Some(code) = &code {
                    #[cfg(feature = "online")]
                    // A private theme's page opens for nobody else.
                    if online && !private {
                        menu = menu.item(item("Copy link", Act::CopyLink(code.clone())));
                    }
                    menu = menu.item(item("Copy theme code", Act::CopyCode(code.clone())));
                }
                let _ = private;
                menu = menu.item(item("Copy as JSON", Act::CopyJson));
                #[cfg(feature = "online")]
                if upload {
                    menu = menu.item(item("Upload to ThemeSpace", Act::Upload));
                }
                menu
            })
            .into_any_element()
        } else {
            // There's one thing to copy, so no menu.
            let act = on(Act::CopyJson);
            icon_button(
                tag("share"),
                icon::share(),
                "Copy as JSON",
                format!("Copy {name} as JSON"),
            )
            .on_click(move |_, window, cx| act(window, cx))
            .into_any_element()
        };
        let remove = own.then(|| {
            let asked = SharedString::from(format!("Remove {name}?"));
            let act = on(Act::Remove);
            icon_button(
                tag("remove"),
                icon::remove(),
                "Remove",
                format!("Remove {name}"),
            )
            .dropdown_menu(move |menu, _, _| {
                let act = act.clone();
                menu.label(asked.clone())
                    .item(
                        PopupMenuItem::new("Remove theme")
                            .danger()
                            .on_click(move |_, window, cx| act(window, cx)),
                    )
                    .item(PopupMenuItem::new("Cancel"))
            })
        });
        // Using its buttons isn't choosing the theme.
        h_flex()
            .id(SharedString::from(tag("actions")))
            .flex_none()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(customize)
            .children(edit)
            .child(share)
            .children(remove)
    }

    pub(super) fn act(
        &mut self,
        entry: &Entry,
        act: Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let theme = &entry.theme;
        self.message = None;
        match act {
            Act::Use(appearance) => {
                self.stop_trying(cx);
                self.change(cx, |s| {
                    // A published one is kept here once someone uses it.
                    let id = match s.find(&theme.id) {
                        Some(same) if same == theme => theme.id.clone(),
                        _ => keep(s, entry),
                    };
                    match appearance {
                        Some(appearance) => s.choose_for(&id, appearance),
                        None => s.choose(&id),
                    }
                });
            }
            Act::Customize => self.open_editor(Draft::from_theme(theme), window, cx),
            Act::Edit => {
                if let Some(draft) = settings(cx).edit(&theme.id) {
                    self.open_editor(draft, window, cx);
                }
            }
            Act::CopyCode(code) => {
                let code = show_code(&code);
                let text = format!("Copied {code}, the code for {}.", theme.name);
                copy(code, cx);
                self.tell(text, cx);
            }
            #[cfg(feature = "online")]
            Act::CopyLink(code) => {
                copy(theme_link(&self.server, &code), cx);
                self.tell(format!("Copied a link to {}.", theme.name), cx);
            }
            #[cfg(feature = "online")]
            Act::Upload => {
                cx.open_url(&upload_link(&self.server, theme));
                let text = format!(
                    "Opened {} on ThemeSpace. Save or publish it there.",
                    theme.name
                );
                self.tell(text, cx);
            }
            Act::CopyJson => {
                copy(theme.to_json(), cx);
                self.tell(format!("Copied {} as JSON.", theme.name), cx);
            }
            Act::Remove => {
                self.change(cx, |s| s.remove(&theme.id));
                self.tell(format!("Removed {}.", theme.name), cx);
            }
        }
        cx.notify();
    }
}

/// Keeps a theme from ThemeSpace in this app. Returns the ID it has here.
fn keep(settings: &mut Settings, entry: &Entry) -> String {
    let theme = entry.theme.clone();
    #[cfg(feature = "online")]
    if let Some(code) = entry.code.clone() {
        let private = entry.private;
        return settings.insert_found(Found {
            theme,
            code,
            private,
        });
    }
    settings.insert(theme, entry.code.clone())
}
