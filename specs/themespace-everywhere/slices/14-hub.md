# 14 The hub: one place on a computer that connects apps, the browser and ThemeSpace

From the conversation of 2026-12-22: "it talks to the extension, it talks to the local apps …
we use it as a middle man". Step 1 below is built; the rest is a plan.

```
            themespace.app
                  ↕
Companion   ↔   the hub   ↔   desktop apps
```

## Rules

- **Apps never need it.** Without it, everything works as it does now.
- **An app with `online` off never contacts ThemeSpace.** The hub does only if the person
  signs in to it, and signing in says that themes from every connected app will sync.
- **Nothing is installed without asking.** The suggestion is one line in Import, can be
  dismissed for good, and a developer can turn it off.
- **Themes are shared. Which one is in use isn't**, unless apps are grouped.

## What it is

- **A folder** each app reads and watches: the shared themes, the apps that are connected,
  their groups, and (step 2) a place to leave a theme for one app. egui and GPUI
  apps need no code for this.
- **The `themespace` program** (slice 16), run as `themespace hub`: one thing to install,
  update and remove. The browser starts it to talk to the Companion, and the system starts
  it for `themespace://` links.
  It isn't always running, so syncing with an account happens while the browser or a
  connected app is open.

## Getting it

| Where the app came from | How |
|---|---|
| .deb, .rpm, Arch, Homebrew, winget | A recommended dependency |
| An installer, .dmg or AppImage | Bundled; **Connect** copies it to the person's own folder |
| Flatpak, Snap | **Get the hub** opens the download, if the app can then reach the folder |
| The Mac App Store | Probably never; no suggestion |

There's one copy, and a newer one replaces it. An app's uninstaller removes the app from
it, and it drops apps whose program is gone each time it runs. The last app out removes a
bundled hub. One the person installed stays.

## Trying and saving from the browser

The Companion asks the hub which apps are connected, and offers **Try in <app>**, **Save to
hub** and **Copy for app**. An app that isn't open is opened. A theme that arrives shows its
card first (slice 13), since any website can open a `themespace://` link.

## Sharing, step 1

In the panel, **Other apps** opens a switch, **Share themes**, then lists the other apps that
share and their groups. It's off until someone turns it on, and until then the folder isn't
made or read. A developer leaves it out with `hub = None`.

- The folder is `$XDG_DATA_HOME/themespace`, for the person only. `hub.json` in it holds the
  apps and what each wears, the themes, and the groups. It's replaced whole, under a lock, and
  apps look at its date twice a second.
- **What an app last saw is kept in that app's own settings**, not in the folder. So an app
  that lost its settings gets every theme back, and never looks like it deleted them all. A
  folder that was deleted or replaced counts as a new one, and deletes nothing.
- A theme made, changed or removed in one app is in all of them. One that's removed stays on
  any app wearing it. One changed in two places at once asks which to
  keep, this app's or the other's. The code a theme gets when it's saved online isn't a change. One changed here and removed there stays.
- Two different themes with one ID both stay; the newcomer gets an ID of its own.
- An app's catalogue wins over a shared theme with the same ID.
- Turning sharing off leaves every theme where it is.
- What a version can't read it leaves as it was, and a file from a newer version alone.
- What an app changes in its settings by itself, such as from a theme menu of its own, is
  shared as what the panel changes is.
- An app only takes part while it's running, and an egui app while it calls `show_editor`.

## Groups

- **Changing the theme in one app changes it in all of its group.** System, Light or Dark
  stays each app's own, and so do the sliders.
- There can be many groups. One has a pair, a light theme and a dark one, and may have a name.
  Without one it's called by its apps.
- **In an app's panel**, each other app has **Group** and each group has **Join**. The app
  whose panel it is takes the other's pair. **Leave group** keeps what it wears.
- **A group of one is no group.** When the second-last app leaves or is gone, it ends, and the
  last keeps what it wears.
- **Who is in which group is in the folder**, so one app can put another in a group. That app
  follows when it next looks, or next opens.
- An app whose theme changed while it couldn't reach the others leaves its group and keeps its
  theme, if the group's changed too. It says so. Nothing asks which to keep.
- **An app alone can be given a theme too**, by changing what the folder says it wears. It takes
  that when it next looks, unless its own changed meanwhile; then its own stays.
- The same theme *edited* in two places does ask which to keep, as the Companion's sync does.
- A folder that was deleted takes its groups with it. Every app keeps what it wears.

## Next: a window

Decided 2026-12-22. The groups and the window's Board, Themes, Apps, Looks, History and
Settings are built.

- **Dragging one app onto another makes a group**, as with folders on a phone. There can be
  many. A group has a name and one pair: a light theme and a dark one. Its apps wear that
  pair; each still decides for itself whether it's light or dark now.
- When two apps are combined, the one dropped onto keeps its pair and the other takes it. One
  dropped onto a group takes the group's. One dragged out keeps what it wears. A group of one
  is no group.
- Everything dragging does can be done without it.
- A screen reader is told what every button does, and what the bar and notes say.
- **The hub gets a window**, `themespace hub`, that shows every connected app and its group.
  **Add apps** there lists what `themespace apps` finds. Each app's panel gets **Open hub**
  where the hub is installed. Sharing works without it.
- The window's grouping tab is a pinboard: apps are pieces, a group is one plate, and themes
  are dragged up from a shelf. Themes are pictured with light on the left and dark on the
  right. Tabs run down the left. The mock is `mocks/hub.html`; its Settings tab is a proposal.
- **The Themes tab is a library**, and each theme has its own page. **Set for a group** folds
  out above it: pick a group or app, then click a theme's name for both modes or one half for
  just that mode.
- **The hub is an app on its own Board**, so it can wear a theme or join a group. It can't be
  taken off. Until it's given a theme it wears ThemeSpace's own neutral grays and violet.
- **The sidebar ends with a light and dark switch, Settings, then the account.** The account is
  a round picture that opens its own page, not a menu. The switch is for the hub only, since
  each app chooses for itself. The hub starts out following the computer, and Settings can
  set it back to that.
- **The account page** says what signing in adds and offers it, with a link to copy. Signed in,
  it shows whether your themes are up to date online, and opens your account on ThemeSpace.
  Exporting and importing themes are there either way. See Account.
- **Looks** save the whole board, so every group can be switched at once.
- **Preview** on a theme makes the hub itself wear it. No app changes, and Stop ends it.
- **Theme changes wait to be accepted**, like staged changes in Git, wherever they're made:
  Set for a group, Put on, or a theme dropped on the Board. The real apps show a change at
  once, but it isn't saved. A bar on every tab lists each one, what it was and what it would
  be, with **Accept** and **Reject**, and both for all of them.
  - Light and dark are accepted or rejected apart. A group or app that would change in both has
    a line for each, and one Accept and Reject for the two.
  - There's one change per group or app in each mode, always against what was last saved.
  - Undo steps back through waiting changes, then through saved ones. Undoing a saved change
    leaves the waiting ones alone.
  - Closing the hub rejects what's waiting, and an app that finds the hub gone goes back by
    itself. A closed app only gets what's accepted.
  - Grouping, moving and adding apps save at once, with Undo. So does putting on a look (see
    Looks, as built).

Order: the Board, then Themes with waiting changes, then Add apps, then the account, then Looks,
then History. A tab is
in the sidebar once it does something.

### The Board, as built

- `themespace hub` opens it. Opening it connects the hub itself, so it's a piece called Hub.
- Every app that shares its themes is there by itself. One leaves by turning sharing off in
  its own panel.
- Pieces and groups stay where they're put. A new one takes the first free place, and what's
  under a dropped one moves down. **Tidy up** packs them. In a narrow window they're in rows,
  in the same order, and dragging only groups.
- Drag an app onto another app or group to group them, or out to take it out. Drag a group
  by its name to move it. Escape stops a drag.
- Clicking a piece, right-clicking it, or Enter on it, opens a short menu (mock:
  `mocks/board-menu.html`, B):
  - **Open** starts the app. An app that shares its themes is started from where it last ran.
    The hub itself has no Open, nor do bat and tmux, which only run in a terminal.
  - **Change theme…**, **Copy theme** and **Paste**. Ctrl+C and Ctrl+V do the same for the piece
    the mouse is on, or the one with focus. What's pasted is a light and dark pair and waits to
    be accepted. The theme's code goes on the clipboard, for other apps.
  - **Group with** folds out the others, each with the theme it would give. In a group there's
    **Take out of its group** too.
  - **See history** is the History tab with only that app's changes.
- A group's own menu has its theme, **Rename** and **Split up**.
- The arrow keys move the piece or group with focus.
- **A group's tab is its name.** Two apps that are combined get their own names as the name,
  ready to type over. Left alone, it follows the apps in it. A double click changes it.
- The last changes can be undone with **Undo** or Ctrl+Z, until an app changes something on
  the Board itself. An app gets back what it wore.
- Where things are, and the hub's own theme and light or dark, are in
  `$XDG_CONFIG_HOME/themespace/hub.json`.
- It doesn't say which apps are open, or which are light or dark now: the folder doesn't know.

### Themes and waiting changes, as built

- **What's waiting is never in `hub.json`.** It's in `waiting.json` beside it: the pair each
  group or app would get, with the whole themes, so an app without them can wear them.
- **The hub holds a lock on `waiting.lock` for as long as anything waits.** The system lets go
  of it however the hub ends. An app only wears what's waiting while that lock is held, and
  looks twice a second, so nothing is left on after a crash.
- An app wears it as it does a theme being tried: its own settings don't change and it has
  nothing to save. A theme being made or tried in the app itself goes over it. **Other apps**
  in its panel says what the hub is trying.
- Accepting saves first and then stops waiting, so an app never flashes its old theme.
- Someone who picks a theme in the app itself means it, so what waited for that app or its
  group is dropped, and the hub says so.
- Combining apps keeps what waits for the one dropped onto. What waits for a group that ends,
  or an app that joins one, is dropped.
- Accept and Reject can both be undone from their note. Undoing one mode leaves the other
  waiting.
- When something else is saved while one mode waits, the mode that doesn't wait follows it.
- Something still in its own theme has one line for both modes. The hub doesn't know that theme,
  so it can't keep half of it.
- Only one hub window can have changes waiting. A second one says so.
- The library has every theme in the hub's catalog, the person's own, and any other that an
  app wears. Search looks in names and authors, and at colors by name: "green" finds themes
  whose accent or page is green. Names come first.
- A theme with only light or only dark can't be put on for the other. Clicking its name
  changes the one it has.
- **Preview** of a theme with one mode shows that mode, so the light and dark switch waits.

Not built yet: making, editing and deleting themes in the hub (each app's panel
does these), and the Board's shelf. **Change theme…** in a Board menu opens Themes for it.

### Looks, as built

- **Save this look** keeps every group, its name and apps, and what each group and app on its own
  wears, with the whole themes. Where things are on the Board isn't part of it. It saves the Board
  as it's shown, with what waits, and that goes on waiting.
- A new one is called "Look 1", then "Look 2", and comes first. Its menu renames or deletes it.
- **Put on** changes all of it at once and saves it, with one Undo. It doesn't wait to be accepted:
  a rejected look would leave its groups wearing something it never had. The one the apps show
  has **On now** instead.
- It never adds an app or takes one off. An app that's gone is left out, and the note says so. A
  group with only one app left is just that app. An app that isn't in the look keeps what it wears.
- An app that wore its own theme gets it back.
- What waits for a group or app the look changes is dropped, and Undo brings it back.
- A theme changed since goes on as it is now. One removed since goes on as it was saved.
- They're in `$XDG_CONFIG_HOME/themespace/hub.json`, on this computer only.

### History, as built

- For one app, it's opened from the Board. It lists only what touched that app, and only offers
  to undo one change by itself, since undoing down to one would undo other apps' changes that
  aren't shown. The tab in the sidebar shows everything again.

- It lists what changed on the Board, the newest first: a theme that was saved, a group that was
  made, renamed or ended, an app added or taken off, a look put on. **Only what's saved is in it**,
  so nothing that waits is. Moving things, and saving or deleting a look, change no app and aren't.
- Each says when, and whether it was done in the hub, in an app while the hub was open, or while
  the hub was closed. The hub keeps how the Board was last, and finds the last kind by comparing
  when it opens. Those are one entry, however many there were.
- Each change has a line, made to be read at a glance. First an icon for the kind of change, in a
  color of its own: the accent for themes and looks, one color for what comes together (grouped,
  joined, added), one for what comes apart (left, split up, taken off), and gray for names. A
  look has one icon, for all of it, and so do lines of the same kind after each other. Then
  who, with the apps' logos from the Board, and what happened to
  them. For a theme that's a picture of the one before, an arrow, and the one after with its name.
  When it was is at the right, on the same line, or under it in a narrow window. Hovering says it in words, and clicking finds
  it on the Board. There are three at most, themes first, and the rest are counted. A look has a
  title above them, such as **Put on Look 1**.
- **It works like the history in Photoshop.** The list is steps, and the one the Board is at has a
  ring. Undoing adds nothing to the list: the ring moves down to the step below, and what was
  undone stays above it, faded, until it's redone. **Start**, at the foot, is before all of them.
- The ring slides, steps fade and arrows turn over, for a quarter of a second, and the list
  scrolls to keep the ring in view. The hub's own colors change over the same moment, everywhere.
- Something new, in the hub or in an app, takes the place of the faded steps above the ring.
- The buttons are icons, with their names on hover: one arrow for this change, two for to here.
- **Undo to here** undoes that one and everything above it that isn't undone, so the ring lands
  below it. **Redo to here**, on a faded step, brings back everything up to it.
- Every step always has both buttons, in the same place. One that can't be used is gray, and
  hovering says why: at the ring there's nothing above it to undo.
- **Undo this change**, further down, undoes that one and keeps everything later. It fades where it
  is, the ring stays, and **Redo this change** brings it back. It's only there when no
  step above it, faded or not, changed the same groups or apps. Otherwise it's faint, and hovering says **Changed
  again since**.
- Ctrl+Z moves the ring down too, over what was done in the hub since it opened, and Ctrl+Shift+Z
  moves it up. None of these has a note, since the list shows it.
- Undoing takes off an app the hub added, with its settings put back as they were, and redoing adds
  it again. An app that shares its themes by itself only joins or leaves by itself.
- Someone's own theme goes on as it is now. What waits for something that's still there goes on
  waiting.
- The last 50 are in `$XDG_STATE_HOME/themespace/hub-history.json`, on this computer only. If that's
  damaged it's set aside, as `hub-history.damaged.json`, and the list starts over. `themespace undo`
  never touches it.

## Logos

Every app is shown with its real logo, wherever the hub names it.

- **It's the one the app came with.** The hub looks for the app's entry in the computer's menu,
  Flatpaks included, and takes its icon from there. So it's also right for apps the hub has never
  heard of, and nothing is fetched from anywhere.
- A few terminal programs come without one. The hub has those of bat,
  GitUI, micro, OpenCode, Starship, tmux and Zellij.
- Where there's none, it's the app's first letter, in the colors of the theme it wears. A logo
  keeps its own colors: the picture of the theme beside it says what's worn.

## Apps we don't make

These apps know nothing of the hub, so the hub changes their settings for them, with the same code as `themespace apply`. Built as **Add apps**.

- **The Apps tab** lists what `themespace apps` finds that isn't on the Board, in two columns when
  there's room: its logo, its name, the file it would change, and **Add**. One that needs an
  extension says so instead. Pointing at it says the rest. Below that is everything on the Board. **Add apps** on the Board
  opens it.
- **Adding changes nothing in the app.** It's then a piece like any other, wearing its own theme,
  which the hub doesn't know and draws in gray. The first theme it's given changes its settings.
- An app with its own theme takes the other's when they're grouped, whichever was dropped. Two
  of them make a group that has none until it's given one.
- **Only what's accepted is written.** A waiting change shows on the piece but not in the app,
  since a crashed hub couldn't take it back. The bar says so.
- **Use its own theme** and **Take off the hub** both give the app its settings back, as they
  were before the hub. If someone changed the file since, only the lines the hub wrote go back.
  If those were changed too, the file is left alone.
- The hub writes when the Board changes and when it opens. While it's closed, these apps keep
  what they have, even if their group changes theme in another app, and catch up when it opens.
- What each app had is in `$XDG_STATE_HOME/themespace/hub/`, one private file per app, apart
  from the history of `themespace apply`. `themespace undo` never touches it.
- If one can't be changed, its piece says so with why and **Try again**. The Board keeps what
  was asked, and the app keeps what it had.

| App | What changes | When it shows |
|---|---|---|
| Ghostty | Its `theme` line, and theme files | At once. Each open one is asked over D-Bus, also one started from a terminal, and never by a signal, which would end an old one |
| VS Code | Three settings, and the ThemeSpace extension with its panel ([17](17-vscode-extension.md)), installed the first time | At once. The extension's themes are marked `_watch`, so VS Code reads them again when they change |
| Zed | `theme` in its settings, and theme files | At once. An open Zed watches the settings file itself, so it's written into and never replaced |
| bat | Three lines, and theme files. `bat cache --build` runs | The next time it runs |
| tmux | One line, and a theme file | At once in a running tmux. Its own look comes back by unsetting what the theme set and reading its settings again |
| Cursor, VSCodium | The same as VS Code | The same |
| kitty | Three files it reads by itself, for dark, light and neither. Never `kitty.conf` | At once, by signal. The first is painted. It needs 0.38 |
| Alacritty | The colors in its settings, as those hide any from another file | At once |
| foot | The colors in its settings, for light and dark | At once, painted |
| WezTerm | One line before its settings end, and a file with the colors | At once. Settings that don't end with `return` and a name are left alone |
| Zellij | `theme_dark` and `theme_light`, and theme files. Before 0.45, `theme` | At once |
| Starship | One palette that gives the 16 color names the theme's colors, so any prompt wears it | With the next prompt |
| Neovim | One line in place of the colorscheme it had, and a colorscheme for light and dark | At once: each open one is asked through its own socket, which leaves text and half-typed commands alone. It follows the terminal's light and dark |
| Helix | `theme` in its settings, and a theme file | At once, by the signal it reads its settings again for |
| btop | `color_theme`, and a theme file | At once, by signal |
| Lazygit | The colors under `gui`, for light and dark | When someone goes back to its window |
| Rofi | One line at the end, and a theme file | The next time it opens |
| Warp | Its theme in `settings.toml`, and theme files | At once, after about six seconds. An open Warp only knows a file it has seen for a while, so the hub writes the files first and waits, then turns following the computer off and on so the colors are read again |
| Konsole | The colors of the profile it starts with, or a profile of the hub's | At once, painted |
| Sublime Text | The three color scheme settings, and scheme files | At once |
| Obsidian | `cssTheme` in every vault, and a theme in each | At once. An open one doesn't see a new theme, only a changed one, so its file is written again after the setting. Obsidian's own light or dark setting picks which |
| Vesktop | `enabledThemes`, and theme files, in Flatpak's folder if that's the only one | A changed theme at once. The first when it next starts, and it should be closed then: an open one writes its settings over the hub's |
| SmartGit | `light-patch.theme` and `dark-patch.theme` of the newest version | When it next starts. SmartGit's own setting picks which |
| GitComet | `theme_mode` in its session, and one theme file | When it next starts |
| Claude Code | `theme` in `~/.claude/settings.json`, and one theme file | The first in the next session. Later ones at once, as it watches the file |
| OpenCode | `theme` in `cli.json`, or in `tui.json` before version 2, and one theme file for light and dark | At once, by the signal it reads its themes again for. Before version 2, the next time it runs |
| Yazi | `flavor` in its theme file, and a flavor for light and one for dark | The next time it runs |
| k9s | `skin` and `reactive` under `ui`, and a skin. `reactive` is k9s's own setting for reading them again | The first when it next starts, later ones at once |
| micro | `colorscheme` in its settings, and a color scheme | The next time it runs |
| Vim | One line in place of the colorscheme it had, and a colorscheme for light and dark | The first when it next starts. Later ones at once: the colorscheme looks at its own file every second. An idle Vim hears no signal |
| lazydocker | The colors under `gui` | The next time it runs |
| cava | The colors in its settings | At once, by the signal it reads its settings again for |
| GitUI | `theme.ron`, and a syntax theme. Its own `line_break` stays | The next time it runs |
| eza | `theme.yml` | The next time it runs. A color someone set for a kind of file in `LS_COLORS` wins |
| GNOME Terminal | The colors of the default profile, in dconf | At once |
| GNOME Text Editor | `style-scheme`, in dconf, and a scheme for light and one for dark | Once it's restarted |
| gedit | Its schemes for light and for dark, in dconf, and one file for each | Once it's restarted |

A pair can be two different themes. tmux, Alacritty, Starship, Helix, btop, Rofi,
Konsole, GitComet, Claude Code, k9s, micro, lazydocker, cava, GitUI, eza and GNOME Terminal can't tell light from dark, so they wear the pair's dark one, or the only one a theme has.

- **Known, not solved:** Claude Code, lazydocker, GitUI and eza draw on whatever the terminal is, so
  in a light terminal the dark theme's paler colors are hard to read.
- **A signal only goes to an open app that listens for it**, as it would end any other.
- **Claude Code, k9s and Vim get one file that's always called `themespace`**, whichever theme it is, by
  `themespace apply` too. An open one only watches the file it wears, so a new name would wait.
- **A Vim without settings of its own gets the ones it would have had.** Any settings file turns off
  Vim's defaults, so the hub's first line there reads them.
- **A command has to be the app's own.** Some install Cursor with a script called `cursor` that
  opens a window whatever it's asked, so the hub looks for the one beside the app itself. One
  that was only unpacked is found by where the menu of programs says it is.
- **A theme's name never leads out of an app's folder.** `themespace apply` uses the theme's own
  name, which anyone can write, so what a file can't be called becomes a dash.
- **`themespace apply` changes the same files the same way**: it waits for an open Warp too, and
  tells open apps to show it. Ghostty and tmux say how instead.
- **Each app is changed on its own**, so a slow one never holds up the rest of its group.
- An app goes in the table once it has been seen wearing a theme for real: light, dark, a second
  theme while it's open, and its own settings back, byte for byte. A test checks the files too.
  Vesktop has only been seen as far as Discord's sign-in page, in the dark, and not from Flatpak.

### Settings in dconf

GNOME's apps keep their settings in one database, dconf, instead of files.

- **To the hub each setting is a small file**, so it's kept, changed and given back the same way.
  One that wasn't set goes back to not being set.
- **An open Text Editor or gedit falls back to its usual scheme with its first theme**, as it only
  knows the schemes that were there when it started. Later ones leave it as it is until a restart.
- Where the hub names an app's file, it says **GNOME's settings** for these.
- **Only the settings that hold colors change**, and in GNOME Terminal only those of the default
  profile. Other profiles are left alone.
- **The database that's written belongs to whoever runs the session**, whatever home the hub has.
  So the hub first asks the session who writes it, and changes nothing if that's another home.

### How a change shows

Every app says how a theme gets to one that's already open. It's part of adding an app: without
it the program doesn't compile, and a test fails if nobody has measured it.

- **When it shows**, for three moments: its first theme, a later one, and its own colors back.
  - *At once*, in what's open.
  - *On return*, when someone goes back to its window.
  - *Fresh*, in new windows, or the next time it runs.
  - *Restart*, when the open one has to be closed first.
- **How it gets there.** It watches its files, watches them but misses new ones without help
  (*slowly*), is told by the hub, has its windows painted, reads them each time it runs, or never
  hears of it.
- **What was measured** is in `rust/themespace-cli/data/behavior.json`: for each app its version,
  the day, and what an open one did at each moment, plus with a theme of another name, as
  `themespace apply` gives. The test compares it with what the app says. One that couldn't be
  measured says why there, and the test lists those by name, so there's never one nobody noticed.
- `rust/themespace-cli/bench/live.py` measures them in the real apps, each in a home of its own.
  A probe first sees another color, so nothing passes for what was already there.

An app that watches its files needs one of the few file watchers Linux gives each person: 128 by
default, shared by everything they run. When none are left, it misses changes without a word, and
the hub can't tell.

VS Code, Cursor and VSCodium only take new colors for the theme they have on, and remember the
other one. The extension notices when they turn to it, and writes it again.

Every theme works in every app this way, so none is limited to themes that never change.

**Painting** sends the colors to the open windows of a terminal, as any program in it could.
foot and Konsole read their settings only when they start, and kitty misses its first theme.

- One message for each window, and never a wait: a window that can't take it now is left out.
- The hub finds the windows by what the terminal itself holds, so never one inside tmux or ssh.
- If it lands in the middle of what a program is drawing, a few characters are wrong until that's
  drawn again. It took dozens of messages a second to see it.
- Its own colors come back in windows that had them. One that started in the theme keeps it, and
  so does a new tab in a Konsole that was open before.

**The hub only talks to programs of its own home**: those whose `HOME` and settings folder are the
hub's. So a test or a sample hub never reaches a person's. Whatever it asks gets three seconds.

**Restarting is never automatic**, since it could end a push, a call or a half-written message.
An app that needs one has a **Restart** button in its details, faint until it's open with an older
theme, and its row says so. In its menu on the Board, **Restart** takes the place of **Open**. It
asks the app to close, waits, puts in the settings again in case the app wrote over them, and
opens it. If it doesn't close, it's left open and the hub says so.

**What was typed is never lost by it.** GNOME Text Editor keeps a draft three seconds after the
last key, so the hub waits for that. gedit keeps none, and Text Editor doesn't when someone turned
that off, so the hub leaves those open and asks for them to be closed by hand.

### When someone picks a theme inside an app

VS Code, Cursor and VSCodium, so far. Every app says whether the hub can tell. This is about the
app's own list of themes. One picked in ThemeSpace's panel is for the whole group at once, as
[17](17-vscode-extension.md) says.

- **How it's noticed.** While it's open, the hub looks at the date of the app's settings twice a second, and
  once when it opens. It never needs a file watcher. It only looks at the settings that choose the
  theme, since these apps write others by themselves. One the hub hasn't given a theme is nobody's
  business.
- VS Code writes a pick only on Enter, never while someone looks through the list, and only for the
  mode it's in. So only that mode changes.
- **In a group it's asked**, in the bar where changes wait: "VS Code picked Monokai. Use it for the
  whole group?" **Use for all** is the same as Accept. With **Only VS Code** it keeps its pick, and
  leaves the group. In a narrow window they're **Yes** and **No**. Until then nothing is written, and the pick stays in the app.
- **On its own there's nothing to ask.** It keeps its pick, the hub lets go of it, and a note says
  so, with Undo.
- **Which theme it is.** The one of that name that ThemeSpace has, if its background is the same.
  Otherwise one made from the app's own theme file, the way the website imports it. If the file
  can't be found or read, or a light theme was picked for dark mode or the other way around, nobody
  is asked: the app keeps it, leaves its group, and a note says why.
- Everyone in the group gets it from the hub, that app too, so small things may look different
  there from the theme it came from. An open VS Code only watches the theme it has on, and puts the
  hub's back on with the colors it remembers, so the hub writes them again a moment later.
- **Letting go keeps the pick.** The hub's own settings go back to what they were, and the pick is
  put where the app then looks: VS Code only reads its choice for dark mode while it follows the
  computer.
  - VS Code writes nothing when its own default is picked, so the hub can't read those colors and
    never asks. The default for light mode can't be kept if the person didn't have it follow the
    computer before: they get the theme they had.
  - Tried in the real VS Code and VSCodium. Cursor asks to log in first, so there it's only known
    that it takes the same settings.
- A pick and another change for the same group never wait together. The other one stays, and the
  pick is asked about once that's rejected. Accepting it replaces the pick.

### The website's other apps

Not yet, though nothing rules them out:

- **JetBrains IDEs, Waybar, GTK, Zen, BetterDiscord.** GTK is every app on the desktop at once.
- **Looked at, and possible:** Codex (a theme file, for code only), delta, dunst, SourceGit, Hyper,
  Wave, Zotero and OBS. None has been tried yet.
- **KDE Plasma and Hyprland** need a desktop of their own to be tried on.
- **Spicetify** changes Spotify itself, so it needs a question of its own first.
- **T3 Code** keeps its theme in the data of a running server.

And these can't be, as nothing outside them can choose their theme:

- Windows Terminal, iTerm2 and Termux aren't on Linux, where the hub is.
- Slack and Stylus only take a pasted theme. Firefox wants a signed extension, and Chrome and
  Vivaldi have no way in.
- CSS, SCSS, Tailwind, shadcn, tokens and Xresources are files for someone to use, not apps.

## Account

The round picture at the foot of the sidebar opens its page. The hub does everything else
without one, and contacts ThemeSpace only while someone is signed in, or signing in.

### Signing in

- As in an app's panel (slice 11): a code to approve in the browser, with the address to copy.
  The page says first what it does: every theme in the apps that share here is saved to the
  account, privately, and the account's themes come here.
- The hub has a sign-in of its own, apart from `themespace login` and each app's. It's in
  `$XDG_CONFIG_HOME/themespace/apps/themespace-hub.json` and lasts 90 days from its last use.
- **It's the only one that can save.** Its client ID is `themespace-hub`, and `/device` says
  what approving it allows. Its token adds and changes themes in the account's library. It
  can't delete, publish or share one, save fonts, or see drafts, other apps or the email address.
- Signing out leaves every theme where it is, here and online.

### Keeping themes the same

- It happens when the hub opens, when a theme here changes, every five minutes while the hub is
  open, and with **Check now**. The hub isn't running otherwise. Apps with `online` off take part
  through the folder and still contact nobody.
- **Nothing is ever deleted by it.** A theme removed here stays in the account and doesn't come
  back here. One removed from the account stays here and isn't saved again unless asked.
- A theme changed on one side since the last time changes on the other. One changed on both waits,
  and the page shows both and asks which to keep. So does a different theme with the same ID.
- New ones go up private. A published one's public copy doesn't change until someone publishes it
  again on the website.
- What was last the same is in `$XDG_STATE_HOME/themespace/account.json`: each theme's revision
  online and a mark of the copy here. It's for one account, and starts over with another.
- A theme that can't be saved is named with the reason, and the rest still go.

### The rest of the page

- **Your account online** opens the website's own page, which lists where you're signed in and
  signs each out. The hub doesn't show that list, since its token would have to be able to end
  other sign-ins.
- **Export** saves every theme here to one file, and **Import** takes such a file, or one theme.
  Both work without an account. Any other file changes nothing, and the hub says it isn't a theme.

## In order, each usable by itself

1. Linux: the folder, shared themes and groups between egui and GPUI apps (built), then the
   window (built, but for what's listed above as not built yet)
2. The Companion: Try in, and Save to hub
3. The apps under "Apps we don't make" (built, with Add apps)
4. The account (built)
5. Tauri and Electron
6. Windows and macOS

## To find out first

- Whether Chrome and Firefox from Flatpak or Snap can start a program outside themselves.
- How GPUI and egui apps are told to come to the front when a theme arrives.
- Which Flatpak permission lets an app read the folder, and how to tell that a program in
  a Flatpak is gone.
- What signing the Windows and macOS programs costs, and whether antivirus tools object to
  an app that brings another.

## Not in it

An always-running service, and choosing which connected app sees
which theme. Any program running as the person can read the folder.
