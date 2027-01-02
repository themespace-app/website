import { gunzipSync, strFromU8 } from "fflate";
import { findApp } from "./apps";

/** A file of a plugin, on its way to the page. */
export type PluginFile = { path: string; base64: string; run: boolean };

/** The files in a repository's archive, without the folder they're all in. */
export function readTar(tar: Uint8Array): PluginFile[] {
  const files: PluginFile[] = [];
  for (let at = 0; at + 512 <= tar.length && tar[at];) {
    const text = (from: number, size: number) =>
      strFromU8(tar.subarray(at + from, at + from + size))
        .split("\0")[0]
        .trim();
    const size = parseInt(text(124, 12), 8) || 0,
      path = [text(345, 155), text(0, 100)]
        .filter(Boolean)
        .join("/")
        .replace(/^[^/]+\//, "");
    // Only ordinary files, and not what only the repository needs.
    if (["", "0"].includes(text(156, 1)) && !path.startsWith(".github/"))
      files.push({
        path,
        base64: btoa(
          Array.from(tar.subarray(at + 512, at + 512 + size), (byte) =>
            String.fromCharCode(byte),
          ).join(""),
        ),
        run: (parseInt(text(100, 8), 8) & 0o100) > 0,
      });
    at += 512 + Math.ceil(size / 512) * 512;
  }
  return files;
}

const hour = 3_600_000;
const kept = new Map<string, { at: number; files: PluginFile[] }>();
/** What's in an app's plugin when it can be copied into place, from our own GitHub. */
export async function readPlugin(id: string) {
  const plugin = findApp(id)?.plugin,
    copy = plugin?.steps.find((step) => step.copy)?.copy;
  if (!plugin || !copy) return;
  const had = kept.get(id);
  if (had && Date.now() - had.at < hour) return had.files;
  const answer = await fetch(
    `https://codeload.github.com/themespace-app/${plugin.repo}/tar.gz/refs/heads/main`,
    { signal: AbortSignal.timeout(15_000) },
  );
  if (!answer.ok) throw new Error(`GitHub answered ${answer.status}.`);
  const all = readTar(gunzipSync(new Uint8Array(await answer.arrayBuffer())));
  const files = copy.file ? all.filter(({ path }) => path === copy.name) : all;
  if (!files.length) throw new Error("The plugin is empty.");
  kept.set(id, { at: Date.now(), files });
  return files;
}
