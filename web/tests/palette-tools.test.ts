import assert from "node:assert/strict";
import { test } from "node:test";
import { applyPalettes, palettesFromImage } from "@core/palette-tools";
import { contrast, presets, resolve } from "@core/theme";
import { defaultPreferences, siteVariables } from "../lib/preferences";

const blueAndGold = [
  { hex: "#0342a1", share: 0.28188 },
  { hex: "#202a34", share: 0.16157 },
  { hex: "#d8d8e0", share: 0.13652 },
  { hex: "#564641", share: 0.11658 },
  { hex: "#0865b9", share: 0.07237 },
  { hex: "#947052", share: 0.07168 },
  { hex: "#f4c42a", share: 0.05089 },
  { hex: "#4b587b", share: 0.04941 },
  { hex: "#97919b", share: 0.04423 },
  { hex: "#068cd0", share: 0.01487 },
];

test("a theme made from a picture colors the site", () => {
  const t = applyPalettes(presets[0], palettesFromImage(blueAndGold), "both");
  const c = resolve(t, "light");
  const site = siteVariables(
    {
      ...defaultPreferences,
      themeId: "custom",
      customTheme: t,
      appearance: "light",
    },
    "light",
  );
  assert.equal(site["--app-primary-fill"], c.accentFill);
  assert.equal(site["--app-primary"], c.accent);
  assert.ok(contrast(site["--app-primary"], site["--app-bg"]) >= 4.5);
});
