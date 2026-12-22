//! The app wears a theme that isn't kept yet.
use gpui_kit::{Anchor, FocusHandle, anchored, deferred, point};

use super::*;

/// Between the bar and the edge of the app's window.
const MARGIN: f32 = 16.;

/// A theme someone brought, until they keep it or go back.
pub(super) struct Trying {
    added: Added,
    focus: FocusHandle,
    /// So the keyboard goes to the bar once.
    focused: bool,
}

impl Trying {
    /// The app's settings, if this theme were kept.
    pub fn settings(&self, cx: &App) -> Settings {
        let mut settings = settings(cx).clone();
        settings.adopt(self.added.clone(), crate::system_is_dark(cx));
        settings
    }
}

impl AppearancePanel {
    /// The app wears it, until someone keeps it.
    pub(super) fn try_on(&mut self, added: Added, cx: &mut Context<Self>) {
        if self.editor.is_some() {
            return self.problem("Save or close the theme you're making first.", cx);
        }
        self.close_browser(cx);
        self.trying = Some(Trying {
            added,
            focus: cx.focus_handle(),
            focused: false,
        });
        self.wear(cx);
    }

    /// Puts the app's own theme back.
    pub(super) fn stop_trying(&mut self, cx: &mut Context<Self>) {
        if self.trying.take().is_some() {
            apply(settings(cx).clone(), cx);
            cx.notify();
        }
    }

    fn keep(&mut self, cx: &mut Context<Self>) {
        let Some(added) = self.trying.as_ref().map(|t| t.added.clone()) else {
            return;
        };
        self.stop_trying(cx);
        let dark = crate::system_is_dark(cx);
        let mut id = String::new();
        self.change(cx, |s| id = s.adopt(added, dark));
        self.use_added(&id, cx);
    }

    /// Keeps the theme, or goes back, from the bottom of the app's window.
    pub(super) fn trying_bar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let trying = self.trying.as_mut()?;
        if !std::mem::replace(&mut trying.focused, true) {
            window.focus(&trying.focus, cx);
        }
        let screen = window.viewport_size();
        let name = &trying.added.theme.name;
        let bar = h_flex()
            .id("themespace-trying")
            .role(Kind::Status)
            .aria_label(format!("Trying {name}"))
            // The keyboard starts here, so its next stop is "Go back".
            .track_focus(&trying.focus)
            .occlude()
            .max_w(screen.width - px(MARGIN * 2.))
            .gap_2()
            .pl_4()
            .pr_2()
            .py_2()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .shadow_lg()
            .child(
                h_flex()
                    .min_w_0()
                    .mr_2()
                    .gap_1()
                    .child(div().flex_none().child("Trying"))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(name.clone()),
                    ),
            )
            .child(
                Button::new("themespace-go-back")
                    .label("Go back")
                    .outline()
                    .flex_none()
                    .on_click(cx.listener(|this, _, _, cx| this.stop_trying(cx))),
            )
            .child(
                Button::new("themespace-keep")
                    .label("Keep")
                    .primary()
                    .flex_none()
                    .on_click(cx.listener(|this, _, _, cx| this.keep(cx))),
            )
            .test_support();
        let bottom = point(screen.width / 2., screen.height - px(MARGIN));
        let bar = deferred(
            anchored()
                .anchor(Anchor::BottomCenter)
                .position(bottom)
                .child(bar),
        )
        // Over the app's own menus and windows too.
        .with_priority(1);
        // Taking no room in the app's own page.
        Some(div().absolute().child(bar).into_any_element())
    }
}
