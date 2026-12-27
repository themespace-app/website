"""ThemeSpace in kitty. Its key lists the themes, and picking one changes every app in the
group. The ThemeSpace hub writes this file."""
import json
import subprocess

from kittens.tui.handler import Handler
from kittens.tui.loop import Loop
from kittens.tui.operations import styled

PROGRAM = "@PROGRAM@"
MODES = ("both", "light", "dark")
SWATCHES = ("background", "surface", "muted", "accent", "syntaxString", "syntaxKeyword", "syntaxNumber")


def run(*args):
    """What it says, and whether it worked."""
    try:
        out = subprocess.run([PROGRAM, "pick", "--app", "kitty", *args], stdin=subprocess.DEVNULL, capture_output=True, text=True)
    except OSError:
        return f"The hub's program isn't at {PROGRAM} any more.", False
    return (out.stdout, True) if out.returncode == 0 else (out.stderr.strip(), False)


def paint(color, back=False):
    r, g, b = (int(color[i : i + 2], 16) for i in (1, 3, 5))
    return f"\x1b[{48 if back else 38};2;{r};{g};{b}m"


class ThemeSpace(Handler):
    def __init__(self, every):
        self.every, self.mode, self.find, self.at, self.picked = every, 0, "", 0, None

    def half(self, theme):
        mode = MODES[self.mode]
        return theme[mode] if mode != "both" else theme["dark"] or theme["light"]

    def initialize(self):
        self.cmd.set_cursor_visible(False)
        self.cmd.set_window_title("ThemeSpace")
        self.draw_screen()

    def finalize(self):
        self.cmd.set_cursor_visible(True)

    @Handler.atomic_update
    def draw_screen(self):
        every = self.every
        self.shown = [t for t in every["themes"] if self.half(t) and self.find.lower() in t["name"].lower()]
        self.at = max(0, min(self.at, len(self.shown) - 1))
        c = self.half(self.shown[self.at]) if self.shown else every["themes"][0]["dark"] or every["themes"][0]["light"]
        base = paint(c["background"], True) + paint(c["foreground"])
        quiet, accent = paint(c["muted"]), paint(c["accent"])
        rows, cols = self.screen_size.rows, self.screen_size.cols
        lines = ["", f"  {accent}\x1b[1mThemeSpace\x1b[22m", f"  {accent}› {paint(c['foreground'])}{self.find}{accent}▏", ""]
        room = max(1, rows - 8)
        first = max(0, min(self.at - room // 2, len(self.shown) - room))
        for i, theme in enumerate(self.shown[first : first + room], first):
            on = theme["id"] in (every["light"], every["dark"])
            back = paint(c["hover"], True) if i == self.at else ""
            swatches = "".join(paint(self.half(theme)[name]) + "██" for name in SWATCHES)
            lines.append(f"{back}  {swatches}  {accent}{'●' if on else ' '} {paint(c['foreground'])}{theme['name'][: max(0, cols - 22)]}\x1b[K")
        if not self.shown:
            lines.append("  No theme by that name")
        lines += [""] * (rows - 3 - len(lines))
        others = ", ".join(every["others"])
        lines.append(f"  {quiet}Also changes {others}" if others else "")
        mode = MODES[self.mode]
        lines.append(f"  {quiet}Enter puts on · Tab: for {'light and dark' if mode == 'both' else mode} · Esc closes")
        self.write("\x1b[H")
        self.write("\r\n".join(f"{base}{line}{'' if line.endswith(chr(27) + '[K') else chr(27) + '[K'}" for line in lines) + base + "\x1b[J\x1b[0m")

    def on_text(self, text, in_bracketed_paste=False):
        self.find, self.at = self.find + text, 0
        self.draw_screen()

    def on_key(self, event):
        moves = {"UP": -1, "DOWN": 1, "PAGE_UP": -10, "PAGE_DOWN": 10}
        if event.matches("esc"):
            self.quit_loop(0)
        elif event.matches("enter") or event.matches("kp_enter"):
            self.picked = self.shown[self.at]["id"] if self.shown else None
            self.quit_loop(0)
        elif event.matches("tab"):
            self.mode = (self.mode + 1) % 3
            self.draw_screen()
        elif event.matches("backspace"):
            self.find, self.at = self.find[:-1], 0
            self.draw_screen()
        else:
            for key, by in moves.items():
                if event.matches(key.lower()):
                    self.at += by
                    self.draw_screen()

    def on_resize(self, size):
        super().on_resize(size)
        self.draw_screen()

    def on_interrupt(self):
        self.quit_loop(0)

    on_eot = on_interrupt


def main(args):
    said, worked = run("--json")
    if worked:
        handler = ThemeSpace(json.loads(said))
        Loop().loop(handler)
        if not handler.picked:
            return
        said, worked = run(handler.picked, "--mode", MODES[handler.mode])
    if not worked:
        print(styled("ThemeSpace: ", bold=True) + said)
        input("Press Enter to close.")
