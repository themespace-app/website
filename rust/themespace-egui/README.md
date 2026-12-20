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
}
```

The panel shows six themes and the ones someone added or is using. "Add theme"
opens the rest: every theme that comes with the library, the person's own, and
what's published on themespace.app. "Import" there takes a theme's code, a file
or pasted JSON. "Create theme" starts from the theme in use or an image, and the
whole app wears the new theme until it's saved or cancelled.

Both open in windows over your app. Set `popup` to `false` to have them take the
panel's place instead.

Opening "Add theme" asks themespace.app for the published themes, and so does
entering a code the library doesn't have. Nothing is sent before that. Set
`online` to `false` to turn both off, or build without the crate's `online`
feature to leave the network code out.

The `files` feature adds the file window and reading images, which stay on the
computer. Without it, themes still come in by code and JSON. Files can also be
dropped on the window, except on Wayland, where winit doesn't support that yet.

The code of a private theme opens once its owner signs in to ThemeSpace in their
browser. That sign-in is shared with the `themespace` command and every other app
with this panel on the computer, and can only read their saved themes, fonts and
name. Set `login_file` to another file to keep your app's sign-in apart, or to
`None` to never ask.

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

Try it: `cargo run -p themespace-egui --example demo`
