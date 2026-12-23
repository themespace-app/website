# themespace-gpui

[ThemeSpace](https://themespace.app) themes for GPUI apps built with
[gpui-kit](https://gpui-kit.com) 1, and an appearance panel you can drop into
your settings.

```rust,no_run
use gpui_kit::{App, AppContext as _, Entity, Window};
use themespace_gpui::{AppearancePanel, Changed, themespace::Settings};

fn start(saved: Option<Settings>, cx: &mut App) {
    gpui_kit::init(cx);
    themespace_gpui::apply(saved.unwrap_or_default(), cx);
}

// Once for each window, so "System" follows the computer:
//     themespace_gpui::follow_system(window, cx);

fn panel(window: &mut Window, cx: &mut App) -> Entity<AppearancePanel> {
    let panel = cx.new(|cx| AppearancePanel::new(window, cx));
    cx.subscribe(&panel, |_, _: &Changed, cx| {
        // It's already on screen. Save this with serde:
        let _settings = themespace_gpui::settings(cx);
    })
    .detach();
    panel
}

// In your window's root view, after your pages:
//     .child(AppearancePanel::over_every_page(&panel, window, cx))
```

The panel shows the catalogue's first six themes and the ones someone added or is
using. "Add theme" opens the rest, and "Import" there takes a theme's code or link,
a file or pasted JSON. The app wears one from JSON at once, and a code or link shows
the theme first; either way nothing is saved until someone presses **Keep** or
**Add**. "Create theme" starts from the theme in use or an image, and
the whole app wears the new theme until it's saved or cancelled.

The editor sits in the bottom right corner, and `over_every_page` keeps it there
while people visit your other pages to see the theme. It does the same for the bar
that keeps a theme they're trying. The editor can be dragged, fill
the window, or be minimized to a brush in the corner. Without `over_every_page` it shows only on your settings page.

**Inspect** lets people click something in your app to find its colour. It's off
until you ask for it, because it needs GPUI's `bench-support` feature, the only one
that lets an app read what it drew. That adds GPUI's profiler, which times each
task, and a benchmark library to your build:

```toml
themespace-gpui = { version = "0.1", features = ["inspect"] }
```

It finds text, icons, backgrounds, borders and underlines in a colour of the theme,
but not shapes drawn as paths, such as charts.

## Your catalogue

You decide which themes your app offers. Without a catalogue it's everything
ThemeSpace ships. Install one before anything else uses a theme:

```rust,no_run
use themespace_gpui::themespace::Catalog;

Catalog::pick(&["nord", "dracula"]) // some of the ones ThemeSpace ships
    .expect("they're in it")
    .with(Catalog::tinted()) // hundreds from Tinted Theming
    .install();
```

Your own themes, and published ones by code or link, go in a file you keep in your
repository. `themespace catalog themes.json ./brand.theme.json KQMX-HTZR` writes it,
`themespace catalog themes.json` fetches them again, and
`Catalog::from_json(include_str!("themes.json"))` reads it. Building your app needs no
network.

The first theme is the one people start with.

## Offline and online

Out of the box nothing here uses the network; there's no code for it. The `online`
feature adds Explore, codes and links from themespace.app, the themes of the person's
own account, links to share, and uploading:

```toml
themespace-gpui = { version = "0.1", features = ["online"] }
```

Even then the app asks for nothing until someone opens one of those. A theme someone
makes stays in your app's settings. "Upload to ThemeSpace" opens the website with it,
where they choose to save or publish it. Set `online` to `false` to turn all of it
off while the app runs.

Themes come in by code, pasted JSON, or a file chosen with GPUI's own file window
or dropped on the panel. The `files` feature adds making a theme from an image,
which stays on the computer.

The account button beside "Add theme" exports every theme someone made or added to
one file, in the same format as `themespace catalog`, and imports such a file again.
That works offline too. Online, it's also where they sign in.

The code of a private theme opens once its owner signs in to ThemeSpace in their
browser. That sign-in is your app's alone, and can only read their saved themes,
fonts and name. They see your app as its program's name when they approve it and
in their account, so set `app_name` to its real one. `login_file` is where the
sign-in is kept; set it to `None` to never ask.

## Sharing with other apps

On Linux, people can share the themes they make or add with their other apps that use
ThemeSpace, under **Other apps**. They can also group apps, which then change theme
together. It's off until they turn it on in each app, and it works offline: the themes
are in a folder of their own on the computer (`$XDG_DATA_HOME/themespace`).

The panel does this by itself, on any page, for as long as it exists. So make it when
your app starts, keep it, and save on every `Changed`. Those also come when another app
changed something. A theme someone tries from ThemeSpace's hub shows without a save, until
they accept it there. Set `app_name` to what people call your app, and `hub` to `None` to
leave sharing out.

Most themes are from
[Tinted Theming](https://github.com/tinted-theming/schemes), and the layout
follows [T3 Code](https://github.com/pingdotgg/t3code). Include the `themespace`
crate's `THIRD_PARTY_NOTICES.md` with your app.

Set `modes`, `themes`, `library` or `sliders` to `false` to leave that part of
the panel out. Every gpui-kit component picks up the theme by itself; read
`cx.theme()` for your own elements.

A theme's fonts are used when they're installed, and the app's own otherwise.
gpui-kit has no app-wide spacing or single transition time, so a theme's
spacing and motion aren't applied. "Menu opacity" makes menus see-through; what's
behind them isn't blurred.

To use a GPUI app without gpui-kit, take the colours from the `themespace`
crate directly.

Try it, from this folder: `cargo run --features online --example demo`
