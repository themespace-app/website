import assert from "node:assert/strict";
import { test } from "node:test";
import { fontCatalog, languages } from "@core/theme";
import { sameFonts, samples, shuffleFonts } from "../lib/font-samples";
import { codeLanguages, tokenize } from "../lib/code-samples";
import {
  defaultPreferences,
  parsePreferences,
  siteVariables,
} from "../lib/preferences";

test("site theme and fonts are tracked independently", () => {
  const fonts = { mode: "multi" as const, multi: { heading: "Rubik" } };
  const before = parsePreferences({
    ...defaultPreferences,
    themeId: "comfy",
    fonts,
  });
  const after = parsePreferences({ ...before, themeId: "orchid" });
  assert.deepEqual(after.fonts, fonts);
  const a = siteVariables(before, "dark"),
    b = siteVariables(after, "dark");
  assert.notEqual(a["--app-bg"], b["--app-bg"]);
  assert.equal(a["--app-heading"], b["--app-heading"]);
  assert.match(b["--app-heading"], /Rubik/);
  assert.match(b["--app-sans"], /geist/);
  const { fonts: _f, ...legacy } = before;
  assert.equal(parsePreferences(legacy).fonts.mode, "sync");
});

test("every language has words in its own script, and shuffles only pair real fonts", () => {
  for (const [script] of languages) {
    assert.ok(samples[script], script);
    const font = fontCatalog.find((f) => f.scripts.some(([s]) => s === script))!;
    const range = font.scripts.find(([s]) => s === script)![1];
    const spans = range.split(",").map((r) => r.replace("U+", "").split("-").map((h) => parseInt(h, 16)));
    for (const text of [samples[script].heading, samples[script].body])
      assert.ok([...text].some((c) => spans.some(([a, b = a]) => c.codePointAt(0)! > 255 && c.codePointAt(0)! >= a && c.codePointAt(0)! <= b)), `${script}: ${text}`);
  }
  const pools = { text: ["A", "B"], heading: ["A", "B", "C"], mono: ["M"] };
  for (let i = 0; i <= 10; i++) {
    const f = shuffleFonts(pools, () => i / 10);
    assert.ok(pools.text.includes(f.body!) && f.heading !== f.body && f.heading && f.mono === "M");
  }
  assert.ok(sameFonts({ body: "A", mono: "M" }, { mono: "M", body: "A" }));
  assert.ok(!sameFonts({ body: "A" }, { body: "A", heading: "A" }));
});

test("code is colored without losing a character, in every language and half-typed", () => {
  for (const language of codeLanguages) {
    const tokens = tokenize(language, language.code);
    assert.equal(tokens.map((t) => t.text).join(""), language.code, language.id);
    const kinds = new Set(tokens.map((t) => t.kind));
    for (const kind of ["keyword", "string", "number"] as const)
      assert.ok(kinds.has(kind), `${language.id} has no ${kind}`);
    for (let i = 0; i < language.code.length; i += 7) {
      const part = language.code.slice(0, i);
      assert.equal(tokenize(language, part).map((t) => t.text).join(""), part);
    }
    const start = Date.now();
    for (const nasty of ["\\".repeat(20000), '"'.repeat(20000), "a".repeat(20000), "/*".repeat(10000), "(".repeat(20000), " ".repeat(20000), "-".repeat(20000)])
      tokenize(language, nasty);
    assert.ok(Date.now() - start < 3000, `${language.id} is quick on anything: ${Date.now() - start}ms`);
  }
  const kind = (id: string, text: string) =>
    tokenize(codeLanguages.find((l) => l.id === id)!, codeLanguages.find((l) => l.id === id)!.code).find((t) => t.text === text)?.kind;
  assert.equal(kind("typescript", "settle"), "function");
  assert.equal(kind("typescript", "Promise"), "type");
  assert.equal(kind("python", "self"), "keyword");
  assert.equal(kind("rust", "brightest"), "function");
  assert.equal(kind("json", '"name"'), "type");
  assert.equal(kind("shell", "themespace"), "function");
});
