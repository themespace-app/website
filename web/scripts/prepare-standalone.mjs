import { cpSync, mkdirSync, rmSync } from "node:fs";

mkdirSync("dist/standalone/scripts", { recursive: true });
cpSync(
  "scripts/start-production.mjs",
  "dist/standalone/scripts/start-production.mjs",
);
cpSync("drizzle", "dist/standalone/drizzle", { recursive: true });
// The fonts are a submodule, whose .git file says where it is on this computer.
for (const folder of ["dist/client", "dist/standalone/dist/client"])
  rmSync(`${folder}/typefaces/.git`, { force: true });
