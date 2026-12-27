# 17 ThemeSpace inside VS Code

From the conversation of 2026-12-27: "instead of make it a theme, make it a patch to have the
theme space theme manager basically". Today the hub installs an extension that's only theme files.
This is one with the theme manager in it. It's an ordinary extension: VS Code's own files are never
changed, since that breaks with every update and makes VS Code say it's corrupt.

## What it does

- **ThemeSpace has its own place in the side bar.** It's the same panel as in React apps: the theme
  cards for light and dark, System, Light and Dark, making and changing a theme, codes, JSON and
  files.
- **A theme shows in VS Code at once**, in every open window.
- **Nothing changes until someone picks a theme.** Then VS Code's own settings name "ThemeSpace
  Light" and "ThemeSpace Dark", so picking any other theme in VS Code works as always, and removing
  the extension gives VS Code's default.
- **Light and dark each show their newest colors.** VS Code remembers a theme it isn't showing, so
  the extension writes it again when VS Code turns to it, which nothing outside VS Code can do.
- It works in VSCodium too. Cursor takes the same extensions, but asks to log in first, so it
  hasn't been tried there.

## Rules

- It works offline and contacts nobody. Explore, private themes and signing in are left out.
- It keeps its settings in its own folder, in one file that every window reads.
- It watches no files: a window looks once a second while its panel can be seen, and when someone
  comes back to it.
- It never touches a theme it doesn't own.

## With the hub

Decided 2026-12-27: the theme file stays the base for every app, and an extension goes on top where
it adds something. VS Code, Cursor and VSCodium come first.

- **The hub installs this extension** in place of the one that was only theme files. It's in the hub
  itself, so nothing is downloaded. **Add** still says it installs one extension.
- **A theme picked in the panel is for the whole group, and nobody is asked**, as in any app with
  ThemeSpace built in. What waited for that group is dropped, and the hub says so. A theme picked in
  VS Code's own list is still asked about, since that isn't ThemeSpace.
- **The panel says whom it changes**: "Themes here also change Ghostty and Zed", while the hub is open.
- **A theme given by the hub shows in the panel**, as if it was picked there.
- **System, Light and Dark stay VS Code's own.** The hub never changes them once someone has, and
  they never change the group.
- **They talk through files, never to each other.** Both write the extension's settings, where the
  panel keeps its pair. The group's other apps are in a small file beside it. So the panel works
  without the hub, and the hub while VS Code is closed.
- **The hub looks at the date of those files, and of VS Code's settings, twice a second**, also while
  another window covers it, and does nothing until one changed. It needs no file watcher.
- While the hub is closed, a pick changes VS Code only, and the group gets it when the hub opens. If
  the group changed meanwhile too, VS Code takes the group's.
- Someone who picks twice in a row gets the last one: the hub never puts the first back on.
- **Taking VS Code off the hub** gives its settings back and removes the extension, but only if the
  hub installed it. Themes someone made in the panel are kept.
- **What proves it:** `vscode/tests/hub.py` runs the real hub and the real VS Code or VSCodium
  together. Cursor asks to log in first, so it hasn't been tried there.
- Without the hub, `themespace apply` installs plain theme files as before.

## In order

1. The extension by itself, built and installed from a file (`vscode/`).
2. With the hub, as above.
3. The same for other apps that take plugins and could hold a panel: Obsidian first.

Publishing it to a store is the owner's to decide.
