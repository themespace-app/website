import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { presets } from "../../web/lib/theme";
import { createCatalog, everything, pick, themespace, tinted } from "../src/core/catalog";
import { snapshot } from "../src/core/css";
import { readPasted, uploadLink } from "../src/core/link";
import {
  add,
  choose,
  codeFor,
  defaultSettings,
  exportThemes,
  insert,
  insertAll,
  mainList,
  readSettings,
  remove,
  startWith,
} from "../src/core/settings";
import { darkOnly, mine, nord } from "./shared";

const ids = (themes: readonly { id: string }[]) => themes.map((t) => t.id);

test("an app chooses the themes it offers", async () => {
  const nordCode = everything.codeOf("nord")!;
  const own = mine("own");
  const catalog = createCatalog([own, pick("dracula", nordCode)], { main: 2 });
  assert.deepEqual(ids(catalog.themes), ["own", "dracula", "nord"]);
  assert.deepEqual(ids(catalog.featured), ["own", "dracula"]);
  assert.equal(catalog.hasMore, true);
  assert.deepEqual(ids(await catalog.load()), ["own", "dracula", "nord"], "nothing else comes");
  assert.equal(await catalog.byCode(nordCode), nord);
  assert.equal(await catalog.byCode(everything.codeOf("comfy")!), undefined);
  assert.equal(startWith(catalog).light.id, "own");
  assert.equal(createCatalog([own]).hasMore, false);
  assert.throws(() => pick("zenburn"), /themespace catalog/);
  assert.throws(() => createCatalog([tinted]), /besides `tinted`/);
});

test("the ones from Tinted Theming come last and only when asked for", async () => {
  const catalog = createCatalog([tinted, themespace]);
  assert.equal(catalog.themes.length, presets.length);
  assert.deepEqual([catalog.rest().length, catalog.has("zenburn")], [0, true]);
  assert.equal(catalog.find("zenburn"), undefined);
  assert.equal((await catalog.byCode(catalog.codeOf("zenburn")!))!.id, "zenburn");
  assert.equal(catalog.rest().length, (await catalog.load()).length - presets.length);
});

test("a catalogue keeps both of two themes with one ID", async () => {
  const other = mine("nord", { author: "Ada" });
  const file = { themes: [{ theme: other, code: "KQMX-HTZR" }, { theme: other }] };
  const catalog = createCatalog([pick("nord"), file]);
  assert.deepEqual(ids(catalog.themes), ["nord", "nord-2"]);
  assert.equal((await catalog.byCode("KQMXHTZR"))!.id, "nord-2");
  assert.throws(() => createCatalog([[nord, {}]]), /^Error: Theme 2: /);
});

test("an app with only dark themes is always dark", () => {
  const catalog = createCatalog([darkOnly("night")]);
  const settings = { ...startWith(catalog), mode: "system" as const };
  assert.deepEqual([settings.light.id, settings.dark.id], ["night", "night"]);
  assert.equal(snapshot(settings).mode, "dark");
  assert.equal(readSettings({}, catalog).dark.id, "night");
});

test("adding and removing go by the app's catalogue", () => {
  const catalog = createCatalog([pick("dracula")]);
  const start = startWith(catalog);
  // Nord isn't in this app, so it's kept.
  const { settings } = add(start, { theme: nord }, catalog);
  assert.deepEqual(ids(mainList(settings, catalog)), ["dracula", "nord"]);
  assert.equal(remove(settings, "nord", catalog).dark.id, "dracula");
  const kept = insert(start, { theme: nord }, catalog).settings;
  assert.equal(kept.dark.id, "dracula", "kept, not used");
});

test("what's exported comes back, and can be an app's catalogue", async () => {
  let settings = add(defaultSettings, { theme: mine("one"), code: "KQMXHTZR", private: true }).settings;
  settings = add(settings, { theme: darkOnly("two") }).settings;
  const pasted = readPasted("\ufeff" + exportThemes(settings));
  assert.ok("themes" in pasted);
  const back = insertAll(defaultSettings, pasted.themes);
  assert.deepEqual(back.settings.added, settings.added);
  assert.equal(back.settings.dark.id, "comfy", "none is used");
  assert.deepEqual(insertAll(back.settings, pasted.themes).settings, back.settings, "twice is once");
  const catalog = createCatalog([JSON.parse(exportThemes(settings))]);
  assert.equal(codeFor(startWith(catalog), "one", catalog), "KQMXHTZR");
  assert.equal(choose(startWith(catalog), catalog.themes[1]).dark.id, "two");
});

test("codes, JSON and links are read", () => {
  const code = everything.codeOf("nord")!;
  for (const text of [code, ` ${code.toLowerCase()} `, `https://themespace.app/themes/${code}`, "https://themespace.app/themes/preset-nord?x=1"])
    assert.deepEqual(readPasted(text), { code }, text);
  for (const text of ["kqmx-htzr", "https://themespace.app/themes/KQMXHTZR/", "https://themespace.app/open/KQMXHTZR#x"])
    assert.deepEqual(readPasted(text), { code: "KQMXHTZR" }, text);
  const published = "0b9f2c4e-1111-4222-8333-444455556666";
  assert.deepEqual(readPasted(`https://themespace.app/themes/${published}`), { published });
  assert.deepEqual(readPasted(JSON.stringify(nord)), { theme: nord });
  for (const [text, why] of [
    ["hello", /isn't a theme code/],
    ["", /isn't a theme code/],
    ["{", /mistake in it/],
    ["https://themespace.app/#share=abc", /Copy all of it/],
  ] as const)
    assert.throws(() => readPasted(text), why, text);
});

test("links that carry a theme are the ones the Rust crate reads", async () => {
  const file = new URL("../../rust/themespace/tests/fixtures/links.json", import.meta.url);
  const known = await everything.load();
  for (const { id, link } of JSON.parse(readFileSync(file, "utf8"))) {
    const theme = known.find((t) => t.id === id)!;
    assert.deepEqual(readPasted(link), { theme }, id);
    assert.equal(uploadLink("https://themespace.app/", theme), link, id);
  }
});
