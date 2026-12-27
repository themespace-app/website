// Builds the part that runs in VS Code, and the panel it shows.
import { build } from "esbuild";
import { mkdir, rm } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const dist = join(root, "dist");
await rm(dist, { recursive: true, force: true });
await mkdir(join(dist, "themes"), { recursive: true });
const shared = {
  bundle: true,
  minify: true,
  absWorkingDir: root,
  // The panel's source is in `js`, which may not have its own.
  nodePaths: [join(root, "node_modules")],
  define: { "process.env.NODE_ENV": '"production"' },
  logLevel: "warning",
};
await Promise.all([
  build({
    ...shared,
    entryPoints: ["src/extension.ts"],
    outfile: "dist/extension.cjs",
    platform: "node",
    format: "cjs",
    target: "node20",
    external: ["vscode"],
  }),
  build({
    ...shared,
    entryPoints: ["src/panel.tsx"],
    outfile: "dist/panel.js",
    platform: "browser",
    format: "iife",
    target: "chrome120",
    loader: { ".css": "text" },
  }),
  // What's worn before anyone picked, in case someone finds it in VS Code's own list.
  build({
    ...shared,
    entryPoints: ["src/files.ts"],
    outfile: "dist/files.mjs",
    platform: "node",
    format: "esm",
  }),
]);
const { themeFile, start } = await import(join(dist, "files.mjs"));
const { writeFile } = await import("node:fs/promises");
for (const mode of ["light", "dark"])
  await writeFile(join(dist, "themes", `${mode}.json`), themeFile(start, mode));
await rm(join(dist, "files.mjs"));
