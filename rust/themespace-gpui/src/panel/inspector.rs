//! Pointing at the app to find a colour, and showing where one is used.
use gpui_kit::{
    Anchor, AnyWindowHandle, Bounds, MouseMoveEvent, Pixels, Point, anchored, canvas, deferred,
    fill, point, quad,
};
use themespace::{ROLES, Shade};

use super::{editor::View, *};
use crate::inspect::{Drawn, marker};

#[derive(Default)]
pub(super) struct Inspector {
    /// Someone is choosing something in the app.
    pub picking: bool,
    /// The colour that's outlined wherever the app uses it.
    pub selected: Option<&'static Shade>,
    /// Where it was used in the last frame.
    pub uses: Vec<Bounds<Pixels>>,
    at: Option<Point<Pixels>>,
    /// What's under the pointer.
    found: Option<(Bounds<Pixels>, Option<&'static Shade>)>,
    /// Listens for Escape, wherever the keyboard is.
    escape: Option<Subscription>,
}

impl AppearancePanel {
    pub(super) fn toggle_inspect(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let start = !editor.inspector.picking;
        editor.inspector = Inspector::default();
        if start {
            editor.inspector.picking = true;
            editor.inspector.escape = Some(Self::stop_on_escape(window.window_handle(), cx));
            // There has to be some app to point at.
            if self.editor.as_ref().is_some_and(|e| e.view() == View::Full) {
                self.set_view(View::Corner, cx);
            }
        }
        cx.notify();
    }

    fn stop_on_escape(here: AnyWindowHandle, cx: &mut Context<Self>) -> Subscription {
        let panel = cx.weak_entity();
        cx.intercept_keystrokes(move |event, window, cx| {
            if event.keystroke.key != "escape" || window.window_handle() != here {
                return;
            }
            let _ = panel.update(cx, |this, cx| {
                if let Some(editor) = &mut this.editor {
                    editor.inspector = Inspector::default();
                }
                cx.notify();
            });
            cx.stop_propagation();
        })
    }

    /// Shows where the app uses a colour, or stops.
    pub(super) fn select_shade(&mut self, shade: &'static Shade, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            let again = editor.inspector.selected == Some(shade);
            editor.inspector = Inspector {
                selected: (!again).then_some(shade),
                ..Inspector::default()
            };
        }
        cx.notify();
    }

    /// Compares what the inspector shows with what the app just drew.
    fn look(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(colors) = self.worn_colors(cx) else {
            return;
        };
        let Some(editor) = &mut self.editor else {
            return;
        };
        let inspector = &mut editor.inspector;
        if inspector.picking {
            let found = inspector
                .at
                .and_then(|at| Drawn::read(window, &colors).under(at));
            if inspector.found != found {
                inspector.found = found;
                cx.notify();
            }
        } else if let Some(shade) = inspector.selected {
            let uses = Drawn::read(window, &colors).uses(shade);
            if inspector.uses != uses {
                inspector.uses = uses;
                cx.notify();
            }
        }
    }

    fn pick(&mut self, at: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        if let Some(editor) = &mut self.editor {
            editor.inspector.at = Some(at);
        }
        self.look(window, cx);
        let Some(editor) = &mut self.editor else {
            return;
        };
        // Something that isn't from the theme leaves them choosing.
        if let Some((_, Some(shade))) = editor.inspector.found {
            editor.inspector = Inspector {
                selected: Some(shade),
                ..Inspector::default()
            };
            editor.reveal(shade, ROLES.iter().all(|role| role.name() != shade.name));
            if editor.view() != View::Corner {
                self.set_view(View::Corner, cx);
            }
        }
        cx.notify();
    }

    /// Over the app and under the editor. While someone chooses, it keeps what they
    /// do from reaching the app, apart from scrolling.
    pub(super) fn inspector_layer(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let inspector = &self.editor.as_ref()?.inspector;
        let picking = inspector.picking;
        if !picking && inspector.selected.is_none() {
            return None;
        }
        let screen = window.viewport_size();
        let theme = cx.theme();
        let (accent, back) = (theme.ring, theme.background);
        let found = inspector.found.filter(|_| picking);
        let outlined = match found {
            Some((rect, _)) => vec![rect],
            None if picking => Vec::new(),
            None => inspector.uses.clone(),
        };
        let panel = cx.weak_entity();
        let marks = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                window.paint_quad(fill(bounds, marker()));
                // In two colours, so one of them shows on anything.
                for rect in outlined {
                    if picking {
                        window.paint_quad(fill(rect, accent.opacity(0.15)));
                    }
                    let clear = gpui_kit::transparent_black();
                    for (rect, wide, color) in [
                        (rect.dilate(px(-1.5)), px(1.), back),
                        (rect, px(1.5), accent),
                    ] {
                        let style = Default::default();
                        window.paint_quad(quad(rect, px(2.), clear, wide, color, style));
                    }
                }
                // What was just drawn can be read only once this frame is done.
                window.defer(cx, move |window, cx| {
                    let _ = panel.update(cx, |this, cx| this.look(window, cx));
                });
            },
        )
        .absolute()
        .size_full();
        let name = found.zip(inspector.at).map(|((rect, shade), at)| {
            let label = shade.map_or("Not from the theme", |shade| shade.label);
            // Something large is named at the pointer, where they're looking.
            let (anchor, corner) = if rect.size.height > px(120.) {
                (Anchor::TopLeft, at + point(px(14.), px(18.)))
            } else if rect.top() > px(40.) {
                let above = point(rect.left(), rect.top() - px(4.));
                (Anchor::BottomLeft, above)
            } else {
                (Anchor::TopLeft, point(rect.left(), rect.bottom() + px(4.)))
            };
            anchored()
                .anchor(anchor)
                .position(corner)
                .snap_to_window_with_margin(px(4.))
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded(px(4.))
                        .bg(theme.primary)
                        .text_color(theme.primary_foreground)
                        .text_sm()
                        .whitespace_nowrap()
                        .child(status("themespace-found", label)),
                )
        });
        let layer = div()
            .id("themespace-inspector")
            .relative()
            .w(screen.width)
            .h(screen.height)
            .when(picking, |d| {
                d.block_mouse_except_scroll()
                    .cursor_crosshair()
                    .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                        if let Some(editor) = &mut this.editor {
                            editor.inspector.at = Some(event.position);
                        }
                        this.look(window, cx);
                    }))
                    .on_hover(cx.listener(|this, over: &bool, _, cx| {
                        if let (Some(editor), false) = (&mut this.editor, *over) {
                            editor.inspector.at = None;
                            editor.inspector.found = None;
                            cx.notify();
                        }
                    }))
                    .on_click(
                        cx.listener(|this, event: &gpui_kit::ClickEvent, window, cx| {
                            this.pick(event.position(), window, cx);
                        }),
                    )
            })
            .child(marks)
            .children(name);
        Some(
            deferred(anchored().position(Point::default()).child(layer))
                // Over the app's own menus, and under the editor, which comes after.
                .with_priority(1)
                .into_any_element(),
        )
    }
}
