// A theme picked in VS Code's panel reaches the hub's other apps, and the hub's reach the
// panel. `hub.py` starts it.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { chromium } from "playwright-core";

const { PORT, SETTINGS, OUT, HUB, APP, NAME, PROGRAM, HOME, DISPLAY } = process.env;
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
async function until(look, what, ms = 12000) {
  const since = Date.now();
  let last;
  while (Date.now() - since < ms) {
    try {
      last = await look();
      if (last) return ((Date.now() - since) / 1000).toFixed(1);
    } catch (error) {
      last = error;
    }
    await wait(50);
  }
  throw new Error(`${what} never happened: ${last}`);
}
const themes = JSON.parse(readFileSync(new URL("../../core/rust/themespace/data/themes.json", import.meta.url)));
const find = (id) => themes.find((theme) => theme.id === id);
const of = (id, mode) => find(id).modes[mode].background.toLowerCase();

let browser, page;
await until(async () => (browser = await chromium.connectOverCDP(`http://127.0.0.1:${PORT}`)), "VS Code opening", 30000);
await until(async () => {
  page = browser.contexts()[0].pages().find((page) => page.url().includes("workbench"));
  return page && (await page.locator(".monaco-workbench .activitybar").count());
}, "the window");
await wait(3000);
const background = () =>
  page.evaluate(() =>
    getComputedStyle(document.querySelector(".monaco-workbench")).getPropertyValue("--vscode-editor-background").trim(),
  );
const first = await background();
const untouched = readFileSync(SETTINGS, "utf8");

const shared = `${HOME}/.local/share/themespace/hub.json`;
const board = (wears) => ({
  version: 1,
  id: "0123456789abcdef",
  apps: wears
    ? {
        [APP]: { name: NAME, by_hub: true, group: "g", wears },
        alacritty: { name: "Alacritty", by_hub: true, group: "g", wears },
      }
    : {},
  groups: wears ? { g: { wears } } : {},
  themes: {},
});
const share = (wears) => {
  mkdirSync(dirname(shared), { recursive: true, mode: 0o700 });
  writeFileSync(shared, JSON.stringify(board(wears)));
};
const group = () => Object.values(JSON.parse(readFileSync(shared, "utf8")).groups)[0].wears;
const alacritty = () => execFileSync("grep", ["-rhoi", 'background *= *"#[0-9a-f]*"', `${HOME}/.config/alacritty`]).toString().toLowerCase();
const open = () => spawn(HUB, ["hub", "--server", "http://127.0.0.1:1"], { stdio: ["ignore", "ignore", "inherit"] });
const picture = (name) => page.screenshot({ path: `${OUT}/${name}.png` });
const screen = (name) =>
  execFileSync("ffmpeg", ["-loglevel", "error", "-y", "-f", "x11grab", "-i", DISPLAY, "-frames:v", "1", `${OUT}/${name}.png`]);
/** Puts the hub's window behind VS Code, which covers it. */
const cover = () =>
  execFileSync("/usr/bin/python3", ["-c", `
import os
from ctypes import *
x = CDLL("libX11.so.6")
x.XOpenDisplay.restype = c_void_p
x.XDefaultRootWindow.restype = c_ulong
d = c_void_p(x.XOpenDisplay(os.environ["DISPLAY"].encode()))
root, up, all, count = c_ulong(), c_ulong(), POINTER(c_ulong)(), c_uint()
x.XQueryTree(d, c_ulong(x.XDefaultRootWindow(d)), byref(root), byref(up), byref(all), byref(count))
x.XLowerWindow(d, c_ulong(all[count.value - 1]))
x.XSync(d, 0)
`]);
/** Undo in the hub's note, in its window. */
const undo = () =>
  execFileSync("/usr/bin/python3", ["-c", `
import os, time
from ctypes import CDLL, c_void_p
x, t = CDLL("libX11.so.6"), CDLL("libXtst.so.6")
x.XOpenDisplay.restype = c_void_p
d = c_void_p(x.XOpenDisplay(os.environ["DISPLAY"].encode()))
t.XTestFakeMotionEvent(d, -1, 794, 710, 0)
x.XFlush(d); time.sleep(.3)
for down in (1, 0): t.XTestFakeButtonEvent(d, 1, down, 0); x.XFlush(d); time.sleep(.1)
`]);

share({ light: find("github"), dark: find("dracula") });
let hub = open();
const both = async (id, mode, what) => {
  let last;
  const shown = await until(async () => (last = await background()) === of(id, mode), what).catch(() => {
    throw new Error(`${what}: wanted ${of(id, mode)}, VS Code shows ${last}`);
  });
  console.log(`ok ${what} (${shown}s)`);
};
/** The other app wears a dark theme, and so says the board. */
const spread = async (id, what) => {
  const took = await until(() => alacritty().includes(of(id, "dark")) && group().dark.id === id, `${what} in Alacritty`);
  console.log(`ok ${what}, in Alacritty too (${took}s)`);
};
const seen = new Set();
await until(async () => seen.add(await background()).has(of("dracula", "dark")), "the hub's first theme in an open VS Code", 30000);
await wait(500);
seen.add(await background());
assert.deepEqual([...seen], [first, of("dracula", "dark")]);
console.log("ok an open VS Code shows the hub's first theme, never another");
let panel;
await page.getByRole("tab", { name: "ThemeSpace" }).first().click();
await until(async () => {
  for (const frame of page.frames()) if (await frame.locator(".tsp, [class*=tsp]").count().catch(() => 0)) panel = frame;
  return panel;
}, "the panel, without a restart");
const on = (name) => panel.locator(`.tsp-circle[aria-pressed="true"]`).evaluateAll((all, name) => all.some((one) => (one.getAttribute("aria-label") ?? "").includes(name)), name);
const pick = (name) => panel.getByRole("button", { name, exact: true }).first().click();
const tile = (name) => panel.getByText(name, { exact: true }).first().click();
if (process.env.LOOK) console.log(await panel.locator("button").evaluateAll((all) => all.map((b) => `${b.getAttribute("aria-label")}:${b.className}:${b.getAttribute("aria-pressed")}`)));
await until(() => panel.getByText("Themes here also change Alacritty").count(), "the panel naming the other app");
await wait(500);
await picture("hub-panel");

await pick("Orchid");
await both("orchid", "dark", "a theme picked in the panel");
await spread("orchid", "it");
await wait(1200);
screen("hub-window");
undo();
await both("dracula", "dark", "undone in the hub");
await spread("dracula", "undone");
await until(() => on("Dracula"), "the panel showing the hub's theme as chosen");
console.log("ok the panel shows it as chosen");

cover();
await wait(300);
screen("hub-covered");
await pick("Comfy");
await wait(60);
await pick("Orchid");
await wait(60);
await pick("Matcha");
await spread("matcha", "the last of three quick picks");
await wait(2500);
assert.equal(await background(), of("matcha", "dark"));
assert.equal(group().dark.id, "matcha");
console.log("ok and it stays");

const before = readFileSync(shared, "utf8");
await tile("Light");
await both("matcha", "light", "Light in the panel");
await wait(1500);
assert.equal(readFileSync(shared, "utf8"), before, "Light changed the group");
await pick("Orchid");
await spread("orchid", "a theme picked in light");
await tile("Dark");
await both("orchid", "dark", "dark again, in the new theme");

hub.kill();
await until(async () => !(await panel.getByText("also change").count()), "the panel naming nobody once the hub is closed");
console.log("ok it names nobody once the hub is closed");
await pick("Matcha");
await both("matcha", "dark", "a theme picked without the hub");
assert.equal(group().dark.id, "orchid");
hub = open();
await spread("matcha", "once the hub is open again");
hub.kill();
await wait(500);

writeFileSync(SETTINGS, readFileSync(SETTINGS, "utf8").replace('"ThemeSpace Dark"', '"Monokai"').replace('"ThemeSpace Dark"', '"Monokai"'));
await until(async () => (await background()) === first, "a theme picked in VS Code itself");
share({ light: find("github"), dark: find("nord") });
hub = open();
await both("nord", "dark", "the hub's next theme over that, and not the one VS Code remembered");
await wait(2000);
assert.equal(await background(), of("nord", "dark"));
hub.kill();
await wait(500);

share(undefined);
hub = open();
await until(async () => (await background()) === first, "VS Code's own theme back", 30000);
await until(() => !execFileSync(PROGRAM, ["--list-extensions"]).includes("themespace"), "the extension going", 20000);
assert.equal(readFileSync(SETTINGS, "utf8"), untouched);
assert.ok(!existsSync(`${dirname(SETTINGS)}/globalStorage/themespace.themespace`));
console.log("ok off the hub: its own theme and settings, and no extension");
process.exit(0);
