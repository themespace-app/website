"""ThemeSpace in Sublime Text. "ThemeSpace: Themes" lists the themes, and picking one
changes every app in the group. The ThemeSpace hub writes this file."""
import html
import json
import subprocess
import threading

import sublime
import sublime_plugin

PROGRAM = "@PROGRAM@"
APP = "sublime"
SWATCHES = ("background", "surface", "muted", "accent", "syntaxString", "syntaxKeyword", "syntaxNumber")


def ask(args, done=None):
    """Off to the side, so Sublime never waits."""

    def work():
        try:
            out = subprocess.run([PROGRAM, "pick", "--app", APP] + args, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        except OSError:
            sublime.set_timeout(lambda: sublime.error_message("ThemeSpace: the hub's program isn't at %s any more." % PROGRAM))
            return
        if out.returncode:
            text = out.stderr.decode("utf-8", "replace").strip()
            sublime.set_timeout(lambda: sublime.error_message("ThemeSpace: " + text))
        elif done:
            sublime.set_timeout(lambda: done(out.stdout.decode("utf-8")))

    threading.Thread(target=work).start()


def look(theme):
    colors = theme["dark"] or theme["light"]
    return "".join('<span style="color:%s">██</span>' % colors[name] for name in SWATCHES)


class ThemespaceCommand(sublime_plugin.WindowCommand):
    def run(self, mode="both"):
        ask(["--json"], lambda text: self.show(json.loads(text), mode))

    def show(self, every, mode):
        themes = [theme for theme in every["themes"] if mode == "both" or theme[mode]]
        items = []
        for theme in themes:
            worn = [name for name in ("light", "dark") if every[name] == theme["id"]]
            only = "" if theme["light"] and theme["dark"] else "Only light" if theme["light"] else "Only dark"
            note = "On" if len(worn) == 2 else "On in %s mode" % worn[0] if worn else only
            items.append(sublime.QuickPanelItem(theme["name"], look(theme), note, (sublime.KIND_ID_COLOR_ACCENT, "●", "On") if worn else sublime.KIND_AMBIGUOUS))
        others = every["others"]
        hint = "Pick a theme" if mode == "both" else "Pick a theme for %s mode" % mode
        if others:
            hint += ". It also changes " + ", ".join(others)
        self.window.show_quick_panel(items, lambda i: i >= 0 and ask([themes[i]["id"], "--mode", mode]), placeholder=hint)
