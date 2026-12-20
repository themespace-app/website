import { readFile, rename, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, relative, resolve } from "node:path";
import type { Theme } from "../../web/lib/theme";

type Entry = { code?: string; theme: Theme };
/** The Rust library's `Catalog::from_json` reads this. */
type Catalog = { from: string[]; themes: Entry[] };

const isFile = (name: string) => /\.json$/i.test(name) && !/^https?:/.test(name);

async function read(file: string): Promise<Catalog | null> {
  let text: string;
  try {
    text = await readFile(file, "utf8");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw new Error(`Couldn't read ${file}.`);
  }
  let found: Partial<Catalog> | null = null;
  try {
    found = JSON.parse(text);
  } catch {}
  if (!Array.isArray(found?.from) || !Array.isArray(found.themes))
    throw new Error(`${file} isn't a catalogue, so it was left alone.`);
  return found as Catalog;
}

/**
 * Writes the themes an app offers, or fetches the ones it lists again when none
 * are named. If one can't be found nothing is written.
 */
export async function writeCatalog(
  file: string,
  names: string[],
  find: (name: string) => Promise<Entry[]>,
) {
  const before = await read(file),
    folder = dirname(resolve(file));
  // Paths are kept from the file's own folder, so it works from anywhere.
  const from = names.length
    ? names.map((name) =>
        isFile(name) ? relative(folder, resolve(name)).replaceAll("\\", "/") : name,
      )
    : before?.from;
  if (!from?.length)
    throw new Error(`Name the themes for ${file}, such as: nord KQMX-HTZR ./brand.theme.json`);
  const themes: Entry[] = [];
  for (const name of from) {
    const at = isFile(name) && !isAbsolute(name) ? resolve(folder, name) : name;
    for (const { code, theme } of await find(at)) {
      const same = themes.find((t) => t.theme.id === theme.id);
      if (same && JSON.stringify(same.theme) !== JSON.stringify(theme))
        throw new Error(`Two of these themes have the ID "${theme.id}". Rename one.`);
      if (!same) themes.push({ ...(code && { code }), theme });
    }
  }
  // A theme a line, so a review shows which ones changed.
  const text = `{\n"from": ${JSON.stringify(from)},\n"themes": [\n${themes
    .map((entry) => JSON.stringify(entry))
    .join(",\n")}\n]\n}\n`;
  const old = new Map(before?.themes.map((t) => [t.theme.id, JSON.stringify(t)]));
  const ids = new Set(themes.map((t) => t.theme.id));
  const written = text !== (before && (await readFile(file, "utf8")));
  if (written) {
    const draft = `${file}.${process.pid}.tmp`;
    await writeFile(draft, text);
    await rename(draft, file);
  }
  return {
    file,
    written,
    themes: themes.map((t) => t.theme.name),
    changed: before
      ? themes.filter((t) => old.get(t.theme.id) !== JSON.stringify(t)).map((t) => t.theme.name)
      : [],
    gone: (before?.themes ?? []).filter((t) => !ids.has(t.theme.id)).map((t) => t.theme.name),
  };
}
