import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const cargo = (...args: string[]) =>
  execFileSync("cargo", args, {
    cwd: fileURLToPath(new URL("../../rust", import.meta.url)),
    encoding: "utf8",
    maxBuffer: 1e8,
    stdio: ["ignore", "pipe", "inherit"],
  });

/** The program these tests run, as `npm test` just built it. */
export const cli = `${
  (JSON.parse(cargo("metadata", "--no-deps", "--format-version=1")) as { target_directory: string })
    .target_directory
}/debug/themespace${process.platform === "win32" ? ".exe" : ""}`;
