import assert from "node:assert/strict";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import { systemBootstrap } from "../lib/system";

test("a visitor's system is known before the first paint", () => {
  for (const [userAgent, expected] of [
    ["Mozilla/5.0 (X11; Linux x86_64)", "Linux"],
    ["Mozilla/5.0 (Windows NT 10.0; Win64; x64)", "Windows"],
    ["Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", "macOS"],
    ["Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)", "macOS"],
    ["Mozilla/5.0 (Linux; Android 15; Pixel 9)", "Linux"],
    ["something else", "Linux"],
  ]) {
    const dataset: Record<string, string> = {};
    runInNewContext(systemBootstrap, {
      navigator: { userAgent },
      document: { documentElement: { dataset } },
    });
    assert.equal(dataset.system, expected);
  }
});
