"""ThemeSpace in gedit. Its side panel lists the themes, and picking one changes every app
in the group. The ThemeSpace hub writes this file."""
import json
import os

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("GtkSource", "300")
from gi.repository import Gdk, Gedit, Gio, GLib, GObject, Gtk, GtkSource, Pango  # noqa: E402

PROGRAM = "@PROGRAM@"
STYLES = "@STYLES@"
SWATCHES = ("background", "surface", "muted", "accent", "syntaxString", "syntaxKeyword", "syntaxNumber")


def color(text):
    found = Gdk.RGBA()
    found.parse(text)
    return found


class ThemeSpacePlugin(GObject.Object, Gedit.WindowActivatable):
    __gtype_name__ = "ThemeSpacePlugin"
    window = GObject.Property(type=Gedit.Window)

    def do_activate(self):
        self.box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6, margin=8)
        self.others = Gtk.Label(xalign=0, wrap=True, no_show_all=True)
        self.others.get_style_context().add_class("dim-label")
        self.find = Gtk.SearchEntry(placeholder_text="Find a theme")
        self.find.connect("search-changed", lambda _: self.list.invalidate_filter())
        self.list = Gtk.ListBox(selection_mode=Gtk.SelectionMode.NONE)
        self.list.set_filter_func(lambda row: self.find.get_text().lower() in row.theme["name"].lower())
        self.list.connect("row-activated", lambda _, row: self.ask([row.theme["id"]]))
        scrolls = Gtk.ScrolledWindow(vexpand=True, hscrollbar_policy=Gtk.PolicyType.NEVER, shadow_type=Gtk.ShadowType.IN)
        scrolls.add(self.list)
        for one in (self.find, self.others, scrolls):
            self.box.pack_start(one, one is scrolls, True, 0)
        self.box.show_all()
        self.panel = self.window.get_side_panel()
        self.panel.add_titled(self.box, "ThemeSpace", "ThemeSpace")
        self.seen = self.looks()
        self.box.connect("map", lambda _: self.load())
        # gedit doesn't look for new colors by itself.
        self.timer = GLib.timeout_add_seconds(1, self.look)

    def do_deactivate(self):
        GLib.source_remove(self.timer)
        self.panel.remove(self.box)

    def looks(self):
        """When each of the hub's color files last changed."""
        try:
            return {one.name: one.stat().st_mtime_ns for one in os.scandir(STYLES) if "themespace" in one.name}
        except OSError:
            return {}

    def look(self):
        now = self.looks()
        if now != self.seen:
            self.seen = now
            manager = GtkSource.StyleSchemeManager.get_default()
            manager.force_rescan()
            for document in self.window.get_documents():
                scheme = document.get_style_scheme()
                fresh = scheme and manager.get_scheme(scheme.get_id())
                if fresh and "themespace" in fresh.get_id():
                    document.set_style_scheme(fresh)
            if self.box.get_mapped():
                self.load()
        return True

    def ask(self, args, done=None):
        try:
            child = Gio.Subprocess.new([PROGRAM, "pick", "--app", "gedit"] + args, Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE)
        except GLib.Error:
            return self.say("The hub's program isn't at %s any more." % PROGRAM)

        def heard(child, result):
            _, out, wrong = child.communicate_utf8_finish(result)
            if not child.get_successful():
                self.say(wrong.strip())
            elif done:
                done(out)

        child.communicate_utf8_async(None, None, heard)

    def say(self, text):
        self.others.set_text(text)
        self.others.show()

    def load(self):
        self.ask(["--json"], self.show)

    def show(self, text):
        every = json.loads(text)
        self.others.set_visible(bool(every["others"]))
        self.others.set_text("Themes here also change " + ", ".join(every["others"]))
        for row in self.list.get_children():
            row.destroy()
        for theme in every["themes"]:
            row = Gtk.ListBoxRow()
            row.theme = theme
            line = Gtk.Box(spacing=8, margin=6)
            swatch = Gtk.DrawingArea(width_request=56, height_request=16, valign=Gtk.Align.CENTER)
            swatch.connect("draw", self.draw, theme["dark"] or theme["light"])
            line.pack_start(swatch, False, False, 0)
            line.pack_start(Gtk.Label(label=theme["name"], xalign=0, ellipsize=Pango.EllipsizeMode.END), True, True, 0)
            if theme["id"] in (every["light"], every["dark"]):
                line.pack_start(Gtk.Image(icon_name="object-select-symbolic"), False, False, 0)
            row.add(line)
            self.list.add(row)
        self.list.show_all()

    def draw(self, area, cr, colors):
        width = area.get_allocated_width() / len(SWATCHES)
        for i, name in enumerate(SWATCHES):
            Gdk.cairo_set_source_rgba(cr, color(colors[name]))
            cr.rectangle(i * width, 0, width + 1, area.get_allocated_height())
            cr.fill()
