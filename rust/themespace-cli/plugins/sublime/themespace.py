"""ThemeSpace in Sublime Text. "ThemeSpace: Themes" lists the themes, and picking one
changes every app in the group. The ThemeSpace hub writes this file."""
import json
import subprocess
import threading

import sublime
import sublime_plugin

PROGRAM = "@PROGRAM@"
APP = "sublime"
SWATCHES = ("background", "surface", "muted", "accent", "syntaxString", "syntaxKeyword", "syntaxNumber")


def ask(*args):
    """What the hub's program says, or nothing once it said what's wrong."""
    try:
        out = subprocess.run([PROGRAM, "pick", "--app", APP] + list(args), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=20)
        if not out.returncode:
            return out.stdout.decode("utf-8")
        wrong = out.stderr.decode("utf-8", "replace").strip()
    except OSError:
        wrong = "the hub's program isn't at %s any more." % PROGRAM
    except subprocess.TimeoutExpired:
        wrong = "the hub's program didn't answer."
    sublime.set_timeout(lambda: sublime.error_message("ThemeSpace: " + wrong))


class ThemespaceCommand(sublime_plugin.WindowCommand):
    def run(self, theme, mode="both"):
        # Off to the side, as it waits for every app.
        threading.Thread(target=ask, args=(theme, "--mode", mode)).start()

    def input(self, args):
        every = ask("--json")
        return Themes(json.loads(every), args.get("mode", "both")) if every else None


class Themes(sublime_plugin.ListInputHandler):
    def __init__(self, every, mode):
        self.every, self.mode = every, mode
        self.themes = {theme["id"]: theme for theme in every["themes"] if mode == "both" or theme[mode]}

    def name(self):
        return "theme"

    def placeholder(self):
        others = self.every["others"]
        hint = "Pick a theme" if self.mode == "both" else "Pick a theme for %s mode" % self.mode
        return hint + (". It also changes " + ", ".join(others) if others else "")

    def list_items(self):
        items = []
        for theme in self.themes.values():
            worn = [name for name in ("light", "dark") if self.every[name] == theme["id"]]
            only = "" if theme["light"] and theme["dark"] else "Only light" if theme["light"] else "Only dark"
            note = "On" if len(worn) == 2 else "On in %s mode" % worn[0] if worn else only
            items.append(sublime.ListInputItem(theme["name"], theme["id"], annotation=note))
        return items

    def preview(self, id):
        """The colors of the one that's chosen, as the list itself can't show any."""
        theme = self.themes.get(id)
        if not theme:
            return ""
        colors = theme.get(self.mode) or theme["dark"] or theme["light"]
        return sublime.Html("".join('<span style="color:%s">████</span>' % colors[name] for name in SWATCHES))
