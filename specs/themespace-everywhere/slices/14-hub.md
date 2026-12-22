# 14 The hub: one place on a computer that connects apps, the browser and ThemeSpace

**Draft, for the owner to look over. Nothing here is built.** From the conversation of
2026-12-22: "it talks to the extension, it talks to the local apps … we use it as a middle
man".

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
- **Themes are shared. Which one is in use isn't**, unless apps are linked.

## What it is

- **A folder** each app reads and watches: the shared themes, the apps that are connected,
  the links between them, and a place to leave a theme for one app. egui and GPUI apps
  need no code for this.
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

## Linked apps

- Changing the theme in one changes it in all of them. System, Light or Dark stays each
  app's own.
- An app whose theme changed while it couldn't reach the others is unlinked and keeps its
  theme. It says so, with **Link again**. Nothing asks which to keep.
- The same theme *edited* in two places does ask which to keep, as the Companion's sync does.

## Apps we don't make

The hub uses the same code as `themespace apply` for the apps that command themes. VS Code gets
one extension, "ThemeSpace", chosen once, whose colors follow the hub.

## Account

The hub signs in once (90 days, slice 11), so connected apps need no sign-in of their own.
Themes go up as private.

## In order, each usable by itself

1. Linux: the folder, shared themes and linked apps between egui and GPUI apps
2. The Companion: Try in, and Save to hub
3. VS Code, then Ghostty, Zed, bat and tmux
4. The account
5. Tauri and Electron
6. Windows and macOS

## To find out first

- Whether a VS Code extension can rewrite its own theme file and have it reloaded. The
  fallback is writing colors to the person's settings, which clutters them.
- Whether Chrome and Firefox from Flatpak or Snap can start a program outside themselves.
- How GPUI and egui apps are told to come to the front when a theme arrives.
- Which Flatpak permission lets an app read the folder.
- What signing the Windows and macOS programs costs, and whether antivirus tools object to
  an app that brings another.

## Not in it

A window of its own, an always-running service, and choosing which connected app sees
which theme. Any program running as the person can read the folder.
