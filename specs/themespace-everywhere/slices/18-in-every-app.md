# 18 ThemeSpace inside every app that takes it

From the conversation of 2026-12-27: "Let's try to do this for all of the apps we've made so far",
and "do the same as VS Code, make it ThemeSpace extension, plugin, whatever they call it … a native
ThemeSpace integration in the app". [17](17-vscode-extension.md) is the first.

## Which apps

An app gets ThemeSpace inside it if its own plugins can show a list and run a program. It's written
the way that app's plugins are, and looks like the app: never a second program's window over it.

| App | What it is there | How it opens |
| --- | --- | --- |
| VS Code, VSCodium, Cursor | Extension with the panel | Side bar ([17](17-vscode-extension.md)) |
| Obsidian | Plugin, a list in the side bar | Its icon, or "ThemeSpace: Themes" in the command palette |
| Neovim | Lua plugin, a floating window | `:ThemeSpace` |
| Vim | Script, a popup | `:ThemeSpace` |
| Sublime Text | Plugin, its own quick panel | "ThemeSpace: Themes" in the command palette |
| micro | Lua plugin, a pane | `themespace` on its command line |
| Yazi | Lua plugin, a list over the files | A key |
| Claude Code | Plugin, a pane | `/themespace` |
| OpenCode | Plugin, its own dialog | `/themespace`, or its command list |
| kitty | A kitten | A key, or its command palette |
| WezTerm | Its own selector | "ThemeSpace" in its command palette |
| Zellij | Plugin, a floating pane | A key |
| tmux | Its own menu | `:themespace` |
| Lazygit | Its own menu | A key |
| Rofi | A mode of its own | `rofi -show themespace` |

The rest take nothing like it, and keep the theme file: Ghostty, Alacritty, foot, Konsole, GNOME
Terminal, Warp, Zed (its extensions can't show anything), Vesktop (its plugins are built into it),
Helix, SmartGit, GitComet, GNOME Text Editor, gedit (since version 50 it runs only
compiled plugins, and one made for another version could take it down), bat, btop, cava, Starship, eza, GitUI, lazydocker and
k9s (its plugins only run a program).

## What each does

- It lists every theme, those worn now first, and finds one by typing where the app can. Each has its
  colors beside it, except where the app's own list can't show any: micro, Lazygit and OpenCode. Sublime
  Text shows those of the chosen one.
- It says which other apps change too. Lazygit's title can only say it's for the whole group.
- **A pick is for the whole group, at once, and nobody is asked**, as in VS Code. The hub says so,
  with **Undo**, if it's open.
- **It works while the hub is closed.** The apps in the group still change, and the hub knows when it
  opens.
- A theme with only a light or a dark version is for that mode, and the other mode stays.
- Leaving the list changes nothing.

## Rules

- **The plugin only shows.** It asks `themespace pick --app <app> --json` what there is, and says
  `themespace pick <theme> --app <app>` when someone picks. Which files change is known in one place.
- The hub writes the plugin with the app's first theme and takes it out when the app leaves the hub.
  It says so before **Add**.
- It never takes a key someone already uses. Where an app has a command line or palette, there's no
  key at all.
- Obsidian runs no plugin until someone allows it, once for each vault. The hub says so before
  **Add**, and never allows it for them. Until then the theme file does the work.
- It contacts nobody, and takes no file watcher. micro doesn't look at its colors again by itself, so
  its plugin asks once a second whether they changed.
- `themespace apply` alone still only writes themes.
- A plugin that can't start never keeps the app from starting.

## What proves it

`rust/themespace-cli/bench/plugins.py` opens the real app in a home of its own, opens ThemeSpace the
way a person would, picks a theme, and looks whether the app and another one in its group changed.
Then it takes the app off the hub and compares every settings file with what was there.
