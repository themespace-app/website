import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { othersFrom, settingsFrom, start } from "../src/files";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

const copy = join(root, "../rust/themespace-cli/data/vscode.vsix");
const unzip = (...args: string[]) => execFileSync("unzip", args, { maxBuffer: 1e8 });

test("the hub's copy is what's here (if not: npm run hub)", () => {
  execFileSync("node", ["scripts/build.mjs"], { cwd: root });
  const kept = unzip("-Z1", copy).toString().trim().split("\n");
  const here = ["package.json", "dist", "media"].flatMap((name) => {
    const at = join(root, name);
    if (!statSync(at).isDirectory()) return [at];
    return readdirSync(at, { recursive: true, withFileTypes: true })
      .filter((one) => one.isFile())
      .map((one) => join(one.parentPath, one.name));
  });
  const stale = here.filter(
    (path) => !unzip("-p", copy, `extension/${relative(root, path)}`).equals(readFileSync(path)),
  );
  assert.deepEqual(stale, []);
  assert.equal(kept.filter((name) => /^extension\/(dist|media)\//.test(name)).length, here.length - 1);
});

test("other apps are named only while the hub that changes them is open", () => {
  const apps = ["Ghostty", "Zed"];
  assert.deepEqual(othersFrom(JSON.stringify({ pid: process.pid, apps })), apps);
  const gone = execFileSync("node", ["-p", "process.pid"]).toString().trim();
  assert.deepEqual(othersFrom(JSON.stringify({ pid: Number(gone), apps })), []);
  assert.deepEqual(othersFrom("half"), []);
  assert.deepEqual(othersFrom(undefined), []);
});

test("a theme only the hub knows stays, with its half", () => {
  const { light: _, ...modes } = start.dark.modes;
  const theme = { ...start.dark, id: "deep-001122", name: "Deep", modes, defaultAppearance: "dark" as const };
  assert.equal(settingsFrom(JSON.stringify({ ...start, dark: theme }))!.dark.id, "deep-001122");
});
