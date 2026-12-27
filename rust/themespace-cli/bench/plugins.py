#!/usr/bin/env python3
"""ThemeSpace inside each app, tried in the real one.

    bench/plugins.py               every app
    bench/plugins.py neovim vim    only these

Each app runs in a home of its own, in one group with Alacritty and with the hub's window
closed. This opens ThemeSpace the way a person would, leaves it, picks a theme, and looks
whether both apps changed. Then it takes the app off the hub and compares every settings
file with what was there. It needs what live.py needs, and tmux.
"""
import json, os, re, subprocess as sp, sys, threading, time

here = os.path.dirname(os.path.abspath(__file__))
source = open(here + "/live.py").read()
exec(compile(source.rstrip().removesuffix("main()"), here + "/live.py", "exec"))

NAMES = {"neovim": "Neovim", "vim": "Vim", "micro": "micro", "yazi": "Yazi", "opencode": "OpenCode", "claude": "Claude Code", "lazygit": "Lazygit", "tmux": "tmux", "zellij": "Zellij"}
# How to open it, how to find a theme once it's open, and how to leave without one.
LIST = "Dracula"
OPEN = {
    "neovim": (":ThemeSpace\n", "/^. *. Dracula$\n", "q"),
    "vim": (":ThemeSpace\n", "dracula", "Escape"),
    "micro": ("C-e", "themespace\n", None),
    "yazi": ("T", "dracula", "Escape"),
    "opencode": ("/themespace", "dracula", "Escape"),
    "claude": ("/themespace", "dracula", "Escape"),
    "lazygit": ("M-t", None, "Escape"),
    "tmux": (None, None, None),
}


class Pane:
    """An app in a tmux of its own, which says what's on its screen."""

    def __init__(self, home, args):
        self.home = home
        self.tmux("-f", "/dev/null", "new-session", "-d", "-x", "110", "-y", "36", "-c", home.path + "/work", *args)
        self.tmux("set", "-g", "default-terminal", "tmux-256color")
        self.tmux("set", "-sg", "escape-time", "10")

    def tmux(self, *args):
        return sp.run(["tmux", "-L", "bench", *args], env=self.home.env, capture_output=True, text=True).stdout

    def keys(self, *keys):
        for key in keys:
            named = re.fullmatch(r"(C-|M-|S-)?.|Escape|Enter|Tab|Up|Down|PageDown|BSpace", key)
            self.tmux("send-keys", *([] if named else ["-l"]), key)
            time.sleep(0.25)

    def text(self, colors=False):
        return self.tmux("capture-pane", "-p", *(["-e"] if colors else []))

    def seen(self):
        found = re.findall(r"(?<!\d)[34]8[;:]2[;:]{1,2}?(\d+)[;:](\d+)[;:](\d+)", self.text(True))
        return {"#%02x%02x%02x" % tuple(map(int, m)) for m in found}

    def wait(self, words, secs=10):
        took = until(self.text, lambda text: words in text, secs)
        if took is None:
            raise RuntimeError(f"never said {words!r}:\n{self.text()}")

    def gone(self, words, secs=5):
        if until(self.text, lambda text: words not in text, secs) is None:
            raise RuntimeError(f"still says {words!r}:\n{self.text()}")


def files(home):
    """Every settings file, but for what the hub and the app keep for themselves."""
    found = {}
    for folder in (".config", ".vim", ".claude", "notes/.obsidian"):
        for at, _, names in os.walk(f"{home.path}/{folder}"):
            for name in names:
                path = os.path.join(at, name)
                if "/.config/themespace" not in path and "/plugin-scripts/" not in path and os.path.isfile(path):
                    found[os.path.relpath(path, home.path)] = open(path, "rb").read()
    for name in (".vimrc",):
        if os.path.exists(f"{home.path}/{name}"):
            found[name] = open(f"{home.path}/{name}", "rb").read()
    return found


class Tried:
    def __init__(self, app, tools):
        self.app, self.tools, self.name = app, tools, NAMES.get(app, app)
        self.home = home = Home(app)
        fill = self.fill = lambda text: text.replace("$HOME", home.path)
        write(home.path + "/a.rs", '// note\nfn main() { let x = "text"; println!("{}", 12); }\n')
        os.makedirs(home.path + "/work")
        sp.run(["git", "init", "-q", home.path + "/work"], env=home.env)
        for one in (app, "alacritty"):
            for path, text in SETTINGS.get(one, {}).items():
                write(f"{home.path}/{path}", fill(text))
        home.env.update(OFFLINE.get(app, {}))
        self.shared = home.env["XDG_DATA_HOME"] + "/themespace/hub.json"
        own = lambda name: {"name": name, "by_hub": True, "group": "g", "wears": None}
        write(self.shared, json.dumps({"version": 1, "id": "bench", "apps": {app: own(self.name), "alacritty": own("Alacritty")}, "groups": {"g": {"wears": None}}, "themes": {}}))
        self.before = files(home)
        self.cli("pick", "nord", "--app", app)

    def cli(self, *args):
        done = sp.run([self.tools["program"], *args], env=self.home.env, capture_output=True, text=True, stdin=sp.DEVNULL)
        if done.returncode:
            raise RuntimeError(done.stdout[-400:] + done.stderr[-400:])
        return done.stdout

    def worn(self):
        return json.load(open(self.shared))["groups"]["g"]["wears"]["dark"]["id"]

    def other(self):
        return open(self.home.path + "/.config/alacritty/alacritty.toml").read().lower()

    def spread(self, theme="dracula", secs=8):
        """Whether it reached the group and the other app."""
        if until(lambda: self.worn() == theme and color(theme) in self.other(), bool, secs) is None:
            raise RuntimeError(f"the group has {self.worn()}, not {theme}")

    def take_off(self):
        done = sp.run([self.tools["test"], "follow::tests::wear", "--ignored", "--exact", "--nocapture"], env={**self.home.env, "WEAR": self.app}, capture_output=True, text=True)
        if done.returncode:
            raise RuntimeError(done.stdout[-400:] + done.stderr[-400:])
        now = files(self.home)
        ours = [name for name in now if "themespace" in name.lower()]
        if ours:
            raise RuntimeError(f"left behind: {ours}")
        mine = lambda all: {n: t for n, t in all.items() if "alacritty" not in n and n in self.before}
        changed = [n for n, t in mine(self.before).items() if mine(now).get(n) != t]
        if changed:
            raise RuntimeError(f"not as it was: { {n: (mine(self.before)[n], mine(now).get(n)) for n in changed} }")


class Keys:
    """Types into the window that's open. There's no window manager, so it gets the
    keyboard first."""

    def __init__(self, home):
        from Xlib import XK, X, display
        from Xlib.ext import xtest

        self.home, self.x, self.xk, self.xtest = home, X, XK, xtest
        self.screen = display.Display(home.env["DISPLAY"])

    def focus(self):
        """The top window that's shown and takes the keyboard."""
        for window in reversed(self.screen.screen().root.query_tree().children):
            about, size = window.get_attributes(), window.get_geometry()
            if size.width > 100 and size.height > 60 and about.map_state == self.x.IsViewable and not about.override_redirect:
                window.set_input_focus(self.x.RevertToParent, self.x.CurrentTime)
                return self.screen.sync()

    def press(self, *keys):
        """`ctrl+shift+p`, `Return`, or `text:` and what to type."""
        for key in keys:
            if key.startswith("click:"):
                click(self.home.env["DISPLAY"], *map(int, key[6:].split(",")))
                continue
            if key.startswith("text:"):
                all = [[{" ": "space"}.get(c, c)] for c in key[5:]]
            else:
                all = [key.split("+")]
            for names in all:
                names = [{"ctrl": "Control_L", "shift": "Shift_L"}.get(n, n) for n in names]
                if len(names[-1]) == 1 and names[-1].isupper():
                    names = ["Shift_L", *names]
                codes = [self.screen.keysym_to_keycode(self.xk.string_to_keysym(n)) for n in names]
                for code in codes:
                    self.xtest.fake_input(self.screen, self.x.KeyPress, code)
                for code in codes[::-1]:
                    self.xtest.fake_input(self.screen, self.x.KeyRelease, code)
                self.screen.sync()
                time.sleep(0.06)
            time.sleep(0.3)


def shot(app, home, name):
    if out := os.environ.get("OUT"):
        sp.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "x11grab", "-video_size", "%dx%d" % SIZE, "-i", home.env["DISPLAY"], "-frames:v", "1", f"{out}/{app}-{name}.png"], env=home.env)


# In a window: how it's started, how ThemeSpace is opened, how a theme is found.
WINDOWS = {
    "kitty": (["kitty"], ["ctrl+shift+p", "t"], ["text:dracula"], 3),
    "wezterm": (["wezterm", "start", "--always-new-process"], ["ctrl+shift+p", "text:ThemeSpace Themes", "Return"], ["text:dracula"], 4),
    "sublime": (["subl", "--wait", "$HOME/a.rs"], ["ctrl+shift+p", "text:ThemeSpace Themes", "Return"], ["text:dracula"], 6),
    "obsidian": (["obsidian", *ELECTRON, "--no-sandbox", "obsidian://open?vault=notes"], ["ctrl+p", "text:ThemeSpace", "Return"], ["text:dracula"], 8),
    "rofi": (["rofi", "-show", "themespace"], [], ["text:dracula"], 2),
}


def window(app, tools):
    if until(can_watch, bool, 45) is None:
        raise RuntimeError("no watchers left: see fs.inotify.max_user_instances")
    tried = Tried(app, tools)
    home = tried.home
    try:
        args, start, find, warm = WINDOWS[app]
        args = [tried.fill(a) for a in args]
        one = Screen(home, args, warm)
        one.start()
        keys = Keys(home)

        # It asks before it runs a plugin, and shows its settings after.
        if app == "obsidian":
            keys.focus()
            keys.press("click:703,490")
            time.sleep(2)
            keys.focus()
            keys.press("Escape")
            time.sleep(1)

        def open_it(name):
            keys.focus()
            keys.press(*start)
            time.sleep(1.5)
            keys.focus()
            shot(app, home, name)

        open_it("open")
        # Obsidian's stays, beside the notes.
        keys.press("Escape")
        time.sleep(0.5)
        if tried.worn() != "nord":
            raise RuntimeError("leaving changed it")
        if not start:
            home.stop()
            one.start()
        open_it("open")
        keys.press(*find)
        time.sleep(0.8)
        shot(app, home, "found")
        keys.press("Return")
        tried.spread()
        time.sleep(1)
        if app == "rofi":
            one.start()
        if until(one.seen, lambda seen: near({color("dracula", WHAT.get(app, "background"))}, seen), 6) is None:
            raise RuntimeError(f"it doesn't show it: {one.seen()}")
        shot(app, home, "after")
        home.stop()
        tried.take_off()
        return "ok"
    except Exception:
        shot(app, home, "failed")
        raise
    finally:
        home.end()


def inside(app, tools):
    if app in WINDOWS:
        return window(app, tools)
    tried = Tried(app, tools)
    try:
        args = [tried.fill(a) for a in APPS[app][1]]
        if app == "tmux":
            args = ["env", "-u", "TMUX", "tmux", "-L", "inner"]
        pane = Pane(tried.home, args)
        time.sleep(APPS[app][2] if len(APPS[app]) > 2 else 3)
        TRY[app](tried, pane)
        shows = until(pane.seen, lambda seen: near({color("dracula", WHAT.get(app, "background"))}, seen), 6)
        if shows is None and app not in LATER:
            raise RuntimeError(f"it doesn't show it: {pane.seen()}\n{pane.text()}")
        pane.tmux("kill-server")
        time.sleep(0.5)
        tried.take_off()
        return "ok"
    finally:
        tried.home.end()


# Shown the next time they're opened.
LATER = {"yazi", "lazygit"}


def picture(app, pane, name="open"):
    """Its screen with the colors, to look at."""
    if out := os.environ.get("OUT"):
        write(f"{out}/{app}-{name}.ansi", pane.text(True))


def typed(start, find="dracula", leave="Escape"):
    """Opened with a command, and a theme found by typing its name."""

    def run(tried, pane):
        pane.keys(*start)
        pane.wait("Also changes Alacritty")
        picture(tried.app, pane)
        pane.keys(leave)
        pane.gone("Also changes Alacritty")
        assert tried.worn() == "nord", "leaving changed it"
        pane.keys(*start)
        pane.wait("Also changes Alacritty")
        pane.keys(*([find] if isinstance(find, str) else find))
        time.sleep(0.6)
        picture(tried.app, pane, "found")
        pane.keys("Enter")
        tried.spread()

    return run


def neovim(tried, pane):
    pane.keys(":ThemeSpace", "Enter")
    pane.wait("Also changes Alacritty")
    picture("neovim", pane)
    pane.keys("q")
    pane.gone("Also changes Alacritty")
    assert tried.worn() == "nord", "leaving changed it"
    pane.keys(":ThemeSpace", "Enter")
    pane.wait("Also changes Alacritty")
    pane.keys("/Dracula", "Enter")
    time.sleep(0.5)
    picture("neovim", pane, "found")
    pane.keys("Enter")
    tried.spread()


def micro(tried, pane):
    pane.keys("C-e", "themespace", "Enter")
    pane.wait("Also changes Alacritty")
    picture("micro", pane)
    pane.keys("C-q")
    pane.gone("Also changes Alacritty")
    assert tried.worn() == "nord", "leaving changed it"
    pane.keys("C-e", "themespace", "Enter")
    pane.wait("Also changes Alacritty")
    pane.keys("C-f", "Dracula", "Enter")
    picture("micro", pane, "found")
    pane.keys("Enter")
    tried.spread()


def opencode(tried, pane):
    # It starts a server the first time.
    pane.wait("Ask anything", 25)
    for find in (False, True):
        pane.keys("/themespace")
        time.sleep(1)
        pane.keys("Enter")
        pane.wait("also for Alacritty")
        time.sleep(0.5)
        if not find:
            picture("opencode", pane)
            pane.keys("Escape")
            pane.gone("also for Alacritty")
            assert tried.worn() == "nord", "leaving changed it"
    pane.keys("dracula")
    time.sleep(0.6)
    picture("opencode", pane, "found")
    pane.keys("Enter")
    tried.spread()


def claude(tried, pane):
    # It finds what's in the real home above this one, and asks.
    if "external" in pane.text():
        pane.keys("Escape")
        time.sleep(2)
    for find in (False, True):
        pane.keys("/themespace")
        time.sleep(1)
        pane.keys("Enter")
        pane.wait("Also changes Alacritty")
        if not find:
            picture("claude", pane)
            pane.keys("Escape")
            pane.gone("Also changes Alacritty")
            assert tried.worn() == "nord", "leaving changed it"
    pane.keys("dracula")
    time.sleep(1)
    picture("claude", pane, "found")
    pane.keys("Enter")
    tried.spread()


def tmux(tried, pane):
    """The app is the inner one."""
    for find in (False, True):
        pane.keys("C-b", ":", "themespace", "Enter")
        pane.wait("also changes Alacritty")
        if not find:
            picture("tmux", pane)
            pane.keys("q")
            pane.gone("also changes Alacritty")
            assert tried.worn() == "nord", "leaving changed it"
    pane.keys("/")
    pane.wait("Find a theme")
    pane.keys("dracula", "Enter")
    pane.wait("Dracula")
    picture("tmux", pane, "found")
    pane.keys("Enter")
    tried.spread()


def lazygit(tried, pane):
    for find in (False, True):
        pane.keys("M-t")
        pane.wait("for the whole group")
        pane.wait("Nord")
        assert "no value" not in pane.text(), "a row that's no theme"
        if not find:
            picture("lazygit", pane)
            pane.keys("Escape")
            pane.gone("for the whole group")
            assert tried.worn() == "nord", "leaving changed it"
    pane.keys("/", "Dracula", "Enter")
    time.sleep(0.6)
    picture("lazygit", pane, "found")
    pane.keys("Enter")
    tried.spread()


def zellij(tried, pane):
    pane.keys("M-t")
    time.sleep(1.5)
    picture("zellij", pane, "asks")
    pane.keys("y")
    pane.wait("Also changes Alacritty")
    picture("zellij", pane)
    pane.keys("Escape")
    pane.gone("Also changes Alacritty")
    assert tried.worn() == "nord", "leaving changed it"
    pane.keys("M-t")
    pane.wait("Also changes Alacritty")
    pane.keys("dracula")
    time.sleep(0.6)
    picture("zellij", pane, "found")
    pane.keys("Enter")
    tried.spread()


TRY = {
    "claude": claude,
    "tmux": tmux,
    "lazygit": lazygit,
    "zellij": zellij,
    "neovim": neovim,
    "vim": typed([":ThemeSpace", "Enter"]),
    "micro": micro,
    "opencode": opencode,
    "yazi": typed(["T"], ["/", "Dracula", "Enter"]),
}


def main():
    asked = sys.argv[1:] or [*TRY, *WINDOWS]
    built = tools() if "PROGRAM" not in os.environ else {"program": os.environ["PROGRAM"], "test": os.environ["TEST"]}
    failed, wait = [], threading.Semaphore(int(os.environ.get("BENCH_JOBS", 4)))

    def go(app):
        with wait:
            try:
                print(f"{app:10} {inside(app, built)}", flush=True)
            except Exception as problem:
                failed.append(app)
                print(f"{app:10} FAILED {type(problem).__name__}: {problem}"[:4500], flush=True)

    all = [threading.Thread(target=go, args=(app,)) for app in asked]
    [one.start() for one in all]
    [one.join() for one in all]
    sys.exit(bool(failed))


main()
