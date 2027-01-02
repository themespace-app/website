import assert from "node:assert/strict";
import { test } from "node:test";
import { presets } from "@core/theme";
import {
  act,
  canFlip,
  changing,
  desktopApps,
  differences,
  foundApps,
  inFiles,
  later,
  lookIsOn,
  nameOf,
  outfit,
  pieceOf,
  start,
  title,
  shownOn,
  wornBy,
  type Act,
  type Hub,
} from "../lib/hub-demo";
import { findApp } from "../lib/apps";
import {
  filled,
  filtered,
  noFilters,
  nothing,
  widened,
  emptyIn,
} from "../lib/hub-shelf";
import { knowPublished } from "../lib/hub-themes";
import { rows, settle } from "../lib/hub-places";
import { fits, lookOf, ownLook, themeOf } from "../lib/hub-themes";

const all = (...acts: Act[]) =>
  acts.reduce((hub, one) => act(hub, one, 5), start(0));
const group = (hub: Hub) => pieceOf(hub.pieces, "neovim")!.id;
const nord = { light: "nord", dark: "nord" };

test("everything on the desktop is on the Board from the start", () => {
  const hub = start();
  for (const app of [...desktopApps, "hub"])
    assert.ok(pieceOf(hub.pieces, app), app);
  for (const app of [...desktopApps, ...foundApps(hub)]) {
    assert.ok(findApp(app), app);
    assert.ok(inFiles[app], app);
  }
  const worn = [
    ...hub.pieces,
    ...hub.looks.flatMap((look) => look.pieces),
  ].flatMap((piece) => [piece.wears!.light, piece.wears!.dark]);
  for (const id of worn)
    assert.ok(
      id === ownLook.id || presets.some((theme) => theme.id === id),
      id,
    );
});

test("grouping gives an app the group's theme at once, and can be undone", () => {
  let hub = all({ do: "group", app: "ghostty", with: "neovim" });
  assert.deepEqual(wornBy(hub, "ghostty"), wornBy(start(), "neovim"));
  assert.equal(
    hub.toast?.text,
    "Ghostty joined Neovim and Obsidian, and wears the same theme.",
  );
  hub = act(hub, { do: "undo" });
  assert.deepEqual(wornBy(hub, "ghostty"), nord);
  assert.equal(hub.past.undone, 1);
  hub = act(hub, { do: "redo" });
  assert.equal(
    title(pieceOf(hub.pieces, "ghostty")!),
    "Ghostty, Neovim and 1 more",
  );
});

test("a theme waits: the whole group shows it, and keeps it once accepted", () => {
  let hub = start();
  const id = group(hub);
  hub = act(hub, { do: "put on", id, theme: "dracula" });
  for (const app of ["neovim", "obsidian"]) {
    assert.equal(shownOn(hub, app)!.dark, "dracula", app);
    assert.equal(wornBy(hub, app)!.dark, "tokyo-night", app);
  }
  assert.equal(shownOn(hub, "ghostty")!.dark, "nord");
  assert.deepEqual(changing(hub, pieceOf(hub.pieces, "neovim")!), [
    "light",
    "dark",
  ]);
  hub = act(hub, { do: "accept", ids: [id], mode: "dark" });
  assert.deepEqual(wornBy(hub, "neovim"), {
    light: "tokyo-night",
    dark: "dracula",
  });
  assert.equal(
    hub.toast?.text,
    "Neovim and Obsidian now wear Dracula in dark mode.",
  );
  assert.deepEqual(changing(hub, pieceOf(hub.pieces, "neovim")!), ["light"]);
  hub = act(hub, { do: "reject", ids: [id] });
  assert.deepEqual(hub.waiting, {});
  assert.equal(shownOn(hub, "obsidian")!.light, "tokyo-night");
  assert.deepEqual(later(pieceOf(hub.pieces, "neovim")!), []);
  // In its own theme, an app keeps that until someone accepts another.
  hub = act(hub, { do: "own", app: "ghostty" });
  hub = act(hub, { do: "put on", id: "ghostty", theme: "dracula" });
  assert.equal(shownOn(hub, "ghostty"), undefined);
  assert.deepEqual(later(pieceOf(hub.pieces, "ghostty")!), ["Ghostty"]);
});

test("a theme picked inside an app is for its whole group, at once", () => {
  const hub = all({ do: "inside", app: "neovim", theme: "nord" });
  assert.deepEqual(wornBy(hub, "obsidian"), nord);
  assert.equal(
    hub.toast?.text,
    "Neovim and Obsidian now wear Nord, picked in Neovim.",
  );
});

test("an app that leaves keeps its theme, and one taken off has its own", () => {
  const out = all({ do: "out", app: "obsidian" });
  assert.equal(pieceOf(out.pieces, "neovim")!.apps.length, 1);
  assert.equal(wornBy(out, "obsidian")!.dark, "tokyo-night");
  const off = act(out, { do: "remove", app: "obsidian" });
  assert.equal(wornBy(off, "obsidian"), undefined);
  assert.ok(foundApps(off).includes("obsidian"));
  assert.ok(pieceOf(act(off, { do: "undo" }).pieces, "obsidian"));
});

test("looks change the whole Board, and only say they're on when they are", () => {
  const work = start().looks.findIndex((look) => look.name === "Work");
  let hub = act(start(), { do: "put on look", i: work });
  assert.ok(lookIsOn(hub, hub.looks[work]));
  assert.equal(wornBy(hub, "ghostty")!.dark, "nord");
  assert.equal(hub.past.entries[0].lead, "Put on Work");
  hub = act(hub, { do: "own", app: "btop" });
  assert.ok(!lookIsOn(hub, hub.looks[work]));
  hub = act(act(hub, { do: "undo" }), { do: "undo" });
  assert.deepEqual(
    differences(hub.pieces, start().pieces).map((did) => did.text),
    [],
  );
});

test("history goes to any step, and one can be undone by itself", () => {
  let hub = all(
    { do: "inside", app: "ghostty", theme: "dracula" },
    { do: "inside", app: "btop", theme: "nord" },
  );
  assert.equal(hub.past.entries.length, 3);
  assert.ok(canFlip(hub, 1));
  hub = act(hub, { do: "flip", i: 1 });
  assert.equal(wornBy(hub, "ghostty")!.dark, "nord");
  assert.equal(wornBy(hub, "btop")!.dark, "nord");
  hub = act(hub, { do: "flip", i: 1 });
  assert.equal(wornBy(hub, "ghostty")!.dark, "dracula");
  hub = act(hub, { do: "undo to", i: 2 });
  assert.equal(hub.past.undone, 3);
  assert.equal(wornBy(hub, "obsidian")!.dark, "comfy");
  assert.ok(!pieceOf(hub.pieces, "neovim")!.apps.includes("obsidian"));
  hub = act(hub, { do: "redo to", i: 0 });
  assert.equal(hub.past.undone, 0);
  assert.equal(wornBy(hub, "btop")!.dark, "nord");
});

test("the hub wears what it previews, and nothing else does", () => {
  const hub = all({ do: "preview", theme: "nord" });
  assert.equal(outfit(hub).pair.dark, "nord");
  assert.equal(pieceOf(hub.pieces, "hub")!.wears!.dark, ownLook.id);
  const gone = act(hub, { do: "preview" });
  assert.equal(outfit(gone).pair.dark, ownLook.id);
});

test("pieces land where the hub puts them, and never on each other", () => {
  const items = [
    { id: "a", apps: 1 },
    { id: "b", apps: 14 },
    { id: "c", apps: 4 },
    { id: "d", apps: 2 },
  ];
  for (const columns of [6, 13, 20, 46, 90])
    for (const areas of [
      settle(items, { b: [40, 3], c: [-4, -2] }, undefined, columns),
      rows(items, {}, columns),
    ]) {
      const list = Object.values(areas);
      assert.equal(list.length, 4);
      for (const a of list) {
        assert.ok(a.x >= 0 && a.y >= 0 && a.x + a.w <= columns);
        for (const b of list)
          assert.ok(
            a === b ||
              a.x >= b.x + b.w + 1 ||
              b.x >= a.x + a.w + 1 ||
              a.y >= b.y + b.h + 1 ||
              b.y >= a.y + a.h + 1,
          );
      }
    }
  const [a, b] = [
    { id: "a", apps: 1 },
    { id: "new", apps: 1 },
  ];
  const { new: free } = settle([a, b], { a: [0, 0] }, undefined, 46);
  assert.deepEqual([free.x, free.y], [7, 0]);
});

test("its colors and its search are the hub's", () => {
  // Read off a picture of the real one.
  const look = lookOf(ownLook, "dark");
  assert.equal(look.board, "#1d1d24");
  assert.equal(look.plate, "#313138");
  const words = ["nor", "purple", "orange", "dracula purple"].map((query) =>
    fits(themeOf(query === "nor" ? "nord" : "dracula"), query),
  );
  assert.deepEqual(words, [0, 2, undefined, 2]);
  assert.equal(nameOf("hub"), "Hub");
});

test("the hub's lists have the same tabs, stars and collections as the real one", async () => {
  const catalog = (await import("../../core/data/catalog.json")).default;
  const every = [...presets, ...(catalog as unknown as typeof presets)];
  const none = () => false;
  const hub = all(
    { do: "star", theme: "nord" },
    { do: "star", theme: "comfy" },
  );
  assert.deepEqual(hub.favorites, ["nord", "comfy"]);
  // One that loses its star stays until the tab is opened again.
  const open = act(hub, { do: "library", set: { tab: "Favorites" } });
  const off = act(open, { do: "star", theme: "nord" });
  assert.deepEqual(off.library.starred, ["nord", "comfy"]);
  assert.equal(filtered(every, off.library, undefined, none).length, 2);
  const again = act(off, { do: "library", set: { tab: "Favorites" } });
  assert.deepEqual(again.library.starred, ["comfy"]);

  const sets = filled(every, noFilters, undefined);
  assert.deepEqual(
    sets.slice(0, 3).map(({ name }) => name),
    ["Classics", "ThemeSpace", "Atelier"],
  );
  assert.equal(sets.length, 30);
  const count = (name: string) =>
    sets.find((set) => set.name === name)!.themes.length;
  assert.equal(count("Classics"), 16);
  assert.equal(count("Material"), 5);
  assert.equal(sets[0].themes[0].name, "Catppuccin");

  const listing = { ...noFilters, tab: "Collections" as const };
  assert.equal(widened(listing).tab, "Collections");
  assert.equal(widened({ ...listing, query: "nord" }).tab, "All");
  assert.equal(widened({ ...listing, color: "blue" }).tab, "All");
  const light = filtered(every, noFilters, "light", none);
  assert.ok(light.length > 50 && light.every(({ modes }) => modes.light));
  assert.match(nothing({ ...noFilters, tab: "Mine" }, undefined), /you make/);

  // What people publish goes by its code, whatever they called it.
  const [published] = knowPublished([{ code: "KQMXHTZR", theme: presets[0] }]);
  assert.equal(published.id, "kqmxhtzr");
  const official = { ...noFilters, tab: "Official" as const };
  const both = filtered([...every, published], official, undefined, none);
  assert.equal(both.length, every.length);
  assert.ok(!both.includes(published));
  const community = { ...noFilters, tab: "Community" as const };
  assert.deepEqual(filtered([published], community, undefined, none), [
    published,
  ]);
  const problem = { themes: [], says: "No connection" };
  assert.equal(emptyIn(problem, community, undefined), "No connection");
  assert.match(emptyIn({ themes: [] }, community, undefined), /^Nobody has/);
  assert.match(emptyIn(problem, official, "light"), /^No light ones/);
});

test("an app can always be light, whatever its group and its theme are", () => {
  const light = all({ do: "shows", app: "neovim", mode: "light" });
  assert.deepEqual(light.modes, { neovim: "light" });
  // It changes at once: there's nothing to accept, and nothing in the history.
  assert.deepEqual(light.waiting, {});
  assert.equal(light.past.entries.length, all().past.entries.length);
  const later = act(
    act(light, { do: "inside", app: "obsidian", theme: "nord" }),
    { do: "out", app: "neovim" },
  );
  assert.deepEqual(later.modes, { neovim: "light" });
  assert.deepEqual(act(later, { do: "shows", app: "neovim" }).modes, {});
});
