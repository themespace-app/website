// What someone does in the panel, and what VS Code shows then. `real.py` starts it.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { chromium } from "playwright-core";

const { PORT, SETTINGS, OUT } = process.env;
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
    await wait(100);
  }
  throw new Error(`${what} never happened: ${last}`);
}

let browser;
await until(async () => (browser = await chromium.connectOverCDP(`http://127.0.0.1:${PORT}`)), "VS Code opening", 30000);
let page;
await until(async () => {
  page = browser.contexts()[0].pages().find((page) => page.url().includes("workbench"));
  return page && (await page.locator(".monaco-workbench .activitybar").count());
}, "the window");
const background = (of = page) =>
  of.evaluate(() =>
    getComputedStyle(document.querySelector(".monaco-workbench")).getPropertyValue("--vscode-editor-background").trim(),
  );
const colors = JSON.parse(readFileSync(new URL("../../core/rust/themespace/data/themes.json", import.meta.url)));
const of = (id, mode) => colors.find((theme) => theme.id === id).modes[mode].background.toLowerCase();
const shows = async (id, mode, what) => {
  const wanted = of(id, mode);
  let last;
  const took = await until(async () => (last = await background()) === wanted, `${what}: ${wanted}`, 8000).catch(() => {
    throw new Error(`${what}: wanted ${wanted}, it shows ${last}`);
  });
  console.log(`ok ${what} (${took}s)`);
};
const picture = (name) => page.screenshot({ path: `${OUT}/${name}.png` });

await wait(3000);
const first = await background();
const untouched = readFileSync(SETTINGS, "utf8");
await page.getByRole("tab", { name: "ThemeSpace" }).first().click();
let panel;
await until(async () => {
  for (const frame of page.frames()) if (await frame.locator(".tsp, [class*=tsp]").count().catch(() => 0)) panel = frame;
  return panel;
}, "the panel");
await wait(1000);
await picture("opened");
assert.equal(await background(), first, "opening the panel changed VS Code");
assert.equal(readFileSync(SETTINGS, "utf8"), untouched, "opening the panel changed the settings");
console.log("ok nothing changes until a theme is picked");
if (process.env.LOOK) {
  console.log(await panel.locator("body").innerText());
  console.log((await panel.locator("button").evaluateAll((all) => all.map((b) => b.getAttribute("aria-label") ?? b.innerText))).join(" | "));
}
const pick = (name) => panel.getByRole("button", { name, exact: true }).first().click();

const tile = (name) => panel.getByText(name, { exact: true }).first().click();
const panelBackground = () => panel.evaluate(() => getComputedStyle(document.body).backgroundColor);
const rgb = (hex) => `rgb(${[1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)).join(", ")})`;

await pick("Comfy");
await shows("comfy", "dark", "the first theme picked, still dark");
await pick("Orchid");
await shows("orchid", "dark", "a theme picked in the panel");
await until(async () => (await panelBackground()) === rgb(of("orchid", "dark")), "the panel wearing it too");
await picture("dark");
await page.keyboard.press("Control+Shift+N");
let second;
await until(async () => {
  second = browser.contexts()[0].pages().find((one) => one !== page && one.url().includes("workbench"));
  return second && (await second.locator(".monaco-workbench .activitybar").count());
}, "a second window", 20000);
await until(async () => (await background(second)) === of("orchid", "dark"), "the second window opening in it");
await pick("Matcha");
await shows("matcha", "dark", "another");
const took = await until(async () => (await background(second)) === of("matcha", "dark"), "the other window changing");
console.log(`ok the other window too (${took}s)`);
await tile("Light");
await shows("matcha", "light", "Light");
await until(async () => (await panelBackground()) === rgb(of("matcha", "light")), "the panel turning light too");
await wait(600);
await picture("light");
await pick("Orchid");
await shows("orchid", "light", "a theme picked in light");
await tile("Dark");
await shows("orchid", "dark", "dark again, with the new theme and not the one it remembered");
await wait(1500);
await shows("orchid", "dark", "and it stays");

const settings = readFileSync(SETTINGS, "utf8");
assert.match(settings, /\/\/ mine/);
assert.match(settings, /"editor.fontSize": 13/);
console.log("ok the rest of the settings stay");
process.exit(0);
