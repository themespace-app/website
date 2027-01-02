<a href="https://themespace.app"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/website-dark.svg"><img src="docs/readme/website-light.svg" width="100%" alt="ThemeSpace website: make, share and download themes"></picture></a>

<p>
  <a href="LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/license-dark.svg"><img src="docs/readme/license-light.svg" height="22" alt="license: MIT"></picture></a>
  <a href="https://themespace.app/explore"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/themes-dark.svg"><img src="docs/readme/themes-light.svg" height="22" alt="themes: 661"></picture></a>
  <a href="#exports"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/readme/exports-dark.svg"><img src="docs/readme/exports-light.svg" height="22" alt="export formats: 47"></picture></a>
</p>

Design a theme once, see it on your apps, and take it home as files they can use.
**[Open ThemeSpace](https://themespace.app)**. You don't need an account.

- **Make one** from scratch, from a picture, or from a theme you already have.
- **See it** on editors, terminals, browsers and desktops as you edit.
- **Share it** with an eight-letter code, or publish it on [Explore](https://themespace.app/explore).

## Exports

| For | Formats |
| --- | --- |
| Web | CSS custom properties, Sass/SCSS module, Tailwind CSS v4, shadcn/ui with Tailwind v4, DTCG 2025.10 tokens |
| Terminals | Ghostty, kitty, Alacritty, WezTerm, Windows Terminal, iTerm2, Warp, foot, Termux, Xresources, Konsole, GNOME Terminal, tmux, Zellij, Starship, btop |
| Editors | VS Code, Zed, Neovim, Helix, Sublime Text, JetBrains IDEs, bat / TextMate |
| Workspace & Git | T3 Code, GitComet, SmartGit, Lazygit |
| Chat and music | Spicetify, BetterDiscord, Vencord, Slack |
| Browsers | Firefox, Chrome/Chromium, Vivaldi, Zen Browser, Stylus |
| Notes | Obsidian |
| Desktop | GTK 3 / GTK 4, KDE Plasma, Hyprland, Waybar, Rofi |

Exports are in beta: the files are checked, but not each one has been tried in its app.

## Run it

You need Node 22.13 or newer.

```sh
git submodule update --init --recursive
cd web && npm ci && npm run auth:setup
cd .. && ./dev.sh
```

## What's here

| Folder | What it is |
| --- | --- |
| [web](web/) | The site |
| [extension](https://github.com/themespace-app/browser-extension) | The browser extension, which the site offers as a download |
| [core](https://github.com/themespace-app/core) | The theme format, the themes, and theme panels for web frameworks, egui and GPUI |

The last two are submodules: they have repositories of their own. So have [the hub](https://github.com/themespace-app/hub), one theme for all your apps, and
[the VS Code extension](https://github.com/themespace-app/vscode).

[How it works](docs/guide.md) · [Theme format](https://github.com/themespace-app/core/blob/main/docs/theme-format.md) · [Accounts](docs/accounts.md) · [Deploying](docs/deployment.md)

## License

ThemeSpace is under the [MIT license](LICENSE). Typefaces, themes and code from others keep
their own: see the `THIRD_PARTY_NOTICES.md` files, and the license files beside what they cover.

Made by [Hashim Karim](https://hashimkarim.com).
