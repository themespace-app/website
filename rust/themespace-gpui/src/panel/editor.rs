//! Making a theme while the app wears it.
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui_kit::{
    Anchor, Bounds, ClickEvent, FocusHandle, MouseButton, MouseDownEvent, Pixels, Point,
    ScrollHandle, Size, anchored, canvas,
    component::{
        color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState},
        input::Input,
        switch::Switch,
    },
    deferred, point,
};
use themespace::{Colors, GROUPS, ROLES, Shade};
#[cfg(feature = "files")]
use {
    gpui_kit::{ExternalPaths, PathPromptOptions},
    std::path::PathBuf,
};

use super::{inspector::Inspector, *};

const WIDTH: f32 = 400.;
/// Between the editor and the edges of the app's window.
const MARGIN: f32 = 16.;
/// Across the circle it's minimized to.
const CIRCLE: f32 = 56.;
const GROWING: Duration = Duration::from_millis(220);
/// How much taller the circle gets when it stretches to show its buttons.
const STRETCH: f32 = 14. + (SPOT + SPOT_GAP) * Spot::ALL.len() as f32;
/// The buttons there, and the space between them.
const SPOT: f32 = 28.;
const SPOT_GAP: f32 = 4.;
/// Between the brush's half of the circle and the first button.
const SPOT_START: f32 = 6.;
const STRETCHING: Duration = Duration::from_millis(260);
/// A press sooner than this after the pointer arrives is a tap. Most desktops send
/// taps as a mouse that moves and presses at once.
const TAP: Duration = Duration::from_millis(100);
/// Whether the app was built to say what it drew.
const INSPECTS: bool = cfg!(feature = "inspect");

/// Fast at first, then settling.
fn ease(part: f32) -> f32 {
    1. - (1. - part.clamp(0., 1.)).powi(3)
}

fn part(start: Instant, now: Instant, whole: Duration) -> f32 {
    now.saturating_duration_since(start).as_secs_f32() / whole.as_secs_f32()
}

/// A button on the stretched circle, from the brush up.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Open,
    Inspect,
    Expand,
    Close,
}

impl Spot {
    const ALL: &[Self] = match INSPECTS {
        true => &[Self::Open, Self::Inspect, Self::Expand, Self::Close],
        false => &[Self::Open, Self::Expand, Self::Close],
    };

    fn name(self, picking: bool) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Inspect if picking => "Stop inspecting",
            Self::Inspect => "Inspect",
            Self::Expand => "Expand",
            Self::Close => "Close",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Open => icon::open(),
            Self::Inspect => icon::inspect(),
            Self::Expand => icon::expand(),
            Self::Close => icon::close(),
        }
    }
}

/// How far the circle has stretched, from 0 to 1. It can turn back halfway.
#[derive(Clone, Copy, Default)]
struct Stretch {
    from: f32,
    to: f32,
    start: Option<Instant>,
}

impl Stretch {
    fn at(&self, now: Instant) -> f32 {
        match self.start {
            Some(start) => self.from + (self.to - self.from) * ease(part(start, now, STRETCHING)),
            None => self.to,
        }
    }

    fn moving(&self, now: Instant) -> bool {
        self.start
            .is_some_and(|start| part(start, now, STRETCHING) < 1.)
    }

    fn go(&mut self, to: f32, now: Instant, animates: bool) {
        if self.to != to {
            *self = Self {
                from: self.at(now),
                to,
                start: animates.then_some(now),
            };
        }
    }
}

/// How much of the app's window the editor takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum View {
    Corner,
    /// A circle in the corner, wherever it was dragged.
    Minimized,
    Full,
}

pub(super) struct Editor {
    pub draft: Draft,
    appearance: Appearance,
    /// Every colour, instead of the eight most come from.
    advanced: bool,
    view: View,
    /// How far it was dragged from the corner.
    moved: Point<Pixels>,
    /// Where the pointer and the editor were when this drag began.
    grabbed: Option<(Point<Pixels>, Point<Pixels>)>,
    /// How big it was drawn, to keep it in the window.
    drawn: Rc<Cell<Size<Pixels>>>,
    /// When it began growing from the circle, or shrinking to it.
    changing: Option<Instant>,
    stretch: Stretch,
    hovered: bool,
    /// A tap stretched the circle, which stays so until one lands elsewhere.
    tapped: bool,
    /// The button there that the pointer is on.
    pointed: Option<Spot>,
    /// When the circle last began to stretch.
    stretched: Option<Instant>,
    /// Whether the buttons were already there when the brush was pressed.
    ready: bool,
    pub inspector: Inspector,
    scroll: ScrollHandle,
    /// The colour to scroll to, once it's drawn.
    reveal: Option<&'static str>,
    /// Inside the circle, so the keyboard stretches it too.
    focus: FocusHandle,
    /// A picker and a typed code for each colour.
    rows: Vec<(&'static Shade, Entity<ColorPickerState>, Entity<InputState>)>,
    #[cfg(feature = "files")]
    image: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Editor {
    pub fn view(&self) -> View {
        self.view
    }

    /// Scrolls to a colour, which only `advanced` may show.
    pub fn reveal(&mut self, shade: &Shade, advanced: bool) {
        self.reveal = Some(shade.name);
        self.advanced |= advanced;
    }

    fn title(&self) -> &'static str {
        match self.draft.is_edit() {
            true => "Edit theme",
            false => "Create theme",
        }
    }

    /// The app's settings, if this theme were in use.
    fn settings(&self, settings: &Settings) -> Settings {
        let mut settings = settings.clone();
        let mut theme = self.draft.theme().clone();
        theme.id = "themespace-draft".to_owned();
        let id = settings.insert(theme, None);
        settings.choose_for(&id, self.appearance);
        settings.mode = match self.appearance {
            Appearance::Light => Mode::Light,
            Appearance::Dark => Mode::Dark,
        };
        settings
    }

    fn colors(&self) -> Option<Colors> {
        self.draft.theme().colors(self.appearance)
    }

    /// How far it has grown from the circle, from 0 to 1.
    fn grown(&mut self, now: Instant) -> f32 {
        let part = self.changing.map_or(1., |start| part(start, now, GROWING));
        if part >= 1. {
            self.changing = None;
        }
        let eased = ease(part);
        match self.view {
            View::Minimized => 1. - eased,
            _ => eased,
        }
    }

    /// Keeps it where it was dragged, and in the window.
    fn clamp(&mut self, screen: Size<Pixels>) {
        let drawn = self.drawn.get();
        let room = |screen: Pixels, drawn: Pixels| (screen - drawn - px(MARGIN * 2.)).max(px(0.));
        self.moved.x = self.moved.x.clamp(-room(screen.width, drawn.width), px(0.));
        self.moved.y = self
            .moved
            .y
            .clamp(-room(screen.height, drawn.height), px(0.));
    }
}

/// What the editor is dragged by.
struct Grip;

struct Nothing;
impl Render for Nothing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl AppearancePanel {
    /// Keeps the theme editor over every page while someone makes a theme, and the
    /// bar to keep one they're trying, so they can see it where it's used. Put it in
    /// your window's root view, after your pages. It draws nothing until someone
    /// makes, edits or tries a theme.
    pub fn over_every_page(this: &Entity<Self>, window: &mut Window, cx: &mut App) -> AnyElement {
        let drawn = this.update(cx, |this, cx| {
            this.floats = true;
            this.over(window, cx)
        });
        drawn.unwrap_or_else(|| div().into_any_element())
    }

    /// What stays over the app. Nothing is tried while a theme is being made.
    pub(super) fn over(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        match self.editor {
            Some(_) => self.editor_window(window, cx),
            None => self.trying_bar(window, cx),
        }
    }

    pub(super) fn open_editor(
        &mut self,
        draft: Draft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shown = shown(cx);
        let appearance = match draft.theme().palette(shown) {
            Some(_) => shown,
            None => draft.theme().default_appearance(),
        };
        let mut subscriptions = Vec::new();
        let rows = GROUPS
            .iter()
            .flat_map(|group| group.shades)
            .map(|shade| {
                let color = draft.shade(shade, appearance).unwrap_or(Color::hex(0));
                let picker = cx
                    .new(|cx| ColorPickerState::new(window, cx).default_value(crate::hsla(color)));
                let code =
                    cx.new(|cx| InputState::new(window, cx).default_value(color.to_string()));
                let field = code.clone();
                subscriptions.push(cx.subscribe_in(
                    &picker,
                    window,
                    move |this, _, event, window, cx| {
                        if let ColorPickerEvent::Change(Some(picked)) = event
                            && let Some(color) = this.recolor(shade, solid(*picked), cx)
                        {
                            let text = color.to_string();
                            field.update(cx, |field, cx| field.set_value(text, window, cx));
                        }
                    },
                ));
                let swatch = picker.clone();
                subscriptions.push(cx.subscribe_in(
                    &code,
                    window,
                    move |this, code, event, window, cx| {
                        if let InputEvent::Change = event
                            && let Some(color) = code.read(cx).value().parse().ok()
                            && let Some(color) = this.recolor(shade, color, cx)
                        {
                            let color = crate::hsla(color);
                            swatch.update(cx, |s, cx| s.set_value(color, window, cx));
                        }
                    },
                ));
                (shade, picker, code)
            })
            .collect();
        let name = draft.name.clone();
        self.name
            .update(cx, |input, cx| input.set_value(name, window, cx));
        self.stop_trying(cx);
        self.browser = None;
        self.message = None;
        self.editor = Some(Box::new(Editor {
            draft,
            appearance,
            advanced: false,
            view: View::Corner,
            moved: Point::default(),
            grabbed: None,
            drawn: Rc::default(),
            changing: None,
            stretch: Stretch::default(),
            hovered: false,
            tapped: false,
            pointed: None,
            stretched: None,
            ready: false,
            inspector: Inspector::default(),
            scroll: ScrollHandle::new(),
            reveal: None,
            focus: cx.focus_handle(),
            rows,
            #[cfg(feature = "files")]
            image: None,
            _subscriptions: subscriptions,
        }));
        self.wear(cx);
        cx.notify();
    }

    /// Puts the theme being made or tried on the app.
    pub(super) fn wear(&self, cx: &mut Context<Self>) {
        let editing = self.editor.as_ref().map(|e| e.settings(settings(cx)));
        let trying = || self.trying.as_ref().map(|t| t.settings(cx));
        let waiting = || self.sharing.waiting.as_ref().map(|p| p.on(settings(cx)));
        if let Some(worn) = editing.or_else(trying).or_else(waiting) {
            crate::wear(&worn, cx);
        }
    }

    /// The colours the app wears meanwhile.
    pub(super) fn worn_colors(&self, cx: &App) -> Option<Colors> {
        let editor = self.editor.as_ref()?;
        Some(editor.settings(settings(cx)).colors(editor.appearance))
    }

    /// Puts the app's own theme back.
    fn close_editor(&mut self, cx: &mut Context<Self>) {
        self.editor = None;
        apply(settings(cx).clone(), cx);
        cx.notify();
    }

    /// Gives a colour its new value. Nothing comes back when it already had it.
    fn recolor(&mut self, shade: &Shade, color: Color, cx: &mut Context<Self>) -> Option<Color> {
        let editor = self.editor.as_mut()?;
        if editor.draft.shade(shade, editor.appearance) == Some(color) {
            return None;
        }
        editor.draft.set_shade(shade, editor.appearance, color);
        self.wear(cx);
        cx.notify();
        Some(color)
    }

    /// Shows the colours the draft has now, after a change that wasn't typed.
    fn show_colors(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = &self.editor else {
            return;
        };
        for (shade, picker, code) in &editor.rows {
            if let Some(color) = editor.draft.shade(shade, editor.appearance) {
                picker.update(cx, |state, cx| {
                    state.set_value(crate::hsla(color), window, cx)
                });
                code.update(cx, |state, cx| {
                    state.set_value(color.to_string(), window, cx);
                });
            }
        }
        self.wear(cx);
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = &self.editor else {
            return;
        };
        let mut next = settings(cx).clone();
        match next.save(editor.draft.clone()) {
            Ok(id) => {
                let text = format!("Saved {}.", name_of(&next, &id));
                self.editor = None;
                self.change(cx, |s| *s = next);
                // Saving what's worn already changes nothing on screen.
                apply(settings(cx).clone(), cx);
                self.tell(text, cx);
            }
            Err(error) => self.problem(error.to_string(), cx),
        }
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        self.message = None;
        self.close_editor(cx);
    }

    pub(super) fn editor_window(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let screen = window.viewport_size();
        let editor = self.editor.as_mut()?;
        let view = editor.view;
        if view == View::Full {
            let page = self.full_page(window, cx);
            let cover = div()
                .id("themespace-editor")
                .occlude()
                .w(screen.width)
                .h(screen.height)
                .bg(cx.theme().background)
                .text_color(cx.theme().foreground)
                .child(page);
            return Some(
                deferred(anchored().position(point(px(0.), px(0.))).child(cover))
                    .into_any_element(),
            );
        }
        let inspector = self.inspector_layer(window, cx);
        let editor = self.editor.as_mut()?;
        let now = cx.background_executor().now();
        let tall = CIRCLE + STRETCH * editor.stretch.at(now);
        let grown = editor.grown(now);
        if editor.changing.is_some() {
            window.request_animation_frame();
        }
        if view == View::Corner && grown == 1. {
            editor.clamp(screen);
        }
        let corner = point(
            screen.width - px(MARGIN) + editor.moved.x * grown,
            screen.height - px(MARGIN) + editor.moved.y * grown,
        );
        let drawn = editor.drawn.clone();
        let full = drawn.get();
        let width = px(WIDTH).min(screen.width - px(MARGIN * 2.));
        let boxed = if grown == 0. {
            self.minimized_circle(window, cx).into_any_element()
        } else {
            let content = self.corner(window, cx);
            let face = (grown < 1.).then(|| self.face(cx));
            let radius = cx.theme().radius_lg;
            let between = |small: Pixels, big: Pixels| small + (big - small) * grown;
            let frame = v_flex()
                .id("themespace-editor")
                .occlude()
                .relative()
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().background)
                .text_color(cx.theme().foreground)
                .shadow_lg()
                .test_support();
            if grown < 1. {
                // The whole editor, seen through an opening that grows from the circle.
                frame
                    .w(between(px(CIRCLE), full.width))
                    .h(between(px(tall), full.height))
                    .rounded(between(px(CIRCLE / 2.), radius))
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .right_0()
                            .bottom_0()
                            .w(width)
                            .opacity(grown)
                            .child(content),
                    )
                    .child(
                        div()
                            .absolute()
                            .right_0()
                            .bottom_0()
                            .opacity(1. - grown)
                            .children(face),
                    )
            } else {
                frame
                    .w(width)
                    .rounded(radius)
                    .child(
                        // How big it is, to keep it in the window when it's dragged.
                        canvas(
                            move |bounds: Bounds<Pixels>, _, _| drawn.set(bounds.size),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(content)
            }
            .into_any_element()
        };
        let editor = deferred(
            anchored()
                .anchor(Anchor::BottomRight)
                .position(corner)
                .snap_to_window()
                .child(boxed),
        )
        // Over the app's own menus and windows too.
        .with_priority(1);
        Some(
            // Taking no room in the app's own page.
            div()
                .absolute()
                .children(inspector)
                .child(editor)
                .into_any_element(),
        )
    }

    /// A brush, ringed by the theme being made.
    fn face(&mut self, cx: &mut Context<Self>) -> Div {
        let editor = self.editor.as_ref();
        let picture = editor.and_then(|e| self.circles.get(e.draft.theme(), e.appearance));
        div()
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            // Inside the border.
            .size(px(CIRCLE - 2.))
            .children(picture.map(|image| gpui_kit::img(image).size(px(CIRCLE - 10.))))
            .child(
                div()
                    .absolute()
                    .inset(px(9.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(cx.theme().background)
                    .text_color(cx.theme().foreground)
                    .child(icon::create().with_size(px(19.))),
            )
    }

    /// The editor as a circle that opens it again. It stretches under the pointer, or
    /// for the keyboard, to show the other buttons.
    fn minimized_circle(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let animates = !cx.reduce_motion();
        let now = cx.background_executor().now();
        let face = self.face(cx);
        let mut open = 0.;
        let mut named = false;
        let mut pointed = None;
        let mut picking = false;
        let mut focus = None;
        if let Some(editor) = &mut self.editor {
            let focused =
                window.last_input_was_keyboard() && editor.focus.contains_focused(window, cx);
            picking = editor.inspector.picking;
            let to = if editor.hovered || editor.tapped || focused || picking {
                1.
            } else {
                0.
            };
            match to > 0. {
                true => _ = editor.stretched.get_or_insert(now),
                false => editor.stretched = None,
            }
            editor.stretch.go(to, now, animates);
            if editor.stretch.moving(now) {
                window.request_animation_frame();
            }
            open = editor.stretch.at(now);
            // Without a pointer to ask with, every button is named.
            named = editor.tapped || focused;
            pointed = editor.pointed;
            focus = Some(editor.focus.clone());
        }
        let ring = cx.theme().ring;
        let spots = if open > 0. { Spot::ALL } else { &[] };
        let labels: Vec<_> = spots
            .iter()
            .enumerate()
            .filter(|(_, spot)| named || pointed == Some(**spot))
            .map(|(at, &spot)| {
                let bottom = CIRCLE - 1. + SPOT_START + (SPOT + SPOT_GAP) * at as f32;
                h_flex()
                    .absolute()
                    .right(px(CIRCLE + 8.))
                    .bottom(px(bottom))
                    .h(px(SPOT))
                    .opacity(open)
                    .child(
                        div()
                            .id(SharedString::from(format!(
                                "themespace-{}-name",
                                spot.name(false)
                            )))
                            // A finger may land on the name instead.
                            .occlude()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, window, cx| {
                                    this.press(spot, window, cx)
                                }),
                            )
                            .px_2()
                            .py(px(3.))
                            .rounded(cx.theme().radius)
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().popover)
                            .text_color(cx.theme().popover_foreground)
                            .text_xs()
                            .whitespace_nowrap()
                            .child(spot.name(picking))
                            .test_support(),
                    )
            })
            .collect();
        let buttons = (open > 0.).then(|| {
            v_flex()
                .flex_none()
                .flex_col_reverse()
                .pb(px(SPOT_START))
                .gap(px(SPOT_GAP))
                .opacity(open)
                .children(spots.iter().map(|&spot| {
                    div()
                        .id(SharedString::from(format!(
                            "themespace-{}-spot",
                            spot.name(false)
                        )))
                        .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                            if let Some(editor) = &mut this.editor {
                                match on {
                                    true => editor.pointed = Some(spot),
                                    false if editor.pointed == Some(spot) => editor.pointed = None,
                                    false => {}
                                }
                                cx.notify();
                            }
                        }))
                        .child(
                            Button::new(spot.name(false))
                                .icon(spot.icon())
                                .ghost()
                                .with_size(px(SPOT))
                                .rounded(px(SPOT / 2.))
                                .selected(spot == Spot::Inspect && picking)
                                .accessibility_label(spot.name(picking))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.press(spot, window, cx)
                                })),
                        )
                }))
        });
        let pill = div()
            .id("themespace-editor")
            .occlude()
            // The brush stays under the pointer, and comes first for the keyboard.
            .flex()
            .items_center()
            .flex_col_reverse()
            .w(px(CIRCLE))
            .h(px(CIRCLE + STRETCH * open))
            .overflow_hidden()
            .rounded_full()
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .shadow_lg()
            .when_some(focus, |d, focus| d.track_focus(&focus))
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if let Some(editor) = &mut this.editor {
                    editor.hovered = *hovered;
                    editor.tapped &= *hovered;
                    cx.notify();
                }
            }))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if let Some(editor) = &mut this.editor {
                    (editor.hovered, editor.tapped) = (false, false);
                    cx.notify();
                }
            }))
            .child(
                div()
                    .id("themespace-open-editor")
                    .role(Kind::Button)
                    .aria_label("Open theme editor")
                    .tab_index(0)
                    .flex_none()
                    .rounded_full()
                    .border_1()
                    .m(px(-1.))
                    .border_color(gpui_kit::transparent_black())
                    .focus_visible(|d| d.border_color(ring))
                    .cursor_pointer()
                    .child(face)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            let now = cx.background_executor().now();
                            if let Some(editor) = &mut this.editor {
                                editor.ready = editor.stretched.is_some_and(|start| {
                                    now.saturating_duration_since(start) >= TAP
                                });
                            }
                        }),
                    )
                    .on_click(cx.listener(
                        |this, event: &ClickEvent, _, cx| match &mut this.editor {
                            Some(editor) if !editor.ready && !event.is_keyboard() => {
                                editor.tapped = true;
                                cx.notify();
                            }
                            _ => this.set_view(View::Corner, cx),
                        },
                    ))
                    .test_support(),
            )
            .children(buttons)
            .test_support();
        // Outside the circle, which hides what doesn't fit in it.
        div().relative().child(pill).children(labels)
    }

    fn press(&mut self, spot: Spot, window: &Window, cx: &mut Context<Self>) {
        match spot {
            Spot::Open => self.set_view(View::Corner, cx),
            Spot::Inspect => self.toggle_inspect(window, cx),
            Spot::Expand => self.set_view(View::Full, cx),
            Spot::Close => self.cancel(cx),
        }
    }

    pub(super) fn set_view(&mut self, view: View, cx: &mut Context<Self>) {
        let animates = !cx.reduce_motion();
        let now = cx.background_executor().now();
        if let Some(editor) = &mut self.editor {
            let folding = matches!(
                (editor.view, view),
                (View::Minimized, View::Corner) | (View::Corner, View::Minimized)
            );
            editor.changing = (animates && folding).then_some(now);
            if view == View::Minimized {
                editor.stretch = Stretch::default();
                editor.hovered = false;
                editor.tapped = false;
                editor.pointed = None;
                editor.stretched = None;
            }
            if view == View::Full {
                // The page covers what it outlined.
                editor.inspector = Inspector::default();
            }
            editor.view = view;
        }
        cx.notify();
    }

    /// In the corner of the app's window.
    fn corner(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let bar = self.title_bar(cx);
        // Short enough to leave some of the app in view.
        let height =
            (window.viewport_size().height - px(MARGIN * 2. + 120.)).clamp(px(120.), px(460.));
        let content = v_flex()
            .px_4()
            .pt_2()
            .pb_2()
            .gap_1p5()
            .child(self.details(cx))
            .child(self.advanced_line(cx))
            .children(self.color_rows(cx));
        let scroll = self
            .editor
            .as_ref()
            .map(|e| e.scroll.clone())
            .unwrap_or_default();
        let body = div()
            .relative()
            .child(
                div()
                    .id("themespace-edit")
                    .max_h(height)
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(content),
            )
            .vertical_scrollbar(&scroll);
        v_flex()
            .child(div().px_3().py_2().child(bar))
            .child(
                div()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(body),
            )
            .child(
                div()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .px_4()
                    .py_2()
                    .child(self.save_line(cx)),
            )
    }

    /// Over the whole of the app's window, with room for every colour and a sample.
    fn full_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let screen = window.viewport_size();
        let width = (screen.width - px(MARGIN * 3.)).min(px(980.));
        let bar = self.title_bar(cx);
        let details = self.details(cx);
        let sample = self.sample(cx);
        let advanced = self.advanced_line(cx);
        let rows = self.color_rows(cx);
        let columns = if width < px(720.) {
            h_flex().flex_1().min_h_0().child(
                v_flex()
                    .id("themespace-edit")
                    .size_full()
                    .overflow_y_scrollbar()
                    .gap_1p5()
                    .child(details)
                    .child(sample)
                    .child(advanced)
                    .children(rows),
            )
        } else {
            h_flex()
                .flex_1()
                .min_h_0()
                .items_start()
                .gap(px(40.))
                .child(
                    v_flex()
                        .id("themespace-edit")
                        .flex_1()
                        .h_full()
                        .overflow_y_scrollbar()
                        .gap_2()
                        .child(details)
                        .child(sample),
                )
                .child(
                    v_flex().flex_1().h_full().gap_1p5().child(advanced).child(
                        v_flex()
                            .id("themespace-colors")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scrollbar()
                            .gap_1p5()
                            .children(rows),
                    ),
                )
        };
        h_flex().size_full().justify_center().child(
            v_flex()
                .w(width)
                .h_full()
                .py(px(MARGIN))
                .gap_3()
                .child(bar)
                .child(columns)
                .child(self.save_line(cx)),
        )
    }

    /// What it is, and the buttons for how much of the window it takes. Dragging it
    /// moves the editor.
    fn title_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let Some(editor) = &self.editor else {
            return h_flex().id("themespace-editor-bar");
        };
        let full = editor.view == View::Full;
        let picking = editor.inspector.picking;
        let (fill, fill_icon, fill_hint) = match full {
            true => (View::Corner, icon::shrink(), "Back to the corner"),
            false => (View::Full, icon::expand(), "Expand"),
        };
        // While it's being used, the inspector needs the room.
        let about = match (editor.inspector.selected, editor.inspector.uses.len()) {
            _ if picking => Some("Click something to find its color".to_owned()),
            (Some(shade), 1) => Some(format!("{} · 1 use", shade.label)),
            (Some(shade), uses) => Some(format!("{} · {uses} uses", shade.label)),
            _ => None,
        };
        let inspect = INSPECTS.then(|| {
            let (label, name, hint) = match picking {
                true => ("Stop", "Stop inspecting", "Go back to using the app"),
                false => ("Inspect", "Inspect", "Pick a color from the app"),
            };
            Button::new("themespace-inspect")
                .icon(icon::inspect())
                .label(label)
                .ghost()
                .small()
                .selected(picking)
                .tooltip(hint)
                .accessibility_label(name)
                .on_click(cx.listener(|this, _, window, cx| this.toggle_inspect(window, cx)))
        });
        let go = |view: View| cx.listener(move |this: &mut Self, _, _, cx| this.set_view(view, cx));
        let bar = h_flex()
            .id("themespace-editor-bar")
            .min_h(px(28.))
            .gap_2()
            .child(div().flex_1().min_w_0().truncate().map(|d| match about {
                Some(about) => d.child(status("themespace-inspecting", about)),
                None => d.child(heading(editor.title())),
            }))
            .child(
                h_flex()
                    .gap_1()
                    .children(inspect)
                    .child(
                        icon_button("themespace-fold", icon::down(), "Minimize", "Minimize")
                            .on_click(go(View::Minimized)),
                    )
                    .child(
                        icon_button("themespace-fill", fill_icon, fill_hint, fill_hint)
                            .on_click(go(fill)),
                    )
                    .child(
                        icon_button("themespace-close-editor", icon::close(), "Close", "Close")
                            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx))),
                    ),
            );
        if full {
            return bar;
        }
        bar.cursor_grab()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, _| {
                    if let Some(editor) = &mut this.editor {
                        editor.grabbed = Some((event.position, editor.moved));
                    }
                }),
            )
            .on_drag(Grip, |_, _, _, cx| cx.new(|_| Nothing))
            .on_drag_move::<Grip>(cx.listener(
                |this, event: &gpui_kit::DragMoveEvent<Grip>, window, cx| {
                    let Some(editor) = &mut this.editor else {
                        return;
                    };
                    let Some((start, from)) = editor.grabbed else {
                        return;
                    };
                    editor.moved = from + (event.event.position - start);
                    editor.clamp(window.viewport_size());
                    cx.notify();
                },
            ))
    }

    /// What the theme is called, which half is shown, and starting from an image.
    fn details(&self, cx: &mut Context<Self>) -> Div {
        let Some(editor) = &self.editor else {
            return div();
        };
        let halves = [
            (Appearance::Light, "Light", "Light colors"),
            (Appearance::Dark, "Dark", "Dark colors"),
        ]
        .into_iter()
        // A theme with one half has nothing to switch to.
        .filter(|(appearance, ..)| editor.draft.theme().palette(*appearance).is_some())
        .map(|(appearance, label, name)| {
            Button::new(SharedString::from(format!("themespace-edit-{label}")))
                .label(label)
                .accessibility_label(name)
                .ghost()
                .small()
                .selected(editor.appearance == appearance)
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(editor) = &mut this.editor {
                        editor.appearance = appearance;
                    }
                    this.show_colors(window, cx);
                }))
        })
        .collect::<Vec<_>>();
        v_flex()
            .gap_1p5()
            .children(self.say(cx))
            .child(line(
                "Name",
                Input::new(&self.name).aria_label("Name").w(px(220.)),
            ))
            .child(line("Appearance", h_flex().gap_0p5().children(halves)))
            .children(self.image_box(cx))
    }

    #[cfg(not(feature = "files"))]
    fn image_box(&self, _: &mut Context<Self>) -> Option<Div> {
        None
    }

    /// Takes the theme's colours from a picture, chosen or dropped.
    #[cfg(feature = "files")]
    fn image_box(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let editor = self.editor.as_ref()?;
        let busy = editor.image.is_some();
        let accent = cx.theme().ring;
        Some(
            card(cx)
                .id("themespace-image")
                .my_1()
                .p_3()
                .drag_over::<ExternalPaths>(move |d, _, _, _| d.border_2().border_color(accent))
                .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                    if let Some(path) = paths.paths().first() {
                        this.read_image(path.clone(), cx);
                    }
                }))
                .child(
                    h_flex()
                        .justify_between()
                        .gap_3()
                        .child(
                            v_flex()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("From an image"),
                                )
                                .child(quiet("It stays on this computer", cx)),
                        )
                        .child(
                            h_flex().gap_2().when(busy, |d| d.child(spinner())).child(
                                Button::new("themespace-choose-image")
                                    .icon(icon::image())
                                    .label("Choose image")
                                    .outline()
                                    .small()
                                    .disabled(busy)
                                    .on_click(cx.listener(|this, _, _, cx| this.choose_image(cx))),
                            ),
                        ),
                ),
        )
    }

    #[cfg(feature = "files")]
    fn choose_image(&mut self, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose image".into()),
        });
        self.message = None;
        let task = cx.spawn(async move |this, cx| {
            let path = match chosen.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                _ => None,
            };
            let _ = this.update(cx, |this, cx| match path {
                Some(path) => this.read_image(path, cx),
                None => {
                    if let Some(editor) = &mut this.editor {
                        editor.image = None;
                    }
                    cx.notify();
                }
            });
        });
        if let Some(editor) = &mut self.editor {
            editor.image = Some(task);
        }
        cx.notify();
    }

    #[cfg(feature = "files")]
    fn read_image(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let reading = cx.background_executor().spawn(async move {
            let unreadable =
                || themespace::Error("That file couldn't be opened. Choose another.".to_owned());
            let bytes = std::fs::read(&path).map_err(|_| unreadable())?;
            crate::files::image(&bytes)
        });
        let task = cx.spawn(async move |this, cx| {
            let pixels = reading.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let Some(editor) = &mut this.editor else {
                    return;
                };
                editor.image = None;
                match pixels.and_then(|pixels| editor.draft.use_image(&pixels)) {
                    Ok(()) => {
                        // A theme from a picture has both halves.
                        this.message = None;
                        this.show_colors(window, cx);
                    }
                    Err(error) => this.problem(error.to_string(), cx),
                }
            });
        });
        if let Some(editor) = &mut self.editor {
            editor.image = Some(task);
        }
        cx.notify();
    }

    fn advanced_line(&self, cx: &mut Context<Self>) -> Div {
        let advanced = self.editor.as_ref().is_some_and(|e| e.advanced);
        h_flex()
            .min_h(px(32.))
            .justify_between()
            .child(heading("Colors"))
            .child(
                Switch::new("themespace-advanced")
                    .checked(advanced)
                    .label("Advanced")
                    .accessibility_label("Advanced")
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        if let Some(editor) = &mut this.editor {
                            editor.advanced = *checked;
                        }
                        cx.notify();
                    })),
            )
    }

    /// What a colour is for. Clicking it shows where the app uses it.
    fn shade_name(&self, shade: &'static Shade, selected: bool, cx: &Context<Self>) -> AnyElement {
        let corner = self.editor.as_ref().is_some_and(|e| e.view == View::Corner);
        if !INSPECTS || !corner {
            return shade.label.into_any_element();
        }
        let hint = match selected {
            true => "Stop showing",
            false => "Show where it's used",
        };
        Button::new(SharedString::from(format!(
            "themespace-uses-{}",
            shade.name
        )))
        .label(shade.label)
        .text()
        .small()
        .text_color(cx.theme().foreground)
        .tooltip(hint)
        .accessibility_label(shade.label)
        .on_click(cx.listener(move |this, _, _, cx| this.select_shade(shade, cx)))
        .into_any_element()
    }

    /// In a row, puts it in the middle of what's in view.
    fn scroll_here(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let panel = cx.weak_entity();
        canvas(
            move |bounds: Bounds<Pixels>, window, cx| {
                window.defer(cx, move |_, cx| {
                    let _ = panel.update(cx, |this, cx| {
                        if let Some(editor) = &mut this.editor {
                            let scroll = &editor.scroll;
                            let middle = scroll.bounds().center().y;
                            let y = scroll.offset().y + middle - bounds.center().y;
                            let top = y.clamp(-scroll.max_offset().y, px(0.));
                            scroll.set_offset(point(px(0.), top));
                            editor.reveal = None;
                            cx.notify();
                        }
                    });
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }

    fn color_rows(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let Some(editor) = &self.editor else {
            return Vec::new();
        };
        let row = |(shade, picker, code): &(
            &'static Shade,
            Entity<ColorPickerState>,
            Entity<InputState>,
        )| {
            editor.draft.shade(shade, editor.appearance)?;
            let selected = editor.inspector.selected == Some(shade);
            let shown = line(
                self.shade_name(shade, selected, cx),
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .font_family(cx.theme().mono_font_family.clone())
                            .child(
                                Input::new(code)
                                    .aria_label(format!("{} code", shade.label))
                                    .small()
                                    .w(px(96.)),
                            ),
                    )
                    .child(
                        // A background's own colour would blend into the page.
                        div()
                            .border_1()
                            .border_color(cx.theme().muted_foreground)
                            .rounded(cx.theme().radius + px(1.))
                            .child(
                                ColorPicker::new(picker)
                                    .accessibility_label(format!("{} color", shade.label))
                                    .small(),
                            ),
                    ),
            );
            Some(
                shown
                    .relative()
                    .when(selected, |d| {
                        d.mx(px(-6.))
                            .px(px(6.))
                            .rounded(cx.theme().radius)
                            .bg(cx.theme().foreground.opacity(0.1))
                    })
                    .when(editor.reveal == Some(shade.name), |d| {
                        d.child(self.scroll_here(cx))
                    }),
            )
        };
        if editor.advanced {
            let mut rows = Vec::new();
            for group in GROUPS {
                rows.push(div().pt_2().child(heading(group.title)));
                rows.extend(
                    editor
                        .rows
                        .iter()
                        .filter(|(shade, ..)| group.shades.iter().any(|s| s.name == shade.name))
                        .filter_map(row),
                );
            }
            return rows;
        }
        ROLES
            .iter()
            .filter_map(|role| {
                editor
                    .rows
                    .iter()
                    .find(|(shade, ..)| shade.name == role.name())
            })
            .filter_map(row)
            .collect()
    }

    fn save_line(&self, cx: &mut Context<Self>) -> Div {
        let text = match self.editor.as_ref().is_some_and(|e| e.draft.is_edit()) {
            true => "Save changes",
            false => "Save theme",
        };
        h_flex()
            .justify_end()
            .gap_2()
            .child(
                Button::new("themespace-cancel-edit")
                    .label("Cancel")
                    .outline()
                    .on_click(cx.listener(|this, _, _, cx| this.cancel(cx))),
            )
            .child(
                Button::new("themespace-save")
                    .icon(icon::create())
                    .label(text)
                    .primary()
                    .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
            )
    }

    /// A bit of an app, for when the editor covers the real one.
    fn sample(&self, cx: &mut Context<Self>) -> Div {
        let Some(colors) = self.editor.as_ref().and_then(|e| e.colors()) else {
            return div();
        };
        let c = |color| crate::hsla(color);
        let code = [
            vec![("// how long a note takes to read", colors.syntax_comment)],
            vec![
                ("let ", colors.syntax_keyword),
                ("minutes", colors.foreground),
                (": ", colors.muted),
                ("u32", colors.syntax_type),
                (" = ", colors.muted),
                ("read", colors.syntax_function),
                ("(", colors.muted),
                ("\"today\"", colors.syntax_string),
                (", ", colors.muted),
                ("200", colors.syntax_number),
                (");", colors.muted),
            ],
        ]
        .map(|line| {
            h_flex().flex_wrap().children(
                line.into_iter()
                    .map(|(text, color)| div().text_color(c(color)).child(text)),
            )
        });
        let states = [
            (colors.success, "Success"),
            (colors.warning, "Warning"),
            (colors.error, "Error"),
            (colors.info, "Info"),
        ]
        .map(|(color, name)| {
            h_flex()
                .gap_1p5()
                .child(div().size(px(8.)).rounded_full().bg(c(color)))
                .child(name)
        });
        let radius = cx.theme().radius;
        v_flex()
            .gap_1p5()
            .child(h_flex().min_h(px(32.)).child(heading("Sample")))
            .child(
                v_flex()
                    .gap(px(10.))
                    .p_4()
                    .rounded(cx.theme().radius_lg)
                    .border_1()
                    .border_color(c(colors.border))
                    .bg(c(colors.surface))
                    .text_color(c(colors.foreground))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Weekly notes"),
                    )
                    .child("Text people read, on a panel.")
                    .child(
                        div()
                            .text_color(c(colors.muted))
                            .child("Quiet text, for what matters less."),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .px_3()
                                    .py_1()
                                    .rounded(radius)
                                    .bg(c(colors.accent_fill))
                                    .text_color(c(colors.accent_foreground))
                                    .child(icon::add())
                                    .child("New note"),
                            )
                            .child(
                                div()
                                    .px_3()
                                    .py_1()
                                    .rounded(radius)
                                    .border_1()
                                    .border_color(c(colors.border))
                                    .child("Share"),
                            )
                            .child(div().text_color(c(colors.accent)).child("A link")),
                    )
                    .child(
                        div()
                            .px(px(10.))
                            .py(px(7.))
                            .rounded(radius)
                            .border_1()
                            .border_color(c(colors.border))
                            .bg(c(colors.input))
                            .text_color(c(colors.muted))
                            .child("A text field"),
                    )
                    .child(h_flex().flex_wrap().gap_4().children(states))
                    .child(
                        v_flex()
                            .gap_1()
                            .p_3()
                            .rounded(radius)
                            .bg(c(colors.background))
                            .font_family(cx.theme().mono_font_family.clone())
                            .text_sm()
                            .children(code),
                    ),
            )
    }
}

/// What something is on the left, and what to do about it on the right.
fn line(label: impl IntoElement, control: impl IntoElement) -> Div {
    h_flex()
        .min_h(px(32.))
        .justify_between()
        .gap_3()
        .child(div().text_sm().child(label))
        .child(control)
}
