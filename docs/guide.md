# How ThemeSpace works

What the studio, settings, gallery and exports do, how to run and check them, and how the site is built.

## The pages

| Page                              | What it's for                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `/`                               | What ThemeSpace does. Picking a theme there puts it on the whole site, as **Theme for this site** in Settings does                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `/explore`, `/themes/<id>`        | Finding a theme, and one theme up close                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `/studio`, `/fonts`               | Making a theme: its colors and style, and its fonts                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `/apps`, `/apps/<app>`            | Every app by kind, and one app up close: how to theme it (a plugin, the hub or a theme file) beside what it looks like in a theme. With `?theme=<id>` (or `studio`) they are for that one theme                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `/hub`                            | The hub on a small desktop to try, which looks like the visitor's own system: Linux, Windows or macOS, each with its bar, window buttons and a drawing of its classic wallpaper. `web/lib/system.ts` finds the system before the first paint, and an unknown one is Linux. The window in it is a copy of the real hub's, view by view (`web/components/hub-window/`), taken from hub commit `b3bd4ed`: when the hub's look changes, change this one too. `web/lib/hub-demo.ts` has its rules, which are the real hub's. The bar's light and dark is the computer's, and the one on an app's window is that app's, as Auto, Light and Dark in its menu on the Board |
| `/developers`, `/developers/<id>` | The theme panel for every framework it's been tried in, and one framework's steps beside the working panel; also one theme as code, and the component gallery                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `/settings`, `/account`           | In the account menu                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |

`web/lib/apps.ts` owns the list of apps. An app's theme file comes from `core/lib/targets.ts`; its plugin and
hub support are written there, and must match the plugin's own README and the hub's `src/apps.rs`.
An app's page shows it in the Studio's theme or a starter, picked from the row under it, light and dark. An app with no theme file has a
small likeness of its own in `web/components/app-scenes.tsx`.

`web/lib/frameworks.ts` owns the list of frameworks and each one's steps. `npx tsx scripts/check-steps.ts` in `web/`
follows the steps in the real apps of core's `frameworks/apps`, in each mode, and picks a theme; run it after changing a step or core's
packages, which have to be built first. There is one web panel, so every web framework shows the same one, live, from `/panel`. egui's and GPUI's are
live there too: core's `rust/web/build.sh <this repo>/web/public/panels` builds them for a web page. Run it again after changing them.

Two switches change each framework's steps, and the lines they change are pointed out. One is offline or online:
**Offline** never contacts ThemeSpace, and takes themes as files or pasted JSON. **Online** adds published themes, codes,
links and the person's account, with the same sign-in in every panel. The other is a website or a desktop app, for the
frameworks people put inside one. They differ only online, in how a page is opened in the browser.

The preview is always the real panel, and nothing in it is pressed or opened for the visitor. Only the account is made up:
`web/lib/pretend-sign-in.ts` answers for ThemeSpace, and its approval page opens beside the panel, not in a tab, so no real
sign-in is ever made there.

### The front page

It has the parts of the pages it leads to, not drawings of them. On top is the hub page's desktop with only apps on it:
picking a theme puts it on all of them, and on the site. Under it are every app, sliding by as on the hub's page, then a
little of the Studio with its own preview, where **Keep going in Studio** opens what was made, and three ways to use a
theme: the hub, the browser extension and a panel in your own app.

### What every page shares

- **Bars.** The same one on top, with light or dark and the account menu, and the same
  footer. Both stay in view; on a phone the footer is at the end of a page that scrolls,
  and pages that are one screen leave it out. `SiteHeader` and `SiteFooter` are the only
  ones. Signing in a device has just the logo and light or dark.
- **Titles.** Two sizes, `--title` for a page and `--title-welcome` for home, the hub and
  signing in.
- **Edge.** Words start at `--gutter`, under the logo, until a window is wider than 1768.
- **Back.** `BackLink` at the top left, above the title, names the page it opens.
- **Buttons.** 36 high, and 32 inside a list or a step. What a page is for goes at its top
  right, filled in.
- **Editing.** What changes is on the left, and how it looks is on the right.

### How a theme is shown

A theme has four sizes, the same on every page. Each shows what the one before it does, and more. Light is
always on the left, and a theme with one side fills all of it.

| Size | Space                          | Shows                                      | Used for                                                |
| ---- | ------------------------------ | ------------------------------------------ | ------------------------------------------------------- |
| Chip | 32 × 22, beside text           | Background, text, accent                   | Naming a theme in a line: a step, a list, Settings      |
| Tile | 56 high, name under it         | Muted text too, and the accent as a button | Picking from a row: home, the hub's board, under an app |
| Card | About 330 × 214, name under it | A piece of an app, and code                | Browsing: Explore, versions, a theme just made          |
| App  | A whole window a side          | The app itself                             | One theme or one app up close                           |

`web/components/theme-preview.tsx` draws the first three; nothing else should draw its own.

The Companion and links people already have still open `/`: `/#share=…` and `/?companion=import` go on
to the Studio. `/integrations` goes to `/apps`.

ThemeSpace now has a working first version in [`web/`](../web/). The Studio edits
light and dark palettes, typography, corners, spacing, shadows, semantic roles,
syntax, charts, and all 16 ANSI colors. Every one of the 172 working integrations
has a live preview. The ones below read the theme's real files; Claude Code, Vim,
Yazi and the other apps in `app-scenes.tsx` are drawn from the theme's colors. The adapters read the actual generated theme files:
Monaco for VS Code, Ghostty's WebAssembly terminal core, xterm.js for the other
eleven terminals, and CodeMirror for the remaining editors (including JetBrains
and bat/TextMate) and Obsidian. Spotify and Discord use adapted MIT-licensed
community frontends with local interactions, while T3 Code, Git clients (GitComet,
SmartGit, Lazygit, KDiff3, gitk), Slack, browser chrome, CLI multiplexers/monitors (tmux,
Zellij, Starship, btop), and Linux desktop/Hyprland/Waybar/Rofi surfaces
reconstruct their UIs directly from the generated files. Each native preview
lists its renderer, source files and limits under **About this preview**. See the
[renderer research and coverage](preview-renderers.md).

Studio also includes a multi-pair **WCAG Contrast Audit** with 1-click **Fix
contrast**, light made from dark and the other way around, quick tone/hue
transforms, a **Color vision simulator** (Protanopia, Deuteranopia, Tritanopia,
Monochrome) over the preview, **Shareable draft URLs** (`#share=...`), and
a **Universal theme importer** supporting ThemeSpace JSON, VS Code, T3 Code,
Windows Terminal, Ghostty, kitty, Alacritty, WezTerm, Konsole, Xresources, and
CSS custom properties.

The [ThemeSpace Companion](https://github.com/themespace-app/browser-extension) browser extension (Chromium and
Firefox) shows other websites in your themes, displays an accent-colored toolbar
badge on themed tabs, previews your studio draft live while you edit, offers
hold-to-**Peek** before/after comparison, manages per-site pinned themes,
searches across your library, backs up & restores themes/sites to JSON, adds
right-click context menu actions and keyboard shortcuts (`Alt+Shift+T` toggle,
`Alt+Shift+P` pick up), and picks up any website's colors with inline rename,
CSS copy, and JSON export so you can refine and publish them here.

Apps can offer the same themes to their own users with a ready-made settings
panel: [`core`](https://github.com/themespace-app/core) has them for every big web framework, egui and GPUI.

### The tabs

Wherever themes are listed, the tabs are the same and in the same order: **All**,
**Favorites**, **Mine**, **In use**, **Official**, **Community** and
**Collections**, with light or dark at the
end. A tab is left out where it can't work, such as Mine and Favorites where
nothing can be saved, and never only because it's empty. The website's **Mine** is
the exception: signed out, it's there once a theme of theirs is kept in this browser.
Favorites always work in this browser, so that one stays. This holds for Explore,
the hub and the panels in apps; the hub's
[specification](https://github.com/themespace-app/hub/blob/main/specs/themespace-everywhere/slices/14-hub.md)
says what each one shows.

### Explore

Explore holds the starter palettes, what people publish, and 425 built-in
themes from the [Tinted Theming](https://github.com/tinted-theming/schemes)
collection and thirteen other free projects: 661 built-in ones in all. A tab is one list you scroll, with no
pages, and the tabs and filters stay on top.

- **All** starts with the best known themes. That's a list we keep. It isn't a
  count: nothing records which themes people open or download.
- **Favorites** has the themes with a star, the last one first. **Mine** has the
  themes you saved. Both are kept in your account, or in this browser when you
  aren't signed in. Favorites made in the browser move to the account at sign-in.
  Where the browser can't store anything and nobody is signed in, both tabs and
  the stars are gone.
- **Official** has what comes with ThemeSpace: the starters and the built-in
  themes, whoever made them. **Community** has what people publish, the newest
  first. Old addresses of the Community collection open it.
- **Collections** has named sets: the best known ones (Classics), ThemeSpace's
  own, one for each big family of themes, and one for
  each free project the rest are from. Opening one lists its themes.
  The (i) next to an open one's count says who made it, its license and where it's
  from. That comes from core's `data/collections.json` and the themes themselves.
- There's no In use, since the website doesn't know what your apps wear.
- **Light or dark**, at the end of the tabs, leaves out what's only for the other
  one, and decides which side a theme opens on. A card always shows both on a
  small piece of an app, light on the left. A theme with one side fills the card.

Under the tabs are the Filters button, the search and **Sort by**. Filters opens
one row right under them, and works on every tab; its filters stay on when the
tab changes. The line above the themes says how many there are and names each
filter that is on, with a cross that takes it off. Filters are worked out from a
theme's own colors, never stored in it:

- **Color** goes by the background, which is what people see first. The accent
  is the other choice; most of the collection's accents are blue. Any color
  can also be picked, or typed as `#7aa2f7`, to put the closest themes first.
- **Look** is vivid, muted, high contrast or low contrast.
- **License** lists every license the themes have.
- **Sort by** sorts the list of collections too: best known, A to Z or most themes.
  Each collection says how many themes it has and under which license.
- Typing, or picking a color or a look, searches the tab that's open. In the list
  of collections it goes to All. A license keeps the collections that have it.

Versions of one theme, such as the Gruvbox ones, share a card until someone
searches or opens the versions. The address keeps the tab and filters, so a
filtered view can be shared. Addresses from before these tabs still open the
same themes.

Under each card, one button copies the theme's code and one opens a copy in
Studio. A theme's own page fits the window: light on the left, dark on the
right, with each side's colors down its outer edge. Pressing a color copies it.
Its tabs are Overview, Components, one app of each common kind (Code, Terminal,
Chat, Browser and Music) and Versions, which lists the theme's other versions.
**More apps** shows any other app in the same place, and **Edit** opens a copy in
Studio. **Get it for your apps** opens the Apps page for that theme, described
under [Getting a theme](#getting-a-theme). On a narrow window the
sides stack and the page scrolls.

The Credits page, linked at the bottom of the site, names the open source work
ThemeSpace uses, including the free projects the built-in themes are from.

Guest drafts persist in browser
local storage by default; a setting limits them to the current tab. Signing in
enables a private saved draft, saved themes and sharing. A saved theme has an
eight-letter code and is private until you open it to anyone with the code or
publish it on Explore; you can make it private again. Published versions never
change.

### Getting a theme

There is one way to put a theme in an app, and it's the Apps page. Opened from a
theme, the page has that theme's name on top, and an app's own page opens with that
theme on it: in the preview, in the steps and in the file to download. The theme is
in the address, so a reload or the Back button keeps it.

- **Web projects** is a tab only there, with CSS, Sass, Tailwind, shadcn/ui and
  design tokens. They aren't apps, so All leaves them out; searching finds them.
- The ways are always in one order: **Hub**, **Plugin**, **Theme file**. An app opens
  on the way the list was showing, and from **Any** on the first one it has. The
  steps never say to pick a theme where it isn't: the plugins and the hub have the
  built-in ones, and anything else is imported in the hub or comes as a file.
  Neovim's plugin also searches online, which it asks `GET /api/plugins/neovim/themes?q=`
  for: the plugin's own file of themes, with the ones found in it. So a shared theme's steps
  there say to import its code, and only a draft or a private theme isn't in that plugin.
  The others come next.
- **FAQ**, in the top right corner of the list, of every app and of every step, opens
  `/apps/faq`. It's the one place for questions and for what's good to know, as on
  Developers: no page has notes of its own that fold out. From an app, what's about
  that app comes first, already open, and Back returns to it.
- **Select several** puts a check on each app, and **Continue** goes through them in
  steps, which look like one app's page: what to do on the left, the app in the theme
  on the right.
  1. **Choose** has the way for each app. **Preference** is a menu with the ways in
     order, to drag or move with the arrow keys; each app gets the first one it has.
     An app changed by itself stays that way until **Reset**. The order is kept in
     this browser, and the way the list was showing goes first. With nothing to
     choose there is no such step.
  2. **Hub** has one list for all its apps: get it once, add them, if wanted
     drag one onto another so they change together, and pick the theme. Syncing comes
     before the theme, as synced apps need only one pick.
  3. **Plugins**, then 4. **Theme files**. With several apps, each starts with a page
     for all of them: **Download all** is one ZIP, and from there it's **App by app**
     or straight to what's next. Once it's downloaded, an app's steps say which files
     in the ZIP to use, instead of a command or a download of its own. The stage's
     apps are tabs under the steps, after **All**, the page they share.

  The steps of a theme file are core's `lib/install.ts`: one thing at a time, in a
  few words, with the theme's real file names. Lines to paste have a copy button, and a
  download's button is under its files.

  The ZIP has **Guide.html**, with every app's steps in the theme's own colors, and a
  folder for each app. A plugin that is copied into place is in there whole. One that
  its app installs from a line, like Neovim's, is only in the guide. The plugins come
  from their repositories on GitHub through `/api/plugins/<app>`, as a page can't read
  those itself.

  A step without apps is dimmed and **Next** passes it. The apps, the step and the
  ways changed by hand are in the address, for the Back button and a reload.

**Save as a Git repository**, in the menu on a theme's page and in the Studio, is for
people who want to keep a theme on GitHub and work on it there: every app's file, the
theme's source, the design system and a script that makes the files again.

### Studio

Studio is a theme's own page with a column to edit it in: the same bar on top, the
same tabs over the same preview, light on the left and dark on the right. **Specific
app**, the last tab, shows the app last picked under **More apps**, on every theme
and the next time too. The
column has four tabs, and **Light** or **Dark** over the first two picks the side
they change. Pressing a side of the preview picks it too.

- **Colors** has the ones a theme starts from, and whether they can be read.
  **Advanced** opens the ones made from those, in groups: buttons, surfaces, code,
  charts and terminal. Setting one keeps it as it is; Reset makes it from the others
  again. The button says how many are set by hand.
- **Generate** makes them. **Starting point** has four ways: at random, from a
  picture, from a theme, or from words. A picture or an answer is shown in the big
  preview before it's used. A theme is picked with Explore's tabs and search.
  Each has the whole column while it's open. **Adjust** stays at the bottom, and moves all of a side's colors together:
  warmth, hue, vividness, brightness and contrast. Its title says which side, and
  **Both** moves the two at once. What's being changed has a ring in the preview.
  Text that could be read still can, reds stay red, a drag is one step to undo, and
  a slider moved back gives the old colors again.
- **Style** has fonts, sizes and corners. The pack that's on is shown in its own
  fonts and opens the list of packs, and under it is a font for each kind of text.
  **Details** has the author, the description, the license, with what it lets others
  do, and the side it shows first.

The name is edited in the bar. **Get it for your apps** does the same as on
a theme's page, and the menu beside it has import, the source file, and wearing the
draft on this site or others. Where the two sides are on top of
each other, the one being edited comes first. On a phone, **Edit** and **Preview**
take turns, and **Adjust** has a small preview of its own.

**Random** creates a coordinated light and dark
palette. **From a picture** extracts up to ten colors from a PNG, JPG, WebP, AVIF,
or GIF (up to 12 MB). It suggests a dominant surface color, contrasting buttons,
and two supporting accents. A blue-and-yellow image produces blue surfaces and
yellow buttons, with other image colors carried into charts and syntax.
Switch between **Light** and **Dark** to give each appearance its own surface,
button, and accent colors. Switching keeps both combinations; **Auto assign**
resets only the appearance being edited. Apply both combinations together, or
turn off **Apply both appearances** to update only the appearance being edited.
Button fills keep their source color while text adapts for contrast.
Images are processed on your device and are never
uploaded or saved with your draft. Colors are adapted for readable text; both
tools support Undo and update the existing previews and exports.
The design system also exports `accentFill`, `accent2`, `accent3`, and their
paired foregrounds. CSS/Sass tokens and Tailwind/shadcn utilities expose the
supporting accents; older theme files receive defaults automatically.

## Settings and component gallery

`/settings` is one page: how the site looks on the left, and fonts, general things and
the backup beside it. On a narrow window they follow each other. It
remembers the mode (system, light, dark), site theme, fonts, density,
reduced motion, and guest-draft persistence locally.
No sign-in or account memory is required. Preferences can be backed up, restored,
and reset without resetting the draft. Storage failures keep preferences usable
for the session and show a save warning.

Choose **Your draft** under **Theme for this site** to follow Studio edits live, including
colors, fonts, and corner radius. The choice and last applied draft are remembered
in local storage. The site's appearance setting selects the light or dark draft
palette; a theme with one appearance falls back to that appearance. Starter
palettes and fixed custom snapshots are also available. **Wear it on this
site** in Studio's menu enables the same setting.

`/components` provides 54 searchable, interactive examples: all 20 Comfy cards,
its seven editor/terminal surfaces, and the common foundation, control, form,
layout, card, and motion families in Open Design. The same component document
ships in the design-system download, works offline, and includes appearance
switching. See [reference coverage](component-coverage.md) for scope.
The design-system gallery scrolls inside a bounded preview, keeping its filters
within reach and avoiding an oversized embedded page during fast scrolling.

Choose **shadcn/ui** in Components, or open `/components?library=shadcn`, for
31 additional examples using 35 actual shadcn React components from the official
Radix-based New York registry. Forms, keyboard controls, dialogs, menus, tables,
calendars, command search, and charts are interactive. The same gallery appears
in shadcn integration previews and the export dialog. Its colors use the exported
shadcn tokens; menus and dialogs retain the draft theme even outside the preview
container. The native previews combine real browser editing/terminal engines with
reconstructed application shells; they do not run complete desktop applications.

## Exports

| Category        | Working exporters (172 total)                                                                                                                        |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Web             | CSS custom properties, Sass/SCSS module, Tailwind CSS v4, shadcn/ui with Tailwind v4, DTCG 2025.10 tokens                                           |
| Terminals       | Ghostty, kitty, Alacritty, WezTerm, Windows Terminal, iTerm2, Warp, foot, Termux, Xresources, Konsole, GNOME Terminal, tmux, Zellij, Starship, btop, Yazi, GitUI, lazydocker, k9s, cava, eza, fzf, Atuin, delta, fish, Xfce Terminal, Tilix, Rio, mintty, PuTTY, QTerminal, Terminator, LXTerminal, Guake, rxvt-unicode, cool-retro-term, Tabby, Nushell, PowerShell, Oh My Posh, lnav, Process Compose, skim, nnn, man, grep, zsh-syntax-highlighting, superfile, broot, Midnight Commander, bottom, gh-dash, LSD, Posting, ranger, television, tig, ls (dircolors), Glow, presenterm, Taskwarrior |
| Editors         | VS Code, Zed, Neovim, Helix, Sublime Text, JetBrains IDEs, bat, Cursor, VSCodium, Vim, micro, GNOME Text Editor, gedit, Claude Code, OpenCode, Notepad++, Xcode, Emacs, TextMate, Geany, Codex, Pi, Kate, CotEditor, Qt Creator, Godot, GNOME Builder, Mousepad, Xed, Kakoune, IDLE, Spyder, TeXstudio                                                                           |
| Workspace & Git | T3 Code, GitComet, SmartGit, Lazygit, KDiff3, gitk                                                                                                                |
| Chat and music  | Spicetify, BetterDiscord, Vencord, Vesktop, Slack, Telegram Desktop, Halloy, NeoMutt, Mutt, aerc, Newsboat, ncspot, rmpc, cmus, spotify_player                                                                                                            |
| Browsers        | Firefox, Chrome/Chromium, Microsoft Edge, qutebrowser, Vivaldi, Zen Browser, Stylus                                                                                              |
| Notes           | Obsidian, Typora, ghostwriter, FocusWriter, Zotero                                                                                                                                            |
| Desktop         | GTK 3 / GTK 4, KDE Plasma, Hyprland, Waybar, Rofi, Fuzzel, Wofi, Alfred, Qt apps (qt5ct and qt6ct), Polybar, bspwm, swaylock, hyprlock, Openbox, mpv, imv, Dunst, mako, SwayNotificationCenter, SwayOSD, Sway, i3, Zathura, sioyek, SumatraPDF, Foliate, calibre, CopyQ, Fcitx 5, qBittorrent, OBS Studio, Blender, GIMP, Krita, OpenSCAD, KiCad, Sniffnet, MangoHud, Prism Launcher                                                                                                   |

An app's page downloads one file or a ZIP of that app's files. Several apps at once
make one ZIP with a folder for each, as [Getting a theme](#getting-a-theme) says.
The Components page downloads just the design system: `DESIGN.md`, CSS/JSON tokens, a
manifest, and the standalone interactive component gallery. Repository exports include the
TypeScript generator and npm lockfile: run `npm ci`, then `npm run build` to
regenerate them without ThemeSpace. Run `git init` to initialize the folder;
GitHub creation and publication are not automated.

Native exports are **beta**. Generated formats have been parsed and Zed's JSON
has been checked against its schema; they have not been installed in their
native apps. Browser exports recolor browser chrome (and Stylus generates a
generic userstyle); Brave/Edge compatibility has not been separately verified.
Fonts are referenced in exports, not bundled.

## Run locally

Requires Node 22.13 or newer and npm.

```sh
cd web
npm ci
npm run auth:setup
cd ..
./dev.sh
# Optional port override (./dev is an alias):
./dev 8080
```

The launcher defaults to port `5173`. Non-numeric values and ports outside
`1–65535` fall back to `5173`. Occupied ports are skipped upward until a free
port is found; if none remain through `65535`, the launcher exits with an error.
Open the URL printed by the launcher. Account callbacks and page URLs follow
that port without changing `.env`. The scripts also work from another directory.

The header's **Account** menu opens the Better Auth UI sign-in and registration screens, where you can
create a real email/password account. Better Auth manages credentials and cookie
sessions in the same D1 database as drafts and published themes. Local data
persists under the ignored `.wrangler/` directory. `auth:setup` creates a random
secret in the ignored `.env` file without replacing existing values.

The account screens use [Better Auth UI](https://better-auth-ui.com/docs/shadcn)
components that follow the site's light, dark, and live Draft appearance.
The account page supports updating your display name, changing your password
(revoking other sessions), and signing out. If a browser draft differs from the
account's saved draft, Studio asks which one to use before saving. Browser
appearance preferences remain local. See [account setup](accounts.md).

## Verify

```sh
cd web
npm test
npm run test:api
npm run typecheck
npm run lint
npm run build
# Contabo's standalone Node production runtime:
npm run build:node
npm run test:production
```

The exporter suite compiles Sass and Tailwind, checks native data shapes, parses
Lua syntax, verifies ZIP contents, and installs/builds a generated repository in
a temporary directory. Tests additionally require Python 3 and `luac` (Lua).
The API suite runs an isolated local Worker on port 5180 with separate test
storage; it checks authentication, origin restrictions, size/format validation,
saved drafts, concurrent publication, immutable versions, and social metadata.
Unit tests also exercise preference storage/reload/failure handling, live Draft
updates to the application root, exported component interactions, and rendering
all integration previews in both appearances. Additional tests verify every
terminal palette, native file-to-preview mappings, Ghostty WebAssembly and xterm
ANSI rendering, local command editing, and Spotify/Discord interactions across
theme changes. These DOM and engine tests do not replace real-browser interaction,
screenshot, or native app installation checks. Desktop and mobile browser flows
have also been checked; native app installation checks remain separate.

## Architecture and deployment

React and Vinext provide the app routes, Tailwind and Radix provide the component
foundation. Production uses SQLite on a persistent Contabo volume; local Worker
previews continue using Cloudflare D1. Both store accounts, drafts, and published
versions with the same schema. The pure
TypeScript theme model and generators live in `core/lib/`; the same source ships
inside repository downloads. Exporting happens in the browser.

The Docker build creates a standalone Vinext server and runs lint, typecheck,
unit tests, and API checks for both runtimes before publishing. Contabo's existing
Traefik routes `themespace.app` to the private container and manages HTTPS.
Startup applies checked-in Drizzle migrations before accepting traffic.
Production secrets are supplied at runtime; the image contains no `.env` files.
The GitHub Actions workflow builds images on `main`; deploying is a manual
workflow action. See [deployment operations](deployment.md) for the exact
trigger, health check, persistent storage, backup, and rollback procedure.

Production authentication uses Better Auth's own sessions; Sites identity
headers and its development sign-in cookie do not grant account access. This
app retains the Sites plugin and logical D1 declaration for local previews.
The Explore collection belongs to this instance. A central service for managing
multiple Better Auth instances and community moderation are separate work.

## References

The [Comfy collection](https://github.com/Hashim-K/comfy-themes) and
`comfy-theme` skill informed the
shared-palette and app-adapter model. Comfy is a preset, with its source recorded.
[Open Design](https://github.com/nexu-io/open-design/blob/main/design-systems/README.md)
and [Claude Design](https://support.claude.com/en/articles/14604397-set-up-your-design-system-in-claude-design)
informed the reusable design-system package. The separately supplied
[Claude Design project](https://claude.ai/design/p/a1fc1364-78cd-448c-8ccb-8c318dd47679?via=share)
could not be opened in this environment, so matching that project remains pending
access to its exported files or a connected browser. Open Design importer compatibility
has not been certified.

See the [product direction](product-direction.md) for the broader roadmap
and [`web/THIRD_PARTY_NOTICES.md`](../web/THIRD_PARTY_NOTICES.md) for attribution.
