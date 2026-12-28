import assert from "node:assert/strict";
import test from "node:test";
import catalog from "../../core/data/catalog.json";
import { presets, type Theme } from "../../core/lib/theme";
import {
  classics,
  colorCounts,
  colorName,
  colors,
  familyOf,
  find,
  noFilters,
  readFilters,
  tabs,
  writeFilters,
  type Item,
} from "../lib/explore";

const items: Item[] = [...presets, ...(catalog as unknown as Theme[])].map(
  (theme) => ({ id: theme.id, theme, preset: true }),
);
const all = { ...noFilters, tab: "all" as const };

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

test("each color and tab finds the number of themes it says", () => {
  for (const by of ["background", "accent"] as const) {
    const counts = colorCounts(items, { ...noFilters, tab: "all", by });
    for (const { id } of colors)
      assert.equal(
        find(items, { ...all, by, color: id }).count,
        counts.get(id) ?? 0,
        `${by} ${id}`,
      );
  }
  for (const { id } of tabs)
    if (id !== "people")
      assert.ok(find(items, { ...all, tab: id }).cards.length >= 4, id);
});

test("a card counts its whole family, however little of it matches", () => {
  const { cards } = find(items, { ...all, tab: "classics" });
  const gruvbox = cards.find((card) => card.family === "Gruvbox")!;
  assert.equal(
    gruvbox.versions,
    find(items, { ...all, family: "Gruvbox" }).count,
  );
});

test("every classic is a theme we ship", () => {
  assert.deepEqual(
    find(items, { ...all, tab: "classics" }).cards.map(
      ({ item }) => item.theme.name,
    ),
    classics,
  );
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
    readFilters("?tab=nope&color=beige&near=red&family=__proto__&other=1"),
    noFilters,
  );
});
