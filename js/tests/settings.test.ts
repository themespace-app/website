import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { canonical } from "../../web/lib/codes";
import { presets } from "../../web/lib/theme";
import { createCatalog, everything, themespace, tinted } from "../src/core/catalog";
import { change, controls, valueOf, worn } from "../src/core/controls";
import {
  copyDraft,
  createDraft,
  editDraft,
  groups,
  roles,
  saveDraft,
  setColor,
  setShade,
  shadeIn,
} from "../src/core/draft";
import {
  add,
  adopt,
  choose,
  codeFor,
  defaultSettings,
  mainList,
  readSettings,
  remove,
  search,
  type Settings,
} from "../src/core/settings";
import { darkOnly, fixture, fixtureFile, mine, nord } from "./shared";

const known = await everything.load();
const adding = (settings: Settings, ...themes: (typeof nord)[]) =>
  themes.reduce((s, theme) => add(s, { theme }).settings, settings);

test("the Rust crate and this package agree", () => {
  assert.equal(readFileSync(fixtureFile, "utf8"), fixture(), "Run: npm run fixture");
  const { settings } = JSON.parse(fixture());
  assert.deepEqual(readSettings(settings), settings);
});

test("light and dark can wear different themes", () => {
  let settings = choose(defaultSettings, nord, "light");
  assert.deepEqual([settings.light.id, settings.dark.id], ["nord", "comfy"]);
  settings = choose(settings, nord);
  assert.equal(settings.dark.id, "nord");
  // A theme with one appearance takes only that one.
  settings = adding(defaultSettings, darkOnly("night"));
  assert.deepEqual([settings.light.id, settings.dark.id], ["comfy", "night"]);
  assert.equal(choose(settings, darkOnly("night"), "light").light.id, "comfy");
});

test("the main list has the featured, the own and the ones in use", () => {
  const zenburn = known.find((t) => t.id === "zenburn")!;
  const settings = choose(adding(defaultSettings, mine("mine")), zenburn, "dark");
  assert.deepEqual(mainList(settings).map((t) => t.id).slice(6), ["mine", "zenburn"]);
});

test("what can't be read in saved settings becomes the default", () => {
  for (const bad of [null, 5, "x", [], { mode: "blue", added: {}, changes: 3 }])
    assert.deepEqual(readSettings(bad), defaultSettings);
  const saved = JSON.parse(fixture()).settings;
  saved.light = darkOnly("night");
  saved.changes = { size: 900, contrast: "high", radius: null };
  saved.added.push({ theme: {} }, null);
  const read = readSettings(saved);
  assert.equal(read.light.id, "comfy", "it has no light version");
  assert.equal(read.dark.id, "mine", "the rest is kept");
  assert.deepEqual(read.changes, { size: 22 });
  assert.equal(read.added.length, 1);
});

test("adding never loses a theme", () => {
  assert.deepEqual(adding(defaultSettings, nord).added, [], "it's already here");
  // A built-in theme's ID belongs to it, loaded or not.
  for (const catalog of [everything, createCatalog([themespace, tinted])]) {
    const taken = add(defaultSettings, { theme: mine("zenburn") }, catalog);
    assert.equal(taken.theme.id, "zenburn-2");
  }
  let settings = adding(defaultSettings, mine("nord"));
  const { style } = nord;
  const newer = mine("nord-2", { style: { ...style, radius: 1 } });
  settings = adding(settings, newer);
  assert.equal(settings.added.length, 1, "a newer copy takes its place");
  assert.equal(settings.light.style.radius, 1);
  settings = adding(settings, mine("nord-2", { author: "Ada" }));
  assert.deepEqual(settings.added.map((a) => a.theme.id), ["nord-2", "nord-2-2"]);
});

test("a theme that's taken shows, whichever half it has", () => {
  const light = { ...defaultSettings, mode: "light" as const };
  const taken = adopt(light, { theme: darkOnly("night") }, false);
  assert.equal(taken.settings.mode, "dark");
  assert.equal(taken.settings.dark.id, "night");
  assert.equal(taken.settings.light, light.light, "the other half stays");
  // A dark computer shows it already, so it's still followed.
  const system = { ...defaultSettings, mode: "system" as const };
  assert.equal(adopt(system, { theme: darkOnly("night") }, true).settings.mode, "system");
  assert.equal(adopt(system, { theme: darkOnly("night") }, false).settings.mode, "dark");
  assert.equal(adopt(light, { theme: mine("both") }, true).settings.mode, "light");
});

test("removing the theme in use falls back", () => {
  let settings = adding(defaultSettings, mine("mine"));
  settings = choose(settings, nord, "light");
  settings = remove(settings, "mine");
  assert.deepEqual([settings.light.id, settings.dark.id], ["nord", "comfy"]);
  assert.equal(remove(settings, "nord"), settings, "built-in themes stay");
});

test("sliders belong to the app until reset", () => {
  for (const control of controls) {
    const before = valueOf(control, defaultSettings, "dark");
    let settings = change(defaultSettings, control, 1e9);
    assert.equal(valueOf(control, settings, "dark"), control.max);
    settings = choose(change(settings, control, -1e9), nord);
    assert.equal(valueOf(control, settings, "light"), control.min);
    assert.doesNotThrow(() => canonical(worn(settings, "dark")));
    settings = change(choose(settings, presets[0]), control, undefined);
    assert.equal(valueOf(control, settings, "dark"), before);
    assert.deepEqual(settings, defaultSettings);
  }
});

test("every built-in theme has a code that finds it", async () => {
  assert.ok(known.length > 400);
  for (const theme of known)
    assert.equal(await everything.byCode(codeFor(defaultSettings, theme.id)!), theme);
  assert.equal(await everything.byCode("BBBBB"), undefined);
});

test("search looks at names and authors", () => {
  assert.deepEqual(search(known, "MOCHA cat").map((t) => t.id), ["catppuccin-mocha"]);
  assert.ok(search(known, "Bram de Haan").length >= 10, "by author");
  assert.ok(search(known, "rose pine").length > 0, "without the accent");
  assert.deepEqual(search(known, "ROSE pine"), search(known, "rosé Pine"));
  assert.equal(search(known, " ").length, known.length);
});

test("a new theme starts from the ones in use", () => {
  const start = choose(defaultSettings, nord, "light");
  let draft = createDraft(start);
  assert.equal(draft.theme.modes.light!.background, nord.modes.light!.background);
  draft = setColor(draft, roles[0], "dark", "#010203");
  assert.throws(() => saveDraft(start, { ...draft, name: " " }), /Give the theme a name/);
  draft.name = "Comfy";
  const { settings, theme } = saveDraft(start, draft);
  assert.deepEqual([theme.id, theme.parent!.name], ["comfy-2", "Comfy"]);
  assert.equal(settings.dark.modes.dark!.background, "#010203");
  assert.equal(saveDraft(settings, draft).theme.id, "comfy-3", "two with one name");
  assert.equal(presets[0].modes.dark!.background, defaultSettings.dark.modes.dark!.background);
});

test("editing changes a theme where it's used and drops its code", () => {
  const start = add(defaultSettings, { theme: mine("mine"), code: "SHJLK" }).settings;
  assert.equal(saveDraft(start, editDraft(start.added[0].theme)).settings, start);
  const accent = roles.find((r) => r.key === "accent")!;
  const draft = setColor(editDraft(start.added[0].theme), accent, "dark", "#FF0000");
  const { settings } = saveDraft(start, draft);
  assert.equal(settings.dark.modes.dark!.accent, "#ff0000");
  assert.deepEqual([settings.added.length, codeFor(settings, "mine")], [1, undefined]);
  assert.equal(setColor(draft, accent, "dark", "#ff00"), draft, "half typed");
  const long = copyDraft(mine("long", { name: "x".repeat(80) }));
  assert.doesNotThrow(() => saveDraft(start, long));
});

test("a color picked by hand stays when the one it comes from changes", () => {
  const all = groups.flatMap((g) => g.shades);
  const shade = (name: string) => all.find((s) => s.name === name)!;
  let draft = createDraft(defaultSettings);
  for (const s of all) assert.match(shadeIn(draft, s, "dark"), /^#[0-9a-f]{6}$/, s.name);
  draft = setShade(draft, shade("focus"), "dark", "#FF0000");
  draft = setShade(draft, shade("accent"), "dark", "#00ff00");
  assert.equal(shadeIn(draft, shade("focus"), "dark"), "#ff0000");
  assert.equal(shadeIn(draft, shade("accentFill"), "dark"), "#00ff00");
  assert.notEqual(shadeIn(draft, shade("focus"), "light"), "#ff0000", "the other half is its own");
});
