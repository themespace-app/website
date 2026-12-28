# 19 Each part in its own repository

ThemeSpace is split under [themespace-app](https://github.com/themespace-app) so that each
part can be found, downloaded and changed on its own.

| Repository | Holds |
| --- | --- |
| `core` | The theme format, its colors and exports, the built-in themes, the typefaces, and the React, egui and GPUI panels |
| `website` | themespace.app |
| `hub`, `browser-extension`, `vscode` | One each |
| One for each app's plugin | The source of the plugin. The hub ships a fixed version of each |

## How the others use core

As a submodule at `core/`, at a fixed commit. They need its source and not a package: the
website puts the generators in every download, and Mozilla gets the Companion's source. The
website's image is also built without Git.

- `core` owns the theme format. Nobody else keeps a copy of its rules.
- A change to the format is made and tested in `core` first. Each other repository then moves
  to the new commit when its own checks pass with it.
- The website serves `core/typefaces` as `/typefaces`, through a link in `web/public`.
- Files the hub ships, or must match, are made by `core` too (`hubFiles` in
  `lib/rust-fixtures.ts`), and are checked where the hub lives.
- Apps in Rust use `core` from Git. Nothing is on npm or crates.io yet.

## Steps

- [x] `website`
- [x] `core`
- [ ] `hub`, `browser-extension`, `vscode`
- [ ] The plugins

History moves with the files. The first repository stays at `hashimkarim/themespace`.
