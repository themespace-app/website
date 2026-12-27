import assert from "node:assert/strict";
import { test } from "node:test";
import { settingsFrom, start, themeFile } from "../src/files";

test("each half becomes a VS Code theme with that half's colors", () => {
  for (const mode of ["light", "dark"] as const) {
    const file = JSON.parse(themeFile(start, mode));
    assert.equal(file.type, mode);
    assert.equal(file.colors["editor.background"], start[mode].modes[mode]!.background);
  }
});

test("a theme with only a dark half shows that in light too", () => {
  const { light: _, ...modes } = start.dark.modes;
  const only = { ...start, light: { ...start.dark, modes } };
  assert.equal(JSON.parse(themeFile(only, "light")).colors["editor.background"], modes.dark!.background);
});

test("what the panel sends comes back the same, and anything else is refused", () => {
  assert.deepEqual(settingsFrom(JSON.stringify(start)), start);
  assert.equal(settingsFrom("not settings"), undefined);
});
