#!/usr/bin/env python3
"""What an open app does with a theme, measured in the real one.

    bench/live.py              every app
    bench/live.py kitty foot   only these

Each app runs in a home and on a screen of its own, so a person's settings and open
windows are never touched. What it finds goes in data/behavior.json, which the tests
compare with what each app says in src/apps.rs. An app that can't be measured here
keeps its row, with why. More than a few at once, and slow ones miss their moment.

Needs python3-pillow, Xvnc, ffmpeg, dbus-daemon, and mutter for foot. BENCH_BIN names
a folder with apps that aren't on the PATH.
"""
import collections, datetime, fcntl, glob, json, os, pty, re, select, shutil, signal, struct
import subprocess as sp, sys, tempfile, termios, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
CRATE = os.path.dirname(HERE)
RESULTS = os.path.join(CRATE, "data/behavior.json")
THEMES = {t["id"]: t for t in json.load(open(f"{CRATE}/../../core/rust/themespace/data/themes.json"))}
PATH = os.pathsep.join(filter(None, [os.environ.get("BENCH_BIN"), "/usr/bin", "/bin", "/usr/sbin"]))
SIZE = (1100, 750)
KEEPING = threading.Lock()
# These keep their settings in dconf: what each has of its own.
PROFILE = "/org/gnome/terminal/legacy/profiles:/"
DCONF = {
    "gnome-terminal": {PROFILE + "list": "['5f3a9c1e-2b7d-4c06-9e1a-7d4b8f0c6a21', '0c6a215f-2b7d-4c06-9e1a-7d4b8f3a9c1e']", PROFILE + "default": "'5f3a9c1e-2b7d-4c06-9e1a-7d4b8f0c6a21'", PROFILE + ":5f3a9c1e-2b7d-4c06-9e1a-7d4b8f0c6a21/use-theme-colors": "false", PROFILE + ":5f3a9c1e-2b7d-4c06-9e1a-7d4b8f0c6a21/background-color": "'#010203'"},
    "gnome-text-editor": {"/org/gnome/TextEditor/style-scheme": "'cobalt'", "/org/gnome/TextEditor/style-variant": "'dark'"},
    "gedit": {"/org/gnome/gedit/preferences/editor/style-scheme-for-dark-theme-variant": "'oblivion'"},
}


def color(theme, key="background", mode="dark"):
    return THEMES[theme]["modes"][mode][key].lower()


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w").write(text)


class Home:
    """A home, a screen and a session bus of its own."""

    def __init__(self, app):
        self.path = tempfile.mkdtemp(prefix=f"ts-{app}-")
        self.kids = []
        env = {k: os.environ[k] for k in ("LANG", "USER", "LOGNAME") if k in os.environ}
        env.update(HOME=self.path, SHELL="/bin/sh", PATH=PATH, TERM="xterm-256color", COLORTERM="truecolor")
        for name, folder in dict(CONFIG_HOME=".config", DATA_HOME=".local/share", STATE_HOME=".local/state", CACHE_HOME=".cache", RUNTIME_DIR="run").items():
            env["XDG_" + name] = f"{self.path}/{folder}"
            os.makedirs(env["XDG_" + name], mode=0o700)
        os.makedirs(self.path + "/tmp")
        env.update(TMPDIR=self.path + "/tmp", XDG_DATA_DIRS="/usr/local/share:/usr/share", XDG_CURRENT_DESKTOP="GNOME", XDG_SESSION_TYPE="x11", GDK_BACKEND="x11")
        env.update(GSETTINGS_BACKEND="dconf" if app in DCONF else "memory", LIBGL_ALWAYS_SOFTWARE="1", TMUX_TMPDIR=self.path + "/run", DBUS_SYSTEM_BUS_ADDRESS="unix:path=/nonexistent")
        env.update({"ZED_ALLOW_EMULATED_GPU": "1", "VK_ICD_FILENAMES": "/usr/share/vulkan/icd.d/lvp_icd.x86_64.json", "GTK_THEME": "Adwaita:dark"})
        self.env = env
        # Dark, whoever asks.
        for gtk in ("gtk-3.0", "gtk-4.0"):
            write(f"{self.path}/.config/{gtk}/settings.ini", "[Settings]\ngtk-application-prefer-dark-theme=1\ngtk-theme-name=Adwaita-dark\n")
        bus = self.run(["dbus-daemon", "--session", "--nofork", "--print-address=1"], stdout=sp.PIPE)
        env["DBUS_SESSION_BUS_ADDRESS"] = bus.stdout.readline().decode().strip()
        write(self.path + "/scheme", "1")
        self.run(["/usr/bin/python3", HERE + "/portal.py", self.path + "/scheme"])
        # It takes a number nobody has.
        says, tells = os.pipe()
        self.run(["Xvnc", "-displayfd", str(tells), "-geometry", "%dx%d" % SIZE, "-depth", "24", "-SecurityTypes", "None", "-localhost"], pass_fds=[tells])
        os.close(tells)
        env["DISPLAY"] = ":" + os.read(says, 16).decode().strip()
        time.sleep(1)
        # What the bus starts needs the screen too.
        sp.run(["dbus-update-activation-environment", "DISPLAY"], env=env, stderr=sp.DEVNULL)
        self.helpers = {k.pid for k in self.kids}

    def run(self, args, **more):
        more = {"stdout": sp.DEVNULL, "stderr": sp.DEVNULL, **more}
        kid = sp.Popen(args, env=self.env, stdin=sp.DEVNULL, start_new_session=True, **more)
        self.kids.append(kid)
        return kid

    def ours(self):
        """Everything running in this home, but what holds it up. Some clear their
        environment, and those have it in their arguments, or are in the group they were
        started in."""
        groups = {kid.pid for kid in self.kids if kid.pid not in self.helpers}
        for pid in filter(str.isdigit, os.listdir("/proc")):
            try:
                said = open(f"/proc/{pid}/environ", "rb").read() + open(f"/proc/{pid}/cmdline", "rb").read()
                started = os.getpgid(int(pid)) in groups
            except OSError:
                continue
            if (started or self.path.encode() in said) and int(pid) not in self.helpers | {os.getpid()}:
                yield int(pid)

    def stop(self):
        for how in (signal.SIGTERM, signal.SIGKILL):
            for pid in self.ours():
                try:
                    os.kill(pid, how)
                except OSError:
                    pass
            time.sleep(1.5)

    def end(self):
        self.stop()
        for kid in self.kids[::-1]:
            try:
                os.killpg(kid.pid, signal.SIGKILL)
            except OSError:
                pass
        for line in open("/proc/mounts"):
            if self.path in line:
                sp.run(["fusermount3", "-u", "-z", line.split()[1]], stderr=sp.DEVNULL)
        shutil.rmtree(self.path, ignore_errors=True)


def click(display, x, y):
    from ctypes import CDLL, c_void_p

    x11, test = CDLL("libX11.so.6"), CDLL("libXtst.so.6")
    x11.XOpenDisplay.restype = c_void_p
    screen = c_void_p(x11.XOpenDisplay(display.encode()))
    test.XTestFakeMotionEvent(screen, -1, x, y, 0)
    for down in (1, 0):
        test.XTestFakeButtonEvent(screen, 1, down, 0)
        x11.XFlush(screen)
        time.sleep(0.2)
    x11.XCloseDisplay(screen)
    time.sleep(1.6)


class Screen:
    """An app with a window. What it shows is the most of one color on the screen."""

    # Through what it asks the first time.
    clicks = []

    def __init__(self, home, args, warm=8):
        self.home, self.args, self.warm = home, args, warm

    def start(self):
        self.home.run(self.args)
        # It has drawn something, and is done with starting.
        if until(lambda: self.seen() - EMPTY, bool, 45) is None:
            raise RuntimeError("it never got past its empty window")
        time.sleep(self.warm)
        for x, y in self.clicks:
            click(self.home.env["DISPLAY"], x, y)
        self.clicks = []

    def seen(self):
        from PIL import Image

        shot = self.home.path + "/shot.png"
        sp.run(["ffmpeg", "-loglevel", "error", "-y", "-f", "x11grab", "-video_size", "%dx%d" % SIZE, "-i", self.home.env["DISPLAY"], "-frames:v", "1", shot], env=self.home.env, stdin=sp.DEVNULL)
        found = collections.Counter()
        for count, rgb in Image.open(shot).convert("RGB").getcolors(1 << 24):
            found["#%02x%02x%02x" % rgb] += count
        return {c for c, n in found.items() if n > SIZE[0] * SIZE[1] * 0.06 and c != "#000000"}

    def back(self):
        return False

    def stop(self):
        self.home.stop()


class Terminal(Screen):
    """One that's asked for its background by a program in it."""

    def start(self):
        self.say = self.home.path + "/said"
        if os.path.exists(self.say):
            os.remove(self.say)
        self.home.run(self.args + ["/usr/bin/python3", HERE + "/ask.py", self.say])
        until(self.seen, bool, 20)
        time.sleep(1.5)

    def seen(self):
        try:
            return set(open(self.say).read().split()[:1])
        except OSError:
            return set()


class Inside(Screen):
    """A program in a terminal, which answers what terminals are asked. What it shows is
    what it drew since the last look."""

    def __init__(self, home, args, warm=2.5):
        super().__init__(home, args, warm)
        self.drawn = set()

    def start(self):
        self.pid, self.fd = pty.fork()
        if not self.pid:
            os.chdir(self.home.path + "/work")
            os.execvpe(self.args[0], self.args, self.home.env)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
        self.drawn = self.seen(self.warm)

    def seen(self, secs=0.3):
        """With what it drew when it started, the first time."""
        first, self.drawn = self.drawn, set()
        drawn, since = b"", time.time()
        while time.time() - since < secs:
            if not select.select([self.fd], [], [], 0.05)[0]:
                continue
            try:
                now = os.read(self.fd, 65536)
            except OSError:
                break
            drawn += now
            for asked, answer in {b"]10;?": b"\x1b]10;rgb:e0e0/e0e0/e0e0\x1b\\", b"]11;?": b"\x1b]11;rgb:1010/1010/1010\x1b\\", b"[?996n": b"\x1b[?997;1n", b"[c": b"\x1b[?62;22c", b"[0c": b"\x1b[?62;22c", b"[6n": b"\x1b[1;1R"}.items():
                if b"\x1b" + asked in now:
                    os.write(self.fd, answer)
        return first | {"#%02x%02x%02x" % tuple(map(int, m)) for m in re.findall(rb"(?<!\d)[34]8[;:]2[;:]{1,2}(\d+)[;:](\d+)[;:](\d+)", drawn)}

    def back(self):
        os.write(self.fd, b"\x1b[O")
        self.seen()
        os.write(self.fd, b"\x1b[I")
        return True

    def stop(self):
        os.kill(self.pid, signal.SIGKILL)
        os.waitpid(self.pid, 0)
        os.close(self.fd)


def near(wanted, seen):
    """Some round a little as they draw."""
    parts = lambda c: [int(c[i : i + 2], 16) for i in (1, 3, 5)]
    return any(all(abs(a - b) <= 2 for a, b in zip(parts(w), parts(s))) for w in wanted for s in seen)


def until(look, wanted, secs):
    since = time.time()
    while time.time() - since < secs:
        if wanted(look()):
            return round(time.time() - since, 1)
        time.sleep(0.1)
    return None


ELECTRON = ["--disable-gpu", "--force-dark-mode", "--password-store=basic"]
CODE = ELECTRON + ["--wait", "--disable-workspace-trust", "--skip-welcome", "--skip-release-notes"]
# What each needs to be tried: its settings before the hub, how it's started, and the
# color to look for when that's not the background.
SETTINGS = {
    "ghostty": {".config/ghostty/config": "confirm-close-surface = false\n"},
    "vscode": {".config/Code/User/settings.json": '{\n  "workbench.startupEditor": "none"\n}\n'},
    "vscodium": {".config/VSCodium/User/settings.json": '{\n  "workbench.startupEditor": "none"\n}\n'},
    "cursor": {".config/Cursor/User/settings.json": '{\n  "workbench.startupEditor": "none"\n}\n'},
    "zed": {".config/zed/settings.json": '{\n  "telemetry": { "metrics": false, "diagnostics": false },\n  "auto_update": false,\n  "session": { "trust_all_worktrees": true }\n}\n'},
    "tmux": {".config/tmux/tmux.conf": 'set -ga terminal-features ",*:RGB"\n'},
    "kitty": {".config/kitty/kitty.conf": "background #010203\n"},
    "alacritty": {".config/alacritty/alacritty.toml": '[colors.primary]\nbackground = "#010203"\n'},
    "foot": {".config/foot/foot.ini": "[colors-dark]\nbackground=010203\n"},
    "wezterm": {".config/wezterm/wezterm.lua": "local config = {}\nconfig.colors = { background = '#010203' }\nreturn config\n"},
    "zellij": {".config/zellij/config.kdl": 'show_startup_tips false\nshow_release_notes false\ntheme "tokyo-night"\n'},
    "starship": {".config/starship.toml": 'format = "$directory"\npalette = "mine"\n[palettes.mine]\nred = "#010203"\n[directory]\nstyle = "bold red"\n'},
    "neovim": {".config/nvim/init.lua": 'vim.o.termguicolors = true\nvim.cmd.colorscheme("habamax")\n'},
    "helix": {".config/helix/config.toml": 'theme = "onedark"\n'},
    "btop": {".config/btop/btop.conf": 'color_theme = "Default"\nupdate_ms = 500\n'},
    "lazygit": {".config/lazygit/config.yml": "disableStartupPopups: true\ngui:\n  theme:\n    activeBorderColor:\n      - '#010203'\n"},
    "warp": {".config/warp-terminal/settings.toml": '[appearance.themes]\ntheme = "solarized_dark"\n'},
    "konsole": {".config/konsolerc": "[General]\nConfigVersion=1\n"},
    "sublime": {".config/sublime-text/Packages/User/Preferences.sublime-settings": '{\n\t"font_size": 11\n}\n'},
    "claude": {".claude/settings.json": '{\n  "theme": "light"\n}\n', ".claude.json": '{"hasCompletedOnboarding":true,"projects":{"$HOME/work":{"hasTrustDialogAccepted":true}},"customApiKeyResponses":{"approved":["bench-no-key"]}}'},
    "opencode": {".config/opencode/cli.json": '{\n  "theme": { "name": "tokyonight", "mode": "dark" }\n}\n'},
    "yazi": {".config/yazi/theme.toml": '[app]\n\n[flavor]\ndark = "mine"\n', ".config/yazi/flavors/mine.yazi/flavor.toml": '[app]\noverall = { bg = "#010203" }\n'},
    "k9s": {".config/k9s/config.yaml": "k9s:\n  ui:\n    skin: mine\n", ".config/k9s/skins/mine.yaml": 'k9s:\n  body:\n    bgColor: "#010203"\n'},
    "micro": {".config/micro/settings.json": '{\n    "colorscheme": "material-tc"\n}\n'},
    "vim": {".vimrc": "set termguicolors\ncolorscheme habamax\n"},
    "lazydocker": {".config/lazydocker/config.yml": "gui:\n  theme:\n    activeBorderColor:\n      - '#010203'\n"},
    "gitui": {".config/gitui/theme.ron": '(\n    selected_tab: Some("#010203"),\n    block_title_focused: Some("#010203"),\n)\n'},
    "eza": {".config/eza/theme.yml": 'filekinds:\n  directory: { foreground: "#010203" }\n'},
    "cava": {".config/cava/config": "[input]\nmethod = fifo\nsource = $HOME/sound\n\n[color]\nbackground = '#010203'\nforeground = '#ab12cd'\n"},
    "obsidian": {"notes/a.md": "# One\ntext\n", "notes/.obsidian/appearance.json": '{\n  "theme": "obsidian",\n  "showRibbon": true\n}', ".config/obsidian/obsidian.json": '{"vaults":{"0123456789abcdef":{"path":"$HOME/notes","ts":1,"open":true}}}'},
}
APPS = {
    "ghostty": (Terminal, ["ghostty", "-e"]),
    "vscode": (Screen, ["code", *CODE, "$HOME/a.rs"], 9),
    "vscodium": (Screen, ["codium", *CODE, "$HOME/a.rs"], 9),
    "cursor": (Screen, ["cursor", *CODE, "$HOME/a.rs"], 9),
    "zed": (Screen, ["zed", "--foreground", "$HOME/a.rs"], 10),
    "bat": (Inside, ["bat", "--color=always", "--paging=never", "$HOME/a.rs"], 1),
    "tmux": (Inside, ["tmux"]),
    "kitty": (Terminal, ["kitty", "--"]),
    "alacritty": (Terminal, ["alacritty", "-e"]),
    "foot": (Terminal, ["foot"]),
    "wezterm": (Terminal, ["wezterm", "start", "--always-new-process", "--"]),
    "konsole": (Terminal, ["konsole", "-e"]),
    "zellij": (Inside, ["zellij"]),
    "starship": (Inside, ["starship", "prompt"], 1),
    "neovim": (Inside, ["nvim", "$HOME/a.rs"]),
    "helix": (Inside, ["hx", "$HOME/a.rs"]),
    "btop": (Inside, ["btop"]),
    "lazygit": (Inside, ["lazygit"]),
    "rofi": (Screen, ["rofi", "-show", "run"], 2),
    "warp": (Screen, ["warp-terminal"], 6),
    "sublime": (Screen, ["subl", "--wait", "$HOME/a.rs"], 6),
    "obsidian": (Screen, ["obsidian", *ELECTRON, "--no-sandbox", "obsidian://open?vault=notes"], 8),
    "gitcomet": (Screen, ["gitcomet", "$HOME/work"], 6),
    "smartgit": (Screen, ["smartgit"], 8),
    "claude": (Inside, ["claude"], 6),
    "opencode": (Inside, ["opencode"], 6),
    "yazi": (Inside, ["yazi", "$HOME/work"]),
    "k9s": (Inside, ["k9s"], 4),
    "micro": (Inside, ["micro", "$HOME/a.rs"]),
    "vim": (Inside, ["vim", "$HOME/a.rs"]),
    "lazydocker": (Inside, ["lazydocker"]),
    "cava": (Inside, ["cava"]),
    "gitui": (Inside, ["gitui"]),
    "eza": (Inside, ["eza", "--color=always", "-l", "$HOME"], 1),
    "gnome-terminal": (Terminal, ["gnome-terminal", "--"]),
    "gnome-text-editor": (Screen, ["gnome-text-editor", "$HOME/a.rs"], 3),
    "gedit": (Screen, ["gedit", "$HOME/a.rs"], 3),
}
# So it never asks anyone to sign in, nor reaches its server.
OFFLINE = {"claude": {"CLAUDE_CODE_TMUX_TRUECOLOR": "1", "ANTHROPIC_API_KEY": "bench-no-key", "ANTHROPIC_BASE_URL": "http://127.0.0.1:9", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1", "DISABLE_AUTOUPDATER": "1"}}
WHAT = {"claude": "muted", "lazydocker": "accent", "zellij": "accent", "lazygit": "accent", "gitui": "accent", "eza": "accent", "bat": "syntaxString", "starship": "error", "tmux": "surface", "smartgit": "surface"}
# One of these at a time: opening another only asks the one that's open.
# All of an Obsidian window that never opened its notes, as when no file watcher is left.
EMPTY = {"#1c1c1c"}
SINGLE = {"gnome-text-editor", "gedit", "smartgit", "gitcomet", "vesktop", "obsidian", "warp"}
CANT = {"vesktop": "It needs someone signed in to Discord. By hand, on its sign-in page, version 1.7.3: a first theme only showed after a restart, a later one and its own colors at once."}
VERSION = {"neovim": "nvim", "helix": "hx", "vscode": "code", "vscodium": "codium", "sublime": "subl", "warp": "warp-terminal"}

GIVEN = {}


def version(app, home):
    """What the program says, or its package. Some can't say: give those as `obsidian=1.12.7`."""
    if app in GIVEN:
        return GIVEN[app]
    flags = {"cava": "-v", "k9s": "version", "micro": "-version", "tmux": "-V", "rofi": "-version", "ghostty": "+version", "warp": None, "smartgit": None, "gitcomet": None, "obsidian": None}
    program = VERSION.get(app, app)
    flag = flags.get(app, "--version")

    def number(said):
        named = re.search(r"(?<=[ ,]version=)[\d.]+", said)
        return named or re.search(r"\d+\.[\w.]+|\d{4,}", said)

    found = flag and number(sp.run([program, flag], env=home.env, stdin=sp.DEVNULL, capture_output=True, text=True, timeout=20).stdout)
    if not found and shutil.which("rpm") and (path := shutil.which(program, path=PATH)):
        done = sp.run(["rpm", "-qf", "--qf", "%{VERSION}", os.path.realpath(path)], capture_output=True, text=True)
        found = done.returncode == 0 and number(done.stdout)
    return found.group(0) if found else None


def can_watch(wanted=3):
    """Whether apps can still watch files. A person may only have so many watchers, and
    past that an app misses every change without a word."""
    from ctypes import CDLL

    made = [CDLL(None).inotify_init() for _ in range(wanted)]
    for one in made:
        if one >= 0:
            os.close(one)
    return min(made) >= 0


def measure(app, tools):
    if until(can_watch, bool, 45) is None:
        raise RuntimeError("no watchers left: see fs.inotify.max_user_instances")
    home = Home(app)
    try:
        fill = lambda text: text.replace("$HOME", home.path)
        write(home.path + "/a.rs", '// note\nfn main() { let x = "text"; println!("{}", 12); }\n')
        os.makedirs(home.path + "/work")
        sp.run(["git", "init", "-q", home.path + "/work"], env=home.env)
        for path, text in SETTINGS.get(app, {}).items():
            write(f"{home.path}/{path}", fill(text))
        for name, value in DCONF.get(app, {}).items():
            sp.run(["dconf", "write", name, value], env=home.env, check=True)
        folder = os.path.commonpath([os.path.dirname(name) for name in DCONF.get(app, {"/a": 0})])
        kept = lambda: app in DCONF and sp.run(["dconf", "dump", folder + "/"], env=home.env, capture_output=True, text=True, check=True).stdout
        home.env.update(OFFLINE.get(app, {}))
        if app == "cava":
            os.mkfifo(home.path + "/sound")
            home.run(["sh", "-c", f"while :; do head -c 4096 /dev/urandom; sleep 0.05; done > {home.path}/sound"])
            home.helpers |= {k.pid for k in home.kids}
        if app == "foot":
            home.run(["mutter", "--headless", "--wayland", "--no-x11", "--virtual-monitor", "1100x750", "--wayland-display", "bench-0"])
            home.env.update(WAYLAND_DISPLAY="bench-0", XDG_SESSION_TYPE="wayland")
            time.sleep(3)
            home.helpers |= {k.pid for k in home.kids}
        kind, args, *warm = APPS[app]
        one = kind(home, [fill(a) for a in args], *warm)

        def wear(*what):
            done = sp.run([tools["test"], "follow::tests::wear", "--ignored", "--exact", "--nocapture"], env={**home.env, "WEAR": " ".join([app, *what])}, capture_output=True, text=True)
            if done.returncode:
                raise RuntimeError(done.stdout[-400:] + done.stderr[-400:])
            return done.stdout

        def cli(*args):
            done = sp.run([tools["program"], *args, "--app", app, "--yes", "--server", "http://127.0.0.1:9"], env=home.env, capture_output=True, text=True, stdin=sp.DEVNULL)
            if done.returncode:
                raise RuntimeError(done.stdout[-400:] + done.stderr[-400:])

        def shows(wanted, change, patience=6):
            """What it took for one of these colors to show that weren't there before."""
            if near(wanted, one.seen()) and not isinstance(one, Inside):
                raise RuntimeError(f"{wanted} was there before")
            if not can_watch(1):
                raise RuntimeError("no watchers left: see fs.inotify.max_user_instances")
            since = time.time()
            change()
            if until(one.seen, lambda seen: near(wanted, seen), patience) is not None:
                return round(time.time() - since, 1)
            if one.back() and until(one.seen, lambda seen: near(wanted, seen), 2) is not None:
                return "return"
            one.stop()
            one.start()
            if until(one.seen, lambda seen: near(wanted, seen), 9) is not None:
                return "restart" if app in SINGLE else "fresh"
            raise RuntimeError(f"{wanted} never showed, only {one.seen()}")

        key = WHAT.get(app, "background")
        if key == "syntaxString":
            of = lambda theme: THEMES[theme]["modes"]["dark"]["overrides"]["syntaxString"].lower()
        else:
            of = lambda theme: color(theme, key)
        if app == "warp":
            one.clicks = [(640, 476), (477, 735), (477, 735), (380, 735), (784, 459)]
        if not version(app, home):
            raise RuntimeError(f"which version is it? Run it as {app}=1.2.3")
        row = {"version": version(app, home), "on": datetime.date.today().isoformat()}
        # The first time, many look or ask otherwise, and make their settings.
        if kind is Screen and app != "rofi":
            one.start()
            one.stop()
        one.start()
        own, had = one.seen(), kept()
        row["first"] = shows({of("dracula")}, lambda: wear("github", "dracula"))
        row["change"] = shows({of("nord")}, lambda: wear("github", "nord"))
        row["named"] = shows({of("gruvbox")}, lambda: cli("apply", "gruvbox", "--mode", "dark"))
        cli("undo")
        # A window from before the hub could go back, so this one starts in the theme.
        one.stop()
        one.start()
        mine = own - one.seen()
        if not mine:
            raise RuntimeError(f"its own colors are the theme's: {own}")
        row["own"] = shows(mine, wear)
        if kept() != had:
            raise RuntimeError(f"dconf had {had}, and now {kept()}")
        if app in ("gitcomet", "smartgit", "gnome-text-editor"):
            home.stop()
            one.start()
            before = wear("github", "nord", "restart")
            took = until(one.seen, lambda seen: near({of("nord")}, seen), 25)
            row["restarted"] = took is not None and before.split("BEHIND ")[1:][0].startswith("true") and before.split("BEHIND ")[2].startswith("false")
        return row
    except Exception:
        # What it showed then.
        if os.path.exists(home.path + "/shot.png"):
            shutil.copy(home.path + "/shot.png", f"{tempfile.gettempdir()}/bench-{app}.png")
        raise
    finally:
        home.end()


def tools():
    """This crate's program and its tests, one of which dresses an app as the hub does."""
    found = {}
    for args in (["build"], ["test", "--no-run"]):
        out = sp.run(["cargo", *args, "-p", "themespace-cli", "--message-format=json"], cwd=CRATE, stdout=sp.PIPE, text=True, check=True).stdout
        for line in out.splitlines():
            line = json.loads(line)
            if line.get("executable") and line["target"]["name"] == "themespace":
                found["test" if line["profile"]["test"] else "program"] = line["executable"]
    return found


def main():
    asked = sys.argv[1:] or [*APPS, *CANT]
    GIVEN.update(one.split("=", 1) for one in asked if "=" in one)
    asked = [one.split("=")[0] for one in asked]
    built = tools()
    results = {}
    wait = threading.Semaphore(int(os.environ.get("BENCH_JOBS", 3)))

    def go(app):
        with wait:
            program = VERSION.get(app, app)
            if app in CANT:
                row = {"why": CANT[app]}
            elif not shutil.which(program, path=PATH):
                row = {"why": f"{program} isn't on this computer."}
            else:
                try:
                    row = measure(app, built)
                except Exception as problem:
                    print(f"{app:10} FAILED {type(problem).__name__}: {problem}"[:700], flush=True)
                    return
            print(f"{app:10} {json.dumps(row)}", flush=True)
            results[app] = row
            keep(results)

    all = [threading.Thread(target=go, args=(app,)) for app in asked]
    for one in all:
        one.start()
    for one in all:
        one.join()


def keep(results):
    with KEEPING:
        if os.path.exists(RESULTS):
            results = {**json.load(open(RESULTS)), **results}
        lines = [f'  "{app}": {json.dumps(results[app], ensure_ascii=False)}' for app in sorted(results)]
        write(RESULTS, "{\n" + ",\n".join(lines) + "\n}\n")


main()
