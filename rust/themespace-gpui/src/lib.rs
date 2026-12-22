#![doc = include_str!("../README.md")]

mod config;
#[cfg(feature = "files")]
mod files;
mod icon;
#[cfg(feature = "inspect")]
mod inspect;
#[cfg(not(feature = "inspect"))]
#[path = "no_inspect.rs"]
mod inspect;
mod panel;
mod picture;

use std::rc::Rc;

use gpui_kit::{
    App, Global, Hsla, Window, WindowAppearance,
    component::{Theme as KitTheme, ThemeMode},
    rgb,
};
use themespace::{Appearance, Color, Settings};

pub use config::theme_config;
pub use panel::{AppearancePanel, Changed};
pub use themespace;

pub(crate) struct Current {
    settings: Settings,
    system_is_dark: bool,
}
impl Global for Current {}

pub fn hsla(color: Color) -> Hsla {
    rgb(color.to_u32()).into()
}

/// What the app is using now. Call [`apply`] first.
pub fn settings(cx: &App) -> &Settings {
    &cx.global::<Current>().settings
}

/// Puts a theme on the whole app. Call it once after `gpui_kit::init`, and
/// again if the app changes the settings itself. The panel does it for you.
pub fn apply(settings: Settings, cx: &mut App) {
    let system_is_dark = match cx.try_global::<Current>() {
        Some(current) => current.system_is_dark,
        None => is_dark(cx.window_appearance()),
    };
    set(
        Current {
            settings,
            system_is_dark,
        },
        cx,
    );
}

/// Keeps "System" in step with the computer. Call it once for each window.
pub fn follow_system(window: &mut Window, cx: &mut App) {
    fn sync(window: &mut Window, cx: &mut App) {
        let system_is_dark = is_dark(window.appearance());
        let current = cx.global::<Current>();
        if current.system_is_dark != system_is_dark {
            let settings = current.settings.clone();
            set(
                Current {
                    settings,
                    system_is_dark,
                },
                cx,
            );
        }
    }
    sync(window, cx);
    window.observe_window_appearance(sync).detach();
}

fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

fn set(current: Current, cx: &mut App) {
    let (settings, dark) = (current.settings.clone(), current.system_is_dark);
    cx.set_global(current);
    put_on(&settings, dark, cx);
}

/// What the computer is set to, whatever the app wears.
pub(crate) fn system_is_dark(cx: &App) -> bool {
    cx.global::<Current>().system_is_dark
}

/// Shows `worn` without making it what the app uses, for a theme being made or tried.
/// [`apply`] puts the real one back.
pub(crate) fn wear(worn: &Settings, cx: &mut App) {
    put_on(worn, system_is_dark(cx), cx);
}

fn put_on(settings: &Settings, system_is_dark: bool, cx: &mut App) {
    let appearance = settings.appearance(system_is_dark);
    let installed = cx.text_system().all_font_names();
    let config = |appearance| {
        Rc::new(theme_config(
            &settings.worn(appearance),
            appearance,
            &installed,
        ))
    };
    let (light, dark) = (config(Appearance::Light), config(Appearance::Dark));
    KitTheme::update(cx, |kit| {
        kit.light_theme = light;
        kit.dark_theme = dark;
    });
    let mode = match appearance {
        Appearance::Dark => ThemeMode::Dark,
        Appearance::Light => ThemeMode::Light,
    };
    KitTheme::change(mode, None, cx);
}
