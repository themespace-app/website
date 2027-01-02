import assert from "node:assert/strict";
import test from "node:test";
import catalog from "../../core/data/catalog.json";
import { presets, type Theme } from "../../core/lib/theme";
import {
  classics,
  collections,
  colorCounts,
  colorName,
  colors,
  creditsOf,
  familyOf,
  find,
  findSets,
  licensesOf,
  noFilters,
  readFilters,
  styles,
  tabsFor,
  writeFilters,
  type Item,
} from "../lib/explore";
import { favoriteOf, isKept } from "../lib/favorites";

const items: Item[] = [...presets, ...(catalog as unknown as Theme[])].map(
  (theme) => ({ id: theme.id, theme, preset: true }),
);
const all = noFilters;
const open = (collection: string) => ({
  ...all,
  tab: "collections" as const,
  collection,
});

test("colors get the name a person would give them", () => {
  for (const { id, swatch } of colors) assert.equal(colorName(swatch), id);
  assert.equal(colorName("#ff0000"), "red");
  assert.equal(colorName("#ff00aa"), "pink");
  assert.equal(colorName("#00ff00"), "green");
  assert.equal(colorName("#1a1b26", 0.012), "blue");
});

test("every theme is found once, and has a color", () => {
  const { cards, count } = find(items, all);
  assert.equal(count, items.length);
  assert.equal(
    cards.reduce((sum, card) => sum + card.versions, 0),
    items.length,
  );
  assert.ok(cards.length < count, "Versions share a card");
  const found = new Set(
    colors.flatMap(({ id }) =>
      find(items, { ...all, family: "", color: id, q: "" }).cards.map(
        (card) => card.item.id,
      ),
    ),
  );
  assert.ok(found.size > 300);
});

test("each color finds the number of themes it says, and nothing is empty", () => {
  for (const by of ["background", "accent"] as const) {
    const counts = colorCounts(items, { ...noFilters, tab: "all", by });
    for (const { id } of colors)
      assert.equal(
        find(items, { ...all, by, color: id }).count,
        counts.get(id) ?? 0,
        `${by} ${id}`,
      );
  }
  for (const { value } of styles)
    assert.ok(find(items, { ...all, style: value }).cards.length >= 4, value);
  for (const name of collections)
    assert.ok(find(items, open(name)).count >= 3, name);
});

test("a card counts its whole family, however little of it matches", () => {
  const { cards } = find(items, all);
  const gruvbox = cards.find((card) => card.family === "Gruvbox")!;
  assert.equal(
    gruvbox.versions,
    find(items, { ...all, family: "Gruvbox" }).count,
  );
});

test("every classic is a theme we ship", () => {
  assert.deepEqual(
    find(items, open("Classics")).cards.map(({ item }) => item.theme.name),
    classics,
  );
});

test("All starts with what's known, and the starters stay where they are", () => {
  const names = (list: Item[]) =>
    find(list, all).cards.map(({ item }) => item.theme.name);
  const early = names(items.slice(0, presets.length));
  assert.deepEqual(names(items).slice(0, early.length), early);
  assert.deepEqual(early.slice(0, classics.length), classics);
});

test("an open collection shows every version, and what people publish has its own tab", () => {
  const gruvbox = find(items, open("Gruvbox"));
  assert.equal(gruvbox.cards.length, gruvbox.count);
  const theme = { ...presets[0], name: "Gruvbox mine", author: "ThemeSpace" };
  const own = [{ id: "x", theme }];
  for (const name of collections)
    assert.equal(find(own, open(name)).count, 0, name);
  const both = [...items, ...own];
  assert.deepEqual(
    find(both, { ...all, tab: "community" }).cards.map(({ item }) => item),
    own,
  );
  assert.equal(find(both, { ...all, tab: "official" }).count, items.length);
});

test("favorites stay in the order they were starred", () => {
  const some = [items[9], items[2], items[40]];
  const { cards } = find(some, { ...all, tab: "favorites" });
  assert.deepEqual(
    cards.map(({ item }) => item),
    some,
  );
});

test("a favorite is remembered the same from every page it's on", () => {
  const theme = presets[0];
  const listed = favoriteOf({ id: `preset-${theme.id}`, theme, preset: true });
  assert.equal(favoriteOf({ id: "KJQSM", theme, code: "KJQSM" }), listed);
  assert.ok(isKept(listed));
  // Each version someone publishes has another ID, and the same code.
  const code = "KQMXHTZR";
  assert.equal(favoriteOf({ id: "v1", theme, code }), code);
  assert.ok(isKept(code));
  assert.ok(!isKept(favoriteOf({ id: "mine", theme })));
  for (const bad of ["", "preset-", "preset-../x", "kqmx-htzr", "<b>"])
    assert.ok(!isKept(bad), bad);
});

test("a card shows the side that matched", () => {
  for (const mode of ["light", "dark"] as const) {
    const { cards } = find(items, { ...all, mode });
    assert.ok(cards.every((card) => card.mode === mode));
    assert.ok(cards.every((card) => card.item.theme.modes[mode]));
  }
});

test("a picked or typed color puts the closest theme first", () => {
  const nord = presets.find((theme) => theme.name === "Nord")!;
  const near = nord.modes.dark!.background;
  for (const filters of [{ near }, { q: near }])
    assert.equal(
      find(items, { ...all, ...filters }).cards[0].colors.background,
      near,
    );
});

test("a search shows every version, and a family only its own", () => {
  const searched = find(items, { ...all, q: "gruvbox" });
  assert.equal(searched.cards.length, searched.count);
  const family = find(items, { ...all, family: "Gruvbox" });
  assert.ok(family.count >= 9);
  assert.ok(
    family.cards.every((card) => /gruvbox/i.test(card.item.theme.name)),
  );
});

test("a theme someone published never joins a built-in family", () => {
  const theme = { ...presets[0], name: "Gruvbox hard" };
  assert.equal(familyOf({ id: "x", theme }), "Gruvbox hard");
  assert.equal(familyOf({ id: "x", theme, preset: true }), "Gruvbox");
});

test("an address keeps the filters, and ignores what it can't read", () => {
  const filters = {
    ...all,
    q: "a & b",
    mode: "light" as const,
    by: "accent" as const,
    near: "#7aa2f7",
    family: "Gruvbox",
  };
  assert.deepEqual(readFilters(writeFilters(filters)), filters);
  assert.equal(writeFilters(noFilters), "");
  assert.deepEqual(
    readFilters(writeFilters(open("Tokyo Night"))),
    open("Tokyo Night"),
  );
  // The tabs there used to be.
  assert.deepEqual(readFilters("?tab=classics"), open("Classics"));
  for (const old of ["?tab=people", "?tab=collections&collection=Community"])
    assert.deepEqual(readFilters(old), { ...noFilters, tab: "community" });
  assert.deepEqual(readFilters("?tab=vivid&color=purple"), {
    ...all,
    style: "vivid",
    color: "purple",
  });
  assert.deepEqual(
    readFilters("?tab=nope&color=beige&near=red&family=__proto__&other=1"),
    noFilters,
  );
});

test("each collection says who made it and its license", () => {
  for (const name of collections) {
    const { by, license } = creditsOf(name, items);
    assert.ok(by && license, name);
    assert.doesNotMatch(by, /Unknown/);
  }
  const tinted = creditsOf("Tinted Theming", items);
  assert.equal(tinted.license, "MIT");
  assert.match(tinted.licenseUrl!, /LICENSE$/);
  assert.equal(creditsOf("Classics", items).url, undefined);
  assert.match(creditsOf("Catppuccin", items).part!, /^ \(\d of \d\)$/);
});

test("Mine is there with a reason for it, and stays while it's open", () => {
  const ids = (canKeep: boolean, hasMine: boolean, open = "all" as const) =>
    tabsFor({ canKeep, hasMine }, open)
      .map(({ id }) => id)
      .join();
  assert.equal(
    ids(true, false),
    "all,favorites,official,community,collections",
  );
  assert.equal(
    ids(true, true),
    "all,favorites,mine,official,community,collections",
  );
  assert.equal(ids(false, true), "all,official,community,collections");
  assert.equal(
    tabsFor({ canKeep: true, hasMine: false }, "mine")[2].id,
    "mine",
  );
});

test("collections can be sorted, and only have themes with the license", () => {
  const listed = { ...all, tab: "collections" as const };
  const names = findSets(items, { ...listed, sets: "name" }).map((s) => s.name);
  assert.deepEqual(
    names,
    [...names].sort((x, y) => x.localeCompare(y, "en")),
  );
  const sizes = findSets(items, { ...listed, sets: "size" }).map(
    (s) => s.count,
  );
  assert.deepEqual(
    sizes,
    [...sizes].sort((x, y) => y - x),
  );
  const apache = findSets(items, { ...listed, license: "Apache-2.0" });
  assert.ok(apache.length > 0 && apache.length < names.length);
  for (const { cards, licenses } of apache) {
    assert.ok(licenses.includes("Apache-2.0"));
    for (const { item } of cards)
      assert.equal(item.theme.license, "Apache-2.0");
  }
  assert.ok(licensesOf(items).includes("MIT"));
});

test("the address keeps the license and how collections are sorted", () => {
  const kept = {
    ...all,
    tab: "collections" as const,
    license: "CC0-1.0" as const,
    sets: "size" as const,
  };
  assert.deepEqual(readFilters(writeFilters(kept)), kept);
  assert.equal(readFilters("?license=GPL").license, "");
});
