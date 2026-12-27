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
  the extension writes it again when VS Code turns to it. It does that for the hub's themes too,
  which nothing outside VS Code can do.
- It works in VSCodium too. Cursor takes the same extensions, but asks to log in first, so it
  hasn't been tried there.

## Rules

- It works offline and contacts nobody. Explore, private themes and signing in are left out.
- It keeps its settings in its own folder, in one file that every window reads.
- It watches no files: a window looks when its panel opens and when someone comes back to it.
- It never touches a theme it doesn't own, except to write the hub's own file again unchanged.

## In order

1. The extension by itself, built and installed from a file (`vscode/`).
2. The hub installs this one in place of its own, and changes made in its panel reach the group
   without the hub reading VS Code's settings every two seconds.
3. The same for other apps that take plugins and could hold a panel: Obsidian first.

Publishing it to a store is the owner's to decide.
