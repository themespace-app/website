# themespace-egui

[ThemeSpace](https://themespace.app) themes for egui, and an appearance panel
you can drop into your settings.

```rust
use themespace_egui::{AppearancePanel, apply, themespace::Settings};

struct App {
    settings: Settings, // save and load it with serde
    panel: AppearancePanel,
}

impl App {
    fn new(ctx: &egui::Context, settings: Settings) -> Self {
        apply(ctx, &settings);
        Self { settings, panel: AppearancePanel::default() }
    }
    fn settings_page(&mut self, ui: &mut egui::Ui) {
        if self.panel.show(ui, &mut self.settings) {
            // Something changed and is already on screen. Save `self.settings`.
        }
    }
    /// Every frame, after your pages.
    fn over_every_page(&mut self, ui: &mut egui::Ui) {
        if self.panel.show_editor(ui, &mut self.settings) {
            // Someone saved or kept a theme. Save `self.settings`.
        }
    }
}
```

The panel shows the catalogue's first six themes and the ones someone added or is
using. "Add theme" opens the rest, and "Import" there takes a theme's code or link,
a file or pasted JSON. The app wears one from JSON at once, and a code or link shows
the theme first; either way nothing is saved until someone presses **Keep** or
**Add**. "Create theme" starts from the theme in use or an image, and
the whole app wears the new theme until it's saved or cancelled.

The editor sits in the bottom right corner, and `show_editor` keeps it there while
people visit your other pages to see the theme. It does the same for the bar that
keeps a theme they're trying. It can fill the window, or be
minimized to a brush in the corner. **Inspect** lets them click something in your app to find its colour. That
works for anything egui draws in a colour of the theme. Without `show_editor` the
editor closes up when your settings page does, and is there again when it returns.

Set `popup` to `false` to have both take the panel's place instead.

## Your catalogue

You decide which themes your app offers. Without a catalogue it's everything
ThemeSpace ships. Install one before anything else uses a theme:

```rust
use themespace_egui::themespace::Catalog;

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
themespace-egui = { version = "0.1", features = ["online"] }
```

Even then the app asks for nothing until someone opens one of those. A theme someone
makes stays in your app's settings. "Upload to ThemeSpace" opens the website with it,
where they choose to save or publish it. Set `online` to `false` to turn all of it
off while the app runs.

The `files` feature adds the file window and reading images, which stay on the
computer. Without it, themes still come in by code and JSON. Files can also be
dropped on the window, except on Wayland, where winit doesn't support that yet.

The account button beside "Add theme" exports every theme someone made or added to
one file, in the same format as `themespace catalog`, and imports such a file again.
That works offline too. Online, it's also where they sign in.

The code of a private theme opens once its owner signs in to ThemeSpace in their
browser. That sign-in is your app's alone, and can only read their saved themes,
fonts and name. They see your app as its program's name when they approve it and
in their account, so set `app_name` to its real one. `login_file` is where the
sign-in is kept; set it to `None` to never ask. The panel opens pages and copies codes and links through
egui, so in eframe keep the `links` and `clipboard` features on (they are by
default).

## Sharing with other apps

On Linux, people can share the themes they make or add with their other apps that use
ThemeSpace, under **Other apps**. They can also group apps, which then change theme
together. It's off until they turn it on in each app, and it works offline: the themes
are in a folder of their own on the computer (`$XDG_DATA_HOME/themespace`).

The panel does this by itself, on any page, if you call `show_editor` every frame. Save
the settings whenever that or `show` returns `true`, which is also when another app
changed something. A theme someone tries from ThemeSpace's hub shows without a save, until
they accept it there. Set `app_name` to what people call your app, and `hub` to `None` to
leave sharing out.

Most themes are from
[Tinted Theming](https://github.com/tinted-theming/schemes), and the layout
follows [T3 Code](https://github.com/pingdotgg/t3code). Include the `themespace`
crate's `THIRD_PARTY_NOTICES.md` with your app.

Set `modes`, `themes`, `library` or `sliders` to `false` to leave that part of
the panel out. To theme your own widgets, use
`settings.colors(appearance)` with `color32`.

egui draws only fonts an app has loaded, so a theme's font names are not
applied: load the files yourself, using the names in
`settings.worn(appearance).fonts`. The panel's headings are bolder with a font
that has weights, such as [the example's Inter](examples/fonts).

"Menu opacity" makes menus see-through; egui can't blur what's behind them.

Try it: `cargo run -p themespace-egui --features online --example demo`
