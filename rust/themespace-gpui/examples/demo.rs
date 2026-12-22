//! A made-up notes app's settings, built with gpui-kit's own, with the panel as
//! one of the pages. `cargo run --features online --example demo`. Changes last
//! until it closes.
//!
//! `THEMESPACE_SERVER=http://localhost:5173` uses a ThemeSpace of your own, and keeps
//! that sign-in apart from your real one.
use gpui_kit::{
    App, AppContext as _, Bounds, Context, Entity, Global, IntoElement, ParentElement as _, Render,
    Styled as _, Window, WindowBounds, WindowOptions,
    component::{
        ActiveTheme as _, IconName, Root,
        group_box::GroupBoxVariant,
        setting::{SelectIndex, SettingField, SettingGroup, SettingItem, SettingPage, Settings},
    },
    div, px, size,
};
use themespace_gpui::{AppearancePanel, apply, follow_system, themespace};

/// The made-up settings, by name.
#[derive(Default)]
struct Off(Vec<&'static str>);
impl Global for Off {}

struct Demo(Entity<AppearancePanel>);

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = self.0.clone();
        // The editor stays over every page while someone makes a theme.
        let editor = AppearancePanel::over_every_page(&self.0, window, cx);
        // This is all the panel needs.
        let appearance =
            SettingGroup::new()
                .variant(GroupBoxVariant::Normal)
                .item(SettingItem::render(move |_, _, _| {
                    div().w_full().max_w(px(720.)).child(panel.clone())
                }));
        let general = SettingGroup::new()
            .item(row("Open at login", "Start Notes with the computer."))
            .item(row("Check spelling", "Underline mistakes as you type."))
            .item(row("Early updates", "Get new versions before others."));
        let notifications = SettingGroup::new()
            .item(row("Reminders", "When a note is due."))
            .item(row("Mentions", "When someone names you in a note."))
            .item(row("Sounds", "Play one with each notification."));
        let notes = SettingGroup::new()
            .item(row("Groceries", "Oat milk, lemons, the good bread."))
            .item(row("Weekly review", "What went well, what to drop."))
            .item(row("Ideas", "A theme with the colours of a pear."));
        let about = SettingGroup::new().item(SettingItem::render(
            |_, _, _| "Notes 1.0, an example app. Only Appearance does something.",
        ));
        let page = |name, icon: IconName, group| {
            SettingPage::new(name)
                .icon(icon)
                .resettable(false)
                .group(group)
        };
        div()
            .size_full()
            .bg(cx.theme().background)
            .child(editor)
            .child(
                Settings::new("settings")
                    .sidebar_width(px(220.))
                    .with_group_variant(GroupBoxVariant::Outline)
                    .default_selected_index(SelectIndex {
                        page_ix: 2,
                        group_ix: None,
                    })
                    .page(page("All notes", IconName::Inbox, notes))
                    .page(page("General", IconName::Settings, general))
                    .page(page("Appearance", IconName::Palette, appearance))
                    .page(page("Notifications", IconName::Bell, notifications))
                    .page(page("About", IconName::Info, about)),
            )
    }
}

fn row(name: &'static str, about: &'static str) -> SettingItem {
    let field = SettingField::switch(
        move |cx| !cx.global::<Off>().0.contains(&name),
        move |on, cx| {
            let off = &mut cx.global_mut::<Off>().0;
            off.retain(|n| *n != name);
            if !on {
                off.push(name);
            }
        },
    );
    SettingItem::new(name, field).description(about)
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            cx.set_global(Off::default());
            apply(themespace::Settings::default(), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1080.), px(780.)),
                    cx,
                ))),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                follow_system(window, cx);
                let panel = cx.new(|cx| {
                    let mut panel = AppearancePanel::new(window, cx);
                    panel.app_name = "Notes for GPUI".to_owned();
                    if let Ok(server) = std::env::var("THEMESPACE_SERVER") {
                        panel.server = server;
                        let file = std::env::temp_dir().join("themespace-demo-sign-in.json");
                        panel.login_file = Some(file);
                    }
                    panel
                });
                let demo = cx.new(|_| Demo(panel));
                cx.new(|cx| Root::new(demo, window, cx))
            })
            .detach();
        });
}
