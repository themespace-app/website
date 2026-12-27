# themespace

Put a ThemeSpace theme on your apps with one command, and take it back with
another.

```sh
themespace apply nord --app ghostty,bat   # just these
themespace apply nord                     # pick from the apps it finds
themespace apply nord --all               # every app it finds
themespace apply SHJLK --app bat          # a theme's code, from themespace.app
themespace apply mine.theme.json --app zed --mode dark
themespace apply nord --app bat --dry-run # show, change nothing
themespace status                         # which theme each app wears
themespace undo --app bat                 # take bat's last theme back
themespace undo                           # take the last apply back
```

## Principles

**Only the apps you pick.** With no app named it lists what it found and you
choose; nothing is picked to start with. Every app takes `--all`, and `--yes`
never widens the choice: without `--app` or `--all` it's refused.

**It asks first.** Apply lists every file it would create or change and every
program it would run, then waits for a yes.

**Your settings stay yours.** One value, or the app's colors, change in place; comments, order, and
spacing don't. A linked config stays linked, and a file keeps its permissions.
A settings file it can't read is left alone.

**Undo gives back every byte.** What was there is saved, privately, before
anything changes. If an app fails part way, its files go back at once. A file
you've edited since is never overwritten; undo says which it left.

**Only apps it has been tried on.** Each one is driven for real by the tests:
Ghostty, VS Code, bat, and tmux load the theme themselves. Zed has no headless
mode, so its settings and theme file are checked instead. The others were each
tried by hand in the real app, and the tests check their files.

**Open apps change too, wherever they can.** What an open one does with a theme was
measured in the real app, and is in `rust/themespace-cli/data/behavior.json`. Most show
it at once. After `apply`, one that doesn't has a line that says when it will.

**The same exports.** Theme files are byte for byte what the website makes.

## Signing in

`themespace login` shows a code and opens themespace.app, where you check the
code and approve it. No password goes through the terminal. The sign-in can
read your saved themes and nothing else: it can't change or publish them, or
touch your account. It's kept in `~/.config/themespace/auth.json`, readable
only by you, and ends after 90 days without use or with `themespace logout`.
Your account page on the website lists it with every other signed-in app, and can sign
each one out.

## Themes for your own app

`themespace catalog <file> [themes...]` writes the themes an app with a ThemeSpace
panel offers: codes, links, `.json` files, and the sets `themespace` and `tinted`.
Keep the file in your repository and building the app needs no network. Without
themes it fetches the ones listed in the file again and says what changed. If one
can't be found, nothing is written.

```sh
themespace catalog themes.json ./brand.theme.json KQMX-HTZR nord
themespace catalog themes.json
```

## The hub

`themespace hub` opens a window with every app that shares its themes on this computer.
Drop one app on another and they change theme together from then on; drag it off to take
it out. **Themes** holds every theme: put one on a group or app and it shows there at once,
but it isn't saved until you accept it, for light, dark or both. Reject it, or close the hub, and the app goes back.
**Preview** shows a theme on the hub alone. An app is there once someone turns on
**Share themes** in its own appearance settings.

**Apps** adds Ghostty, VS Code, Zed, kitty, Neovim and others it finds on the computer. Nothing changes in them until you give
them a theme and accept it, and **Use its own theme** or **Take off the hub** puts their
settings back as they were. They change only while the hub is open, and catch up when it
opens. This is apart from `apply`: `undo` and `status` don't cover it.

**Looks** keeps the whole board: every group and what it wears. Save one, and later put it on to
change everything at once. Undo takes it all back.

**History** lists what changed, in the hub or in an app, also while the hub was closed, with a ring
around where you are. **Undo to here** moves you down the list, and what you undid stays above,
faded, until you redo it or change something else. **Undo this change** undoes just one, if the
app or group hasn't changed again since. It keeps the last 50.

The round picture at the foot of the sidebar is your ThemeSpace account. Sign in there and the
themes in your apps are saved to it privately, and the account's themes come to your apps,
for as long as the hub is open. Nothing is ever deleted by it, and a theme that changed on both
sides waits for you to choose. This sign-in is apart from `themespace login`. **Export** and
**Import** keep your themes in a file, with no account.

Signed out, the hub sends nothing anywhere, and no app needs it. It works on Linux only for
now, and needs a desktop.

## For programs

`--json` prints JSON instead of text, for tools such as hashstack that show
the plan themselves. Nobody is there to answer, so `apply` and `undo` take it
only with `--dry-run` or `--yes`.

- `apps --json`: `[{ id, name, found }]`
- `status --json`: `[{ id, name, found, theme?, mode?, at? }]`
- `apply … --dry-run --json`:
  `{ theme, mode, changes: [{ app, path, action, summary }], runs: [{ app, why }], problems: [{ app, message }] }`,
  with one change per file and `action` `"create"` or `"change"`.
- `apply … --yes --json`: `{ theme, mode, apps: [{ app, ok, message?, note? }] }`
- `login --json`: one line `{ code, url, expiresIn }` straight away, then one
  line `{ outcome, name? }` when it's `approved`, `denied` or `expired`
- `whoami --json`: `{ signedIn, name? }`
- `catalog … --json`: `{ file, written, themes, changed, gone }`, with themes by name
- `undo … --dry-run --json`: `{ changes: [...], runs: [...] }`, with
  `action` `"restore"`, `"remove"` or `"keep"` (changed since, left alone).

These shapes are tested; changing one is a breaking change.

## Develop

The program is Rust, in `rust/themespace-cli`. These tests run it from outside.

```sh
npm ci
npm test                          # in throwaway homes, never yours
THEMESPACE_TEST_VSCODE=1 npm test # also installs into a throwaway VS Code
```

Unit tests are beside the code: `cargo test -p themespace-cli` in `rust`. The website owns
the theme files; after changing one there, run `npm run rust:fixtures` in `web`.

It isn't published. Install it from here with `cargo install --path rust/themespace-cli`.
