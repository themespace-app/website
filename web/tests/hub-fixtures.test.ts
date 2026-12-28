import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { hubFiles } from "@core/rust-fixtures";

test("the hub's templates and fixtures are up to date", () => {
  for (const [file, text] of Object.entries(hubFiles()))
    assert.ok(
      readFileSync(new URL(`../../rust/themespace-cli/${file}`, import.meta.url), "utf8") === text,
      `rust/themespace-cli/${file} is out of date. Run: npm run hub:fixtures`,
    );
});
