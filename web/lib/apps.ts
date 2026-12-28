import { exportTargets } from "@core/targets";

/** One thing to paste, and where it goes when that isn't a terminal. */
export type Step = { text?: string; code: string };
export type Plugin = {
  repo: string;
  /** How someone opens it once it's installed. */
  open: string;
  steps: Step[];
  note?: string;
};
export type App = {
  id: string;
  name: string;
  group: string;
  plugin?: Plugin;
  /** The hub can change it. */
  hub: boolean;
  /** Its ID in `exportTargets`, when a theme can be downloaded for it. */
  file?: string;
};

export const github = "https://github.com/themespace-app/";
export const stores = {
  chrome:
    "https://chromewebstore.google.com/detail/bkhigolhjhhjfohjplegkgiaeplnigbk",
  firefox:
    "https://addons.mozilla.org/en-US/firefox/addon/themespace-companion/",
};
/** The browser extension's place in the list. */
export const websites = "websites";

const clone = (repo: string, to: string) => `git clone ${github}${repo} ${to}`;

const plugins: Record<string, Plugin> = {
  vscode: {
    repo: "vscode",
    open: "Click the palette in the side bar.",
    steps: [
      {
        code: `git clone --recurse-submodules ${github}vscode\ncd vscode && npm ci && npm run pack\ncode --install-extension themespace.vsix`,
      },
    ],
    note: "It isn't in a store yet, so you build it yourself.",
  },
  neovim: {
    repo: "themespace.nvim",
    open: "Run :ThemeSpace.",
    steps: [
      {
        text: "With lazy.nvim",
        code: '{ "themespace-app/themespace.nvim", lazy = false }',
      },
    ],
    note: "For Neovim 0.10 or newer.",
  },
  vim: {
    repo: "vim-themespace",
    open: "Run :ThemeSpace.",
    steps: [
      {
        code: clone(
          "vim-themespace",
          "~/.vim/pack/themes/start/vim-themespace",
        ),
      },
    ],
    note: "For Vim 9 or newer.",
  },
  tmux: {
    repo: "tmux-themespace",
    open: "Run :themespace in tmux.",
    steps: [
      {
        text: "With TPM, in tmux.conf",
        code: "set -g @plugin 'themespace-app/tmux-themespace'",
      },
    ],
  },
  kitty: {
    repo: "kitty-themespace",
    open: "Press Ctrl Shift P, then T.",
    steps: [
      { code: clone("kitty-themespace", "~/.config/kitty/kitty-themespace") },
      {
        text: "In kitty.conf",
        code: "map ctrl+shift+p>t kitten kitty-themespace/themespace.py",
      },
    ],
    note: "For kitty 0.38 or newer.",
  },
  wezterm: {
    repo: "themespace.wezterm",
    open: "Press Ctrl Shift P, then choose ThemeSpace: Themes.",
    steps: [
      {
        text: "In wezterm.lua, just before return config",
        code: `wezterm.plugin.require("${github}themespace.wezterm").apply_to_config(config)`,
      },
    ],
    note: "For Linux and macOS.",
  },
  zellij: {
    repo: "zellij-themespace",
    open: "Press Alt T.",
    steps: [
      {
        code: `curl -fsSLo ~/.config/zellij/themespace.wasm ${github}zellij-themespace/raw/main/themespace.wasm`,
      },
      {
        text: "In config.kdl, inside keybinds",
        code: `shared_except "locked" {
    bind "Alt t" {
        LaunchOrFocusPlugin "file:~/.config/zellij/themespace.wasm" {
            floating true
            move_to_focused_tab true
        }
    }
}`,
      },
    ],
    note: "For Zellij 0.46.",
  },
  sublime: {
    repo: "sublime-themespace",
    open: "Press Ctrl Shift P, then choose ThemeSpace: Themes.",
    steps: [
      {
        text: "On Linux",
        code: clone(
          "sublime-themespace",
          "~/.config/sublime-text/Packages/sublime-themespace",
        ),
      },
    ],
    note: "For Sublime Text 4.",
  },
  obsidian: {
    repo: "obsidian-themespace",
    open: "Click the palette in the left ribbon.",
    steps: [
      {
        text: "In your vault's folder",
        code: clone("obsidian-themespace", ".obsidian/plugins/themespace"),
      },
    ],
    note: "Then turn on ThemeSpace in Obsidian's settings, under Community plugins.",
  },
  yazi: {
    repo: "themespace.yazi",
    open: "Press T.",
    steps: [
      { code: "ya pkg add themespace-app/themespace" },
      {
        text: "In keymap.toml",
        code: '[[mgr.prepend_keymap]]\non = "T"\nrun = "plugin themespace"\ndesc = "ThemeSpace"',
      },
    ],
  },
  rofi: {
    repo: "rofi-themespace",
    open: "Run rofi -show themespace.",
    steps: [
      {
        code: `${clone("rofi-themespace", "~/.local/share/rofi-themespace")}\nmkdir -p ~/.config/rofi/scripts\nln -s ~/.local/share/rofi-themespace/themespace ~/.config/rofi/scripts/themespace`,
      },
    ],
    note: "For Rofi 1.7 or newer.",
  },
  lazygit: {
    repo: "lazygit-themespace",
    open: "Press Alt T.",
    steps: [
      {
        code: clone("lazygit-themespace", "~/.local/share/lazygit-themespace"),
      },
      {
        text: "In ~/.bashrc or ~/.zshrc",
        code: 'eval "$(~/.local/share/lazygit-themespace/themespace.sh init)"',
      },
    ],
  },
  micro: {
    repo: "micro-themespace",
    open: "Press Ctrl E, then type themespace.",
    steps: [
      { code: clone("micro-themespace", "~/.config/micro/plug/themespace") },
    ],
  },
  opencode: {
    repo: "opencode-themespace",
    open: "Type /themespace.",
    steps: [
      { code: "opencode plugin add github:themespace-app/opencode-themespace" },
    ],
    note: "For OpenCode 2.",
  },
  claude: {
    repo: "claude-code-themespace",
    open: "Type /themespace.",
    steps: [
      {
        text: "In Claude Code",
        code: "/plugin install themespace --marketplace themespace-app/claude-code-themespace",
      },
    ],
    note: "Your first theme shows the next time Claude Code starts.",
  },
};

/** Every app in the hub's `src/apps.rs`. */
const hub = new Set(
  "ghostty vscode zed bat tmux cursor vscodium kitty alacritty foot wezterm zellij starship neovim helix btop lazygit rofi warp konsole sublime obsidian vesktop smartgit gitcomet claude opencode yazi k9s micro vim lazydocker cava gitui eza gnome-terminal gnome-text-editor gedit".split(
    " ",
  ),
);

/** Names for the apps that have no theme file; the rest take the export's. */
const names: Record<string, string> = {
  vscodium: "VSCodium",
  cursor: "Cursor",
  vim: "Vim",
  micro: "micro",
  "gnome-text-editor": "GNOME Text Editor",
  gedit: "gedit",
  claude: "Claude Code",
  opencode: "OpenCode",
  yazi: "Yazi",
  gitui: "GitUI",
  lazydocker: "lazydocker",
  k9s: "k9s",
  cava: "cava",
  eza: "eza",
  vesktop: "Vesktop",
};

const groups: [name: string, ids: string][] = [
  [
    "Editors",
    "neovim vscode vscodium cursor vim zed helix sublime micro jetbrains t3-code gnome-text-editor gedit",
  ],
  [
    "Terminals",
    "ghostty kitty alacritty wezterm foot warp konsole gnome-terminal windows-terminal iterm2 termux xresources",
  ],
  [
    "In the terminal",
    "tmux zellij starship yazi bat btop lazygit gitui lazydocker k9s cava eza",
  ],
  ["Coding agents", "claude opencode"],
  ["Notes and Git", "obsidian smartgit gitcomet"],
  ["Chat and music", "vesktop vencord betterdiscord spicetify slack"],
  ["Browsers", "firefox chromium vivaldi zen stylus"],
  ["Linux desktop", "rofi gtk kde waybar hyprland"],
  ["Web projects", "css scss tailwind shadcn tokens"],
];

export const apps: App[] = groups.flatMap(([group, ids]) =>
  ids.split(" ").map((id) => {
    const target = exportTargets.find((t) => t.id === id);
    return {
      id,
      name: target?.name ?? names[id],
      group,
      plugin: plugins[id],
      hub: hub.has(id),
      file: target?.id,
    };
  }),
);
export const findApp = (id?: string) => apps.find((app) => app.id === id);
export const pluginApps = apps.filter((app) => app.plugin);
export const hubApps = apps.filter((app) => app.hub);
/** ThemeSpace's own themes and the built-in collection; a test counts them. */
export const themeCount = 447;
