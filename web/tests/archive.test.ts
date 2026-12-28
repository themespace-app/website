import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { test } from "node:test";
import { strFromU8, unzipSync } from "fflate";
import { generateTarget } from "@core/exporters";
import { bundleFiles } from "@core/package";
import { presets } from "@core/theme";
import { zipFiles } from "../lib/archive";

const source = structuredClone(presets[1]);
source.name = "Export contract";
source.id = "export-contract";
source.fonts = { body: "IBM Plex Sans", mono: "IBM Plex Mono" };
source.modes.dark!.accent = "#123abc";
source.modes.light!.accent = "#874201";
source.modes.dark!.overrides = {
  syntaxKeyword: "#ab12cd",
  ansi15: "#eeddff",
  chart5: "#fd3478",
};
const mainFile = (id: string, suffix: string) =>
  generateTarget(source, id).find((f) => f.path.endsWith(suffix))!.content;

test("ZIP downloads round-trip complete UTF-8 files and reject traversal", async () => {
  const files = bundleFiles({ ...source, name: "Café 夕方" }, [
    "spicetify",
    "betterdiscord",
    "firefox",
    "css",
  ]);
  const bytes = zipFiles("Café 夕方", files),
    contents = unzipSync(bytes);
  assert.equal(Object.keys(contents).length, files.length);
  for (const file of files)
    assert.equal(strFromU8(contents[`cafe/${file.path}`]), file.content);
  for (const path of ["../escape", "/absolute", "a/../../escape", "a\\b"])
    assert.throws(
      () => zipFiles("test", [{ path, content: "test" }]),
      /Unsafe/,
    );
  const lua = mainFile("neovim", "-dark.lua");
  execFileSync("luac", ["-p", "-"], { input: lua });
});
