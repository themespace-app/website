# themespace

Reads [ThemeSpace](https://themespace.app) themes and works out every colour
they define. Hundreds of themes come with it. It has no UI; for a ready-made
appearance panel, use `themespace-egui` or `themespace-gpui`.

```rust
use themespace::{Appearance, Settings, Theme};

// What someone chose in your app: save it with serde.
let mut settings = Settings::default();
settings.choose("nord");
settings.choose_for("rose-pine", Appearance::Light);
let colors = settings.colors(Appearance::Dark);
assert_eq!(colors.background.to_string(), "#2e3440");

// Every theme has a short code to share. Case and dashes don't matter.
let code = settings.code("nord").unwrap();
assert_eq!(Theme::by_code(code).unwrap().name, "Nord");

let saved = serde_json::to_string(&settings).unwrap();
assert_eq!(serde_json::from_str::<Settings>(&saved).unwrap(), settings);
```

`Theme::from_json` refuses what the website refuses, with a message you can
show. Theme files can come from anyone, so load them through it.

A theme with a light and a dark half is used for both. A dark-only one leaves
the light choice alone.

## Your own catalogue

An app offers everything ThemeSpace ships unless it installs a `Catalog` first. Build
one from ThemeSpace's themes, the app's own, or a file made by `themespace catalog`
from codes and links. Building the app then needs no network.

## Themes from the website

Without the `online` feature the library makes no network requests, and knows
only the codes in its catalogue. `Pasted` reads codes, links and JSON either way. With it, `online::by_code` and
`online::explore` ask themespace.app, and `online::saved` for the themes of a signed-in
account. They block, so call them off the UI
thread.

Private themes need their owner's sign-in: `online::SignIn` gets a code to approve
in a browser, and `online::Login` is what comes of it. Each app
signs in by itself and keeps it in its own file, `Login::file()` or one you name. Never put it in
`Settings`.

## Sharing with other apps

`hub::Hub` shares the themes someone made or added with their other apps on the
computer, and keeps the apps in a group in the same theme. Only `share` starts that;
call `sync` when `has_news` says another app changed something, and after changing the
settings yourself. `waiting` is a theme to show for now, while someone decides in the hub
whether to keep it: wear it, and don't save it. What the app last saw is part of `Settings`, so save them after each.
It has been tried on Linux only, and `Hub::folder()` is `None` elsewhere.

## Where the themes come from

The website's `web/lib/theme.ts` owns the format and the colour maths. The
files in `data/` and `tests/fixtures/` are written from it by
`npm run rust:fixtures` in `web/`; don't edit them.

Most themes are schemes from
[Tinted Theming](https://github.com/tinted-theming/schemes), under the MIT
license. The theme pictures follow [T3 Code](https://github.com/pingdotgg/t3code)'s,
also MIT. Include `THIRD_PARTY_NOTICES.md` with your app.
