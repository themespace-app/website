# 12 Offline apps, and a catalogue the developer chooses

**Unlocks:** an app can offer themes without ever contacting anyone, with exactly
the themes its developer picked, or go online for Explore and people's own themes.
Asked for on 2026-12-20: "Themespace should be able to work fully offline", "let
devs choose … They should decide the catalogue", "local by default", "share link",
"import themes from themespace links".

egui first, then GPUI (2026-12-21), then React with the new design (2026-12-22).

## The catalogue

- It's the developer's, and belongs to the app, not to `Settings` (which people
  save and sync). It's set once, before anything reads a theme.
- Built from any mix of: ThemeSpace's own 22, Tinted Theming's 425, shipped themes
  by code or ID, the app's own themes, and a catalogue file.
- The first theme is the app's default, and the first six are on the panel's main
  page (the developer can change how many). Nothing falls back to a ThemeSpace
  theme that isn't in it.
- Nothing set means everything ThemeSpace ships, as before.
- In React it's `createCatalog`, given to the provider. Tinted Theming's 425 load only
  when someone looks for more, so they come last, whatever the order. One of them by
  itself goes in a catalogue file.
- `themespace catalog <file> [themes...]` writes a catalogue file from codes,
  links, theme files and the sets `themespace` and `tinted`. The file remembers
  its list, so `themespace catalog <file>` alone fetches them again. It goes in the
  app's repository: builds read the file and don't need the network, and a theme that
  changed upstream shows up in review. A build script may run the command.

## Offline (the default) and online

The `online` Cargo feature is off unless the app asks for it, so an offline app has
no network code at all. An online app can still turn it off with `panel.online`. In
React it's a property, `online`, which is also off unless the app sets it.

On a website the React panel has no account (slice 11), so there the online column's
sign-in and account rows don't apply: the account button has only Export and Import, and
a private theme comes from a ThemeSpace window. With `signIn="code"` they all do.

| | Offline | Online |
|---|---|---|
| The catalogue, making, editing, files, JSON | Yes | Yes |
| Codes and links | The catalogue's; links that carry the theme | Any shared theme |
| Tabs | All, Added | All, Mine, Explore |
| Sign in, the account's themes | No | In the account menu, and in Mine |
| Export and import all your themes | Yes | Yes |
| Copy link, upload | No | Yes |

Local first, online too: "Add a theme" opens on the catalogue and asks nothing.
ThemeSpace is asked only when someone opens Explore, presses "Search ThemeSpace"
under a search in All, adds a code or link the app doesn't have, or signs in. Mine
asks for the account's themes when it's opened while signed in. So All no longer
includes published themes (slice 10 had them for a few hours).

With nothing in the catalogue beyond the main page and no online, "Add theme" goes
straight to Import.

## Mine

The themes in this app, then the account's other themes. Signed out it offers "Sign
in to see your ThemeSpace themes". Using an account's theme adds it to the app with
its code. The app can't change the account (slice 11's token only reads).

Signing in is also on the panel itself, so nobody has to find it in "Add a theme"
(asked for on 2026-12-20). It sits in a round account button beside "Create theme"
and "Add theme" instead of a row of its own (2026-12-21). Signed out the button shows
a person; signed in, the first letter of the account's name. Its menu says whose
account it is, opens Mine as "Themes in your account", and signs out (last, apart from the rest); signed out it offers "Sign
in to ThemeSpace". With no account to sign in to, the button shows three dots. Showing it asks nothing of ThemeSpace: the name is kept with the sign-in, and
there's no picture until the website gives one with it. While a sign-in is under way
the code, "Open browser", "Copy link" and "Cancel" show above the themes, since a
menu closes when the person goes to their browser.

## Export and import all

The account menu also has "Export your themes" and "Import themes", which work
offline, so offline or with sign-in turned off the button is still there with just
these. Export writes the themes made or added in this app to one file in the
catalogue format `themespace catalog` writes (`{"themes": [{"code", "theme"}]}`, plus
`"private"` for a private one), so a developer can also ship it as a catalogue.
Without the `files` feature it's copied as JSON instead. Import takes that file, a
list of themes, or one theme, through the menu or anywhere Import takes a file or
JSON. It adds them without changing which theme is in use; one with the ID of a theme
already here replaces it if it's the same theme by name and author, and gets an ID of
its own otherwise, as adding one theme does. Nothing goes to the account: uploading is
still one theme at a time, through the browser.

## Links

- **Copy link** gives `<server>/themes/<code>`, for themes with a code that others
  can open. A private theme gets none.
- **Import** takes a code or a link: `/themes/<code>`, `/themes/preset-<ID>`,
  `/themes/<published ID>` and `/#share=<theme>`, which carries the whole theme. A
  pasted address is never requested: only the code or ID in it is used, with the
  app's own server.

## Upload

A theme made in an app stays there until its owner chooses "Upload to ThemeSpace".
That opens the website with the theme in the link's `#share=` part, which browsers
don't send to the server. The Studio loads it, and saving or publishing it there is
the person's choice. So the app needs no permission to write.

## Not in this slice

Saving back by itself, and settling edits made in two places (slice 07). Collections
that people make.

## Verify

- Core: catalogues as values; an export reads back as the same themes, and as a
  catalogue; one test binary per installed catalogue; every link
  shape; a link that's copied can be imported; a `#share=` link made in Rust is read by
  the website's own code, and the other way round.
- egui, GPUI and React: opening "Add a theme" asks nothing; offline, every feature works and
  nothing is asked; a 3-theme app shows those 3 only; Mine signed in and out;
  exporting, removing and importing gives the same themes back.
- CLI: a file made from a mix, made again, and a missing code, against a local server.
