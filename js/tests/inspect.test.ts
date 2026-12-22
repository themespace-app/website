import assert from "node:assert/strict";
import test from "node:test";
import { mix, resolve, rgb } from "../../web/lib/theme";
import { shadeOf } from "../src/core/inspect";
import { mine, nord } from "./shared";

const overrides = { accentFill: "#112233", focus: "#445566", border: "#778899" };
const theme = mine("mine", { modes: { dark: { ...nord.modes.dark!, overrides } } });
const colors = resolve(theme, "dark");
const named = (color: string, how: "fill" | "line" | "text") =>
  shadeOf(colors, rgb(color), how)?.name;

test("a drawn color is traced to the one it came from", () => {
  assert.equal(named("#112233", "fill"), "accentFill");
  assert.equal(named("#778899", "line"), "border");
  assert.equal(named("#798a9a", "line"), "border", "rounded a little");
  assert.equal(named(colors.foreground, "text"), "foreground");
  assert.equal(named("#ff00ff", "fill"), undefined);
});

test("one color with two uses is named by how it was used", () => {
  const same = { ...colors, border: colors.surface };
  assert.equal(shadeOf(same, rgb(colors.surface), "fill")!.name, "surface");
  assert.equal(shadeOf(same, rgb(colors.surface), "line")!.name, "border");
  assert.equal(colors.accent2, colors.success);
  assert.equal(named(colors.success, "text"), "success", "chosen, not worked out");
});

test("colors a step apart aren't mixed up", () => {
  const close = { ...colors, background: "#292329", input: "#292429" };
  assert.equal(shadeOf(close, rgb("#292429"), "fill")!.name, "input");
  assert.equal(shadeOf(close, rgb("#292329"), "fill")!.name, "background");
});

test("a tint of the background is the background", () => {
  const tint = mix(colors.background, colors.foreground, 0.27);
  assert.equal(named(tint, "fill"), "background");
  assert.equal(named(tint, "text"), undefined);
});
