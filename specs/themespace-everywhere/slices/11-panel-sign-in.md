# 11 Signing in from an app's theme panel

**Unlocks:** the codes of your private themes work in the egui and GPUI panels, and in the
React panel when it runs in a desktop app. Asked for on 2026-12-19: "add this to
them and to the TS libraries", about desktop apps needing their own sign-in.

## Two ways, by where the app runs

| Where | How | What the app holds |
|---|---|---|
| A web page | A ThemeSpace window, where you send one theme (slice 10) | That theme. No token |
| A desktop app | A code you approve in your browser, as `themespace login` does | A token |

The React panel can't tell which it's in, as desktop shells often use `http`
addresses too. So the window is its default, and a desktop app says `signIn="code"`.
A website shouldn't: it would keep a token where its other scripts can read it.

## The panels, the same everywhere

- A code that opens nothing says "If it's one of your private themes, sign in to add
  it." with **Sign in**. Once signed in, the panel tries that code again by itself, once.
- Errors are in the normal text colour with a bar in the error colour, because many
  themes' error colour is too faint to read.
- Signing in opens the browser at `/device`, and always shows the code and the address
  as text, because a browser may not open. **Cancel** stops it. Denied, run out
  and unreachable each say so.
- While signed in, the page says "Signed in as <name>" with **Sign out**, on one line
  at every width. The name is asked for once, on signing in, and kept with the token.
  Signing out of one app leaves the others, and the CLI, signed in.
- The steps sit in a box of their own, apart from the themes.
- A sign-in that has ended says "Your ThemeSpace sign-in ended." with **Sign in**.
- With `online` off, none of it shows and nothing is requested.

## The token

- It's the kind the CLI gets, with client ID `themespace-panel`. It reads your saved
  themes and fonts and your name, and signs itself out. It can't change or publish
  anything. Only the hub's own sign-in can save themes (slice 14). A device is no longer told your email address.
- It isn't part of `Settings`, which apps copy, sync and share. Its `Debug` output
  hides it.
- **Each app signs in by itself** (decided 2026-12-22), as most apps do. While the
  browser is signed in, that's one approval per app. This keeps apps from sharing
  access by accident; it can't stop a program running as you from reading the files.
- **Rust:** `$XDG_CONFIG_HOME/themespace/apps/<program>.json` (default `~/.config` on
  every system), named after the running program and readable only by you. An app can
  name another file, or turn sign-in off.
- **It says which app it is**, in the device request's `scope`: the program's name in
  Rust, or what the app sets (`app_name`, and `appName` in React). The app picks that
  name itself, so `/device` says so and never relies on it. Without one it's "An app",
  and the CLI is always "The themespace command".
- It lasts 90 days from when it was last used. A browser's sign-in stays at 7.
- **React:** `localStorage`, under the provider's key plus `:login`. With `storageKey={null}`
  it lasts until the app closes.
- It's sent only to the server it came from, and never after a redirect.

## Signed-in apps

The account page lists every app and terminal that's signed in: its name, when it was
last used (to the hour) and when it signed in, with **Sign out** for each. `GET
/api/apps` and `DELETE /api/apps/<id>` serve it to the site itself only, and never
send a token. `auth_session.app` holds the name; it's empty for browsers, and only a
session that has one works as a token.

## The server

- `/device` speaks of "the app or terminal", as either may have shown the code, and
  says what it grants.
- `POST /api/auth/device/code`, `POST /api/auth/device/token`, `GET` and `DELETE
  /api/session`, `GET /api/codes/<code>` and, since 2026-12-22, `GET /api/library`
  answer other origins: `*`, no credentials, and only the headers they need. Cookies
  never count there. A desktop app's web page needs the library to show the account's
  themes; it takes only a token, which could already read them. No other route answers
  a preflight, and none that writes, which the Companion's guard depends on.

## Verify

- `test:api` and `test:production`: the list shows an app by name, only to its owner,
  and signing one out ends its token alone; a token lasts 90 days and a browser 7;
  a browser's session doesn't work as a token; a panel's token opens a private code and can't
  write; the routes above answer other origins, and `sign-in/email`, `device/approve`
  and writing to the library don't.
- Rust: `online` tests against a local server for every outcome, the file's
  permissions, and that a token goes to no other server. Panel tests in both
  toolkits: refused code, sign in, theme arrives, sign out.
- React: the walk-through in Chromium, both ways.
- One real run against a local production build, approving in a browser.
- Pictures of every new state in light and dark, with fresh eyes on them.
