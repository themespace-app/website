import assert from "node:assert/strict";
import test from "node:test";
import { hasManagers, withManager } from "../lib/package-managers";

test("each package manager adds a package its own way, line for line", () => {
  const code = "# In your project\nnpm install ~/a-0.1.0.tgz";
  assert.equal(
    withManager(code, "pnpm"),
    "# In your project\npnpm add ~/a-0.1.0.tgz",
  );
  assert.equal(
    withManager("npx tauri add opener", "bun"),
    "bunx tauri add opener",
  );
  assert.equal(withManager(code, "npm"), code);
});
test("building a package from its source stays npm, without tabs", () => {
  const code = "npm ci && npm run build\nnpm pack --pack-destination ~";
  assert.equal(hasManagers(code), false);
  assert.equal(withManager(code, "yarn"), code);
});
