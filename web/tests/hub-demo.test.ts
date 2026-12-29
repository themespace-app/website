import assert from "node:assert/strict";
import { test } from "node:test";
import { presets } from "@core/theme";
import {
  accept,
  board,
  goTo,
  groupOf,
  lookIsOn,
  looks,
  move,
  pick,
  putOn,
  reject,
  start,
  wear,
  worn,
} from "../lib/hub-demo";
import { findApp } from "../lib/apps";

const names = (apps: string[]) => apps.join(" and ");
const all = ["neovim", "obsidian", "ghostty", "vesktop", "btop"];

test("an app dropped on a group takes its theme, and one taken out keeps it", () => {
  const joined = move(start, "ghostty", 1, names);
  assert.equal(worn(joined, "ghostty"), worn(joined, "neovim"));
  assert.equal(worn(start, "ghostty"), "nord", "what was there is untouched");
  const theme = wear(joined, groupOf(joined, "neovim")!, "dracula");
  assert.deepEqual(
    ["neovim", "obsidian", "ghostty"].map((app) => worn(theme, app)),
    ["dracula", "dracula", "dracula"],
  );
  const out = move(theme, "ghostty", undefined, names);
  assert.equal(worn(out, "ghostty"), "dracula");
  assert.notEqual(groupOf(out, "ghostty")!.id, groupOf(out, "neovim")!.id);
  assert.equal(move(out, "ghostty", undefined, names), out);
});

test("a theme picked in the hub shows at once and is saved when accepted", () => {
  const group = groupOf(start, "neovim")!;
  const tried = pick(start, group, "catppuccin");
  assert.equal(worn(tried, "obsidian"), "catppuccin");
  assert.equal(tried.steps, start.steps, "nothing is saved yet");
  assert.equal(worn(reject(tried), "obsidian"), "tokyo-night");
  const kept = accept(tried);
  assert.equal(worn(kept, "obsidian"), "catppuccin");
  assert.equal(kept.steps.length, start.steps.length + 1);
  assert.deepEqual(kept.waiting, {});
  assert.deepEqual(pick(tried, group, "tokyo-night").waiting, {});
});

test("history goes to any step, and a new change replaces the undone ones", () => {
  let demo = start;
  for (const app of ["ghostty", "vesktop", "btop"])
    demo = move(demo, app, 1, names);
  const back = goTo(demo, start.at + 1);
  assert.equal(worn(back, "ghostty"), "tokyo-night");
  assert.equal(worn(back, "btop"), "rose-pine");
  assert.equal(worn(goTo(back, start.at + 3), "btop"), "tokyo-night");
  const next = wear(back, board(back).groups[0], "nord");
  assert.equal(next.steps.length, start.steps.length + 2);
});

test("a look changes every group at once, and never adds an app", () => {
  for (const look of looks) {
    const on = putOn(start, look);
    assert.ok(lookIsOn(on, look), look.name);
    assert.equal(worn(on, "btop"), "rose-pine", "still not in the hub");
    let full = start;
    for (const app of ["ghostty", "vesktop", "btop"])
      full = move(full, app, 1, names);
    const wide = putOn(full, look);
    for (const { apps, theme } of look.sets)
      for (const app of apps) assert.equal(worn(wide, app), theme);
  }
});

test("everything in it is real: the hub's apps and shipped themes", () => {
  for (const app of all) assert.ok(findApp(app)?.hub, app);
  const used = [
    ...Object.values(board(start).away),
    ...board(start).groups.map((group) => group.theme),
    ...looks.flatMap((look) => look.sets.map((set) => set.theme)),
  ];
  for (const id of used)
    assert.ok(
      presets.some((t) => t.id === id),
      id,
    );
});
