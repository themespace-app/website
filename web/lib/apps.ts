import { exportTargets, getTarget } from "@core/targets";

/** One thing to paste, and where it goes when that isn't just a terminal. */
export type Step = {
  text?: string;
  code: string;
  /** The same by hand, with a folder (or one file) of the plugin that's in a ZIP. */
  copy?: { name: string; to: string; where?: string; file?: boolean };
};
export type Plugin = {
  repo: string;
  /** How someone opens it once it's installed, marked as core's install steps are. */
  open: string[];
  steps: Step[];
  /** It finds themes online too: what to do before a theme's code. */
  online?: string;
  /** The app's version or system it works with. */
  needs?: string;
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
/** Until the hub has a release, its buttons say so instead of leading nowhere. */
export const hubReleased = process.env.NEXT_PUBLIC_HUB_RELEASED === "yes";
export const stores = {
  chrome:
    "https://chromewebstore.google.com/detail/bkhigolhjhhjfohjplegkgiaeplnigbk",
  firefox:
    "https://addons.mozilla.org/en-US/firefox/addon/themespace-companion/",
};
/** The browser extension's place in the list. */
export const websites = "websites";
export const browsers = "Browsers and websites";

const clone = (repo: string, to: string, where?: string): Step => {
  const cut = to.lastIndexOf("/") + 1;
  return {
    code: `git clone ${github}${repo} ${to}`,
    copy: { name: to.slice(cut), to: to.slice(0, cut), where },
  };
};

const plugins: Record<string, Plugin> = {
  vscode: {
    repo: "vscode",
    open: ["Click the palette in the side bar"],
    steps: [
      {
        code: `git clone --recurse-submodules ${github}vscode\ncd vscode && npm ci && npm run pack\ncode --install-extension themespace.vsix`,
      },
    ],
    note: "It isn't in a store yet, so you build it yourself.",
  },
  neovim: {
    repo: "themespace.nvim",
    open: ["Run `:ThemeSpace`"],
    steps: [
      {
        text: "lazy.nvim",
        code: '{ "themespace-app/themespace.nvim", lazy = false }',
      },
    ],
    online: "Press [i] and paste",
    needs: "Neovim 0.10 or newer",
  },
  vim: {
    repo: "vim-themespace",
    open: ["Run `:ThemeSpace`"],
    steps: [clone("vim-themespace", "~/.vim/pack/themes/start/vim-themespace")],
    needs: "Vim 9 or newer",
    online: "Press [Ctrl] [O] and paste",
  },
  tmux: {
    repo: "tmux-themespace",
    open: ["Run `:themespace` in tmux"],
    steps: [
      {
        text: "tmux.conf, with TPM",
        code: "set -g @plugin 'themespace-app/tmux-themespace'",
      },
    ],
    online: "Press [i] and paste",
  },
  kitty: {
    repo: "kitty-themespace",
    open: ["Press [Ctrl] [Shift] [P], then [T]"],
    steps: [
      clone("kitty-themespace", "~/.config/kitty/kitty-themespace"),
      {
        text: "kitty.conf",
        code: "map ctrl+shift+p>t kitten kitty-themespace/themespace.py",
      },
    ],
    needs: "kitty 0.38 or newer",
    online: "Press [Ctrl] [O] and paste",
  },
  wezterm: {
    repo: "themespace.wezterm",
    open: ["Press [Ctrl] [Shift] [P] and choose **ThemeSpace: Themes**"],
    steps: [
      {
        text: "wezterm.lua, just before return config",
        code: `wezterm.plugin.require("${github}themespace.wezterm").apply_to_config(config)`,
      },
    ],
    needs: "Linux and macOS",
    online: "Choose **Import** and paste",
  },
  zellij: {
    repo: "zellij-themespace",
    open: ["Press [Alt] [T]"],
    steps: [
      {
        code: `curl -fsSLo ~/.config/zellij/themespace.wasm ${github}zellij-themespace/raw/main/themespace.wasm`,
        copy: { name: "themespace.wasm", to: "~/.config/zellij/", file: true },
      },
      {
        text: "config.kdl, inside keybinds",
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
    needs: "Zellij 0.46",
    online: "Press [Ctrl] [O] and paste",
  },
  sublime: {
    repo: "sublime-themespace",
    open: ["Press [Ctrl] [Shift] [P] and choose **ThemeSpace: Themes**"],
    steps: [
      {
        text: "Terminal, on Linux",
        ...clone(
          "sublime-themespace",
          "~/.config/sublime-text/Packages/sublime-themespace",
        ),
      },
    ],
    needs: "Sublime Text 4",
    online: "Choose **Import…** and paste",
  },
  obsidian: {
    repo: "obsidian-themespace",
    open: [
      "Open **Settings → Community plugins** and turn on ThemeSpace",
      "Click the palette in the left ribbon",
    ],
    steps: [
      {
        text: "Terminal, in your vault's folder",
        ...clone(
          "obsidian-themespace",
          ".obsidian/plugins/themespace",
          "in your vault",
        ),
      },
    ],
    online: "Click the import arrow and paste",
  },
  yazi: {
    repo: "themespace.yazi",
    open: ["Press [T]"],
    steps: [
      { code: "ya pkg add themespace-app/themespace" },
      {
        text: "keymap.toml",
        code: '[[mgr.prepend_keymap]]\non = "T"\nrun = "plugin themespace"\ndesc = "ThemeSpace"',
      },
    ],
    needs: "Yazi 25.12.29 or newer",
    online: "Press [i] and paste",
  },
  rofi: {
    repo: "rofi-themespace",
    open: ["Run `rofi -show themespace`"],
    steps: [
      {
        ...clone("rofi-themespace", "~/.local/share/rofi-themespace"),
      },
      {
        code: `mkdir -p ~/.config/rofi/scripts\nln -s ~/.local/share/rofi-themespace/themespace ~/.config/rofi/scripts/themespace`,
      },
    ],
    needs: "Rofi 1.7 or newer",
    online: "Press [Alt] [8] and paste",
  },
  lazygit: {
    repo: "lazygit-themespace",
    open: ["Press [Alt] [T]"],
    steps: [
      clone("lazygit-themespace", "~/.local/share/lazygit-themespace"),
      {
        text: "~/.bashrc or ~/.zshrc",
        code: 'eval "$(~/.local/share/lazygit-themespace/themespace.sh init)"',
      },
    ],
    online: "Press [i] and paste",
  },
  micro: {
    repo: "micro-themespace",
    open: ["Press [Ctrl] [E] and type `themespace`"],
    steps: [clone("micro-themespace", "~/.config/micro/plug/themespace")],
    online: "Press [Ctrl] [O] and paste",
  },
  opencode: {
    repo: "opencode-themespace",
    open: ["Type `/themespace`"],
    steps: [
      { code: "opencode plugin add github:themespace-app/opencode-themespace" },
    ],
    needs: "OpenCode 2",
    online: "Press [Ctrl] [O] and paste",
  },
  claude: {
    repo: "claude-code-themespace",
    open: ["Type `/themespace`"],
    steps: [
      {
        text: "Claude Code",
        code: "/plugin install themespace --marketplace themespace-app/claude-code-themespace",
      },
    ],
    note: "Your first theme shows the next time Claude Code starts.",
    online: "Press [Ctrl] [O] and paste",
  },
};

/** Every app in the hub's `src/apps.rs`. */
const hub = new Set(
  "ghostty vscode zed bat tmux cursor vscodium kitty alacritty foot wezterm zellij starship neovim helix btop lazygit rofi warp konsole sublime obsidian vesktop smartgit gitcomet claude opencode yazi k9s micro vim lazydocker cava gitui eza gnome-terminal gnome-text-editor gedit".split(
    " ",
  ),
);

const groups: [name: string, ids: string][] = [
  [
    "Code",
    "neovim vscode vscodium cursor vim zed helix kakoune sublime micro jetbrains kate notepad-plus-plus xcode textmate coteditor geany emacs qtcreator godot t3-code gnome-text-editor gnome-builder spyder idle texstudio gedit mousepad xed claude codex opencode pi smartgit gitcomet kdiff3 gitk",
  ],
  [
    "Terminal",
    "ghostty kitty alacritty wezterm foot warp konsole qterminal gnome-terminal xfce4-terminal tilix terminator lxterminal guake urxvt cool-retro-term rio tabby windows-terminal putty mintty iterm2 termux xresources tmux zellij fish nushell powershell zsh-syntax-highlighting starship oh-my-posh yazi superfile broot ranger nnn midnight-commander fzf skim television atuin bat delta btop bottom lazygit gh-dash gitui tig lazydocker k9s process-compose lnav cava eza lsd dircolors grep man glow presenterm taskwarrior posting",
  ],
  [browsers, "firefox chromium microsoft-edge vivaldi zen qutebrowser stylus"],
  [
    "Chat, music and notes",
    "vesktop vencord betterdiscord telegram halloy neomutt mutt aerc newsboat spicetify spotify-player ncspot rmpc cmus slack obsidian typora ghostwriter focuswriter zotero",
  ],
  [
    "Desktop",
    "rofi fuzzel wofi alfred gtk kde qt6ct waybar polybar dunst mako swaync swayosd hyprland sway hyprlock swaylock i3 bspwm openbox mpv imv zathura sioyek sumatra-pdf foliate calibre copyq fcitx5 qbittorrent obs blender gimp krita openscad kicad sniffnet mangohud prismlauncher",
  ],
];

export const apps: App[] = groups.flatMap(([group, ids]) =>
  ids.split(" ").map((id) => ({
    id,
    name: getTarget(id).name,
    group,
    plugin: plugins[id],
    hub: hub.has(id),
    file: id,
  })),
);
/** Theme files for someone's own project. Only a theme's own Apps page has them. */
export const webProjects = "Web projects";
export const projects: App[] = exportTargets
  .filter((target) => target.category === "Web frameworks")
  .map(({ id, name }) => ({
    id,
    name,
    group: webProjects,
    hub: false,
    file: id,
  }));
/** The ways a theme gets into an app, best first. They're in this order everywhere. */
export type Way = "hub" | "plugin" | "file";
export const ways: { id: Way; label: string; has: (app: App) => boolean }[] = [
  { id: "hub", label: "Hub", has: (app) => app.hub },
  { id: "plugin", label: "Plugin", has: (app) => !!app.plugin },
  { id: "file", label: "Theme file", has: (app) => !!app.file },
];
/** What the plugins and the hub have of a theme: all of it, or a code to find it online by. */
export type Found = { builtIn: boolean; code?: string };
/** The ways that can give someone one theme. VS Code's plugin only has the built-in ones. */
export const waysFor = (app: App, { builtIn, code }: Found) =>
  ways.filter(
    (way) =>
      way.has(app) &&
      (builtIn || way.id !== "plugin" || (!!code && !!app.plugin!.online)),
  );
/** The order until someone has their own. */
export const usual = ways.map(({ id }) => id);
/** The first of these ways that the app has. */
export const bestWay = (app: App, found: Found, order = usual) =>
  order.find((id) => waysFor(app, found).some((way) => way.id === id))!;
export const findApp = (id?: string) =>
  [...apps, ...projects].find((app) => app.id === id);
export const pluginApps = apps.filter((app) => app.plugin);
export const hubApps = apps.filter((app) => app.hub);
/** ThemeSpace's own themes and the built-in collection; a test counts them. */
export const themeCount = 661;
