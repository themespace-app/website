import { readCode } from "../../../web/lib/codes";
import { parseTheme, presets, type Appearance, type Theme } from "../../../web/lib/theme";
import shipped from "../../../rust/themespace/data/codes.json";
import type { Added } from "./settings";

/** The themes an app offers. Make one with `createCatalog`. */
export type Catalog = {
  /** The ones there from the start. People start with the first. */
  readonly themes: readonly Theme[];
  /** The few to show before someone asks for more. */
  readonly featured: readonly Theme[];
  /** Whether there are more than the featured ones. */
  readonly hasMore: boolean;
  /** The ones that `load` brings. None until then. */
  rest(): readonly Theme[];
  /** Brings the rest, and gives every theme. */
  load(): Promise<readonly Theme[]>;
  /** Whether this ID belongs to one of them, loaded or not. */
  has(id: string): boolean;
  /** One that's loaded. */
  find(id: string): Theme | undefined;
  codeOf(id: string): string | undefined;
  byCode(code: string): Promise<Theme | undefined>;
  /** The first theme with this appearance, or the first of all. */
  fallback(appearance: Appearance): Theme;
};

/** ThemeSpace's own themes and the well-known ones. */
export const themespace: readonly Theme[] = presets;
/** Hundreds of schemes from Tinted Theming. They load when someone looks for more. */
export const tinted = Object.freeze({ rest: "tinted" as const });
const codeOfShipped = new Map(Object.entries(shipped).map(([code, id]) => [id, code]));
const ours = new Set<unknown>(presets);

/** The code of a theme ThemeSpace ships, whether or not this app offers it. */
export const shippedCode = (id: string) => codeOfShipped.get(id);

/** Some of ThemeSpace's own themes, by code or ID, in this order. */
export const pick = (...names: string[]): Theme[] =>
  names.map((name) => {
    const id = (shipped as Record<string, string>)[readCode(name) ?? ""] ?? name;
    const theme = presets.find((t) => t.id === name) ?? presets.find((t) => t.id === id);
    if (theme) return theme;
    throw new Error(
      `ThemeSpace has no theme of its own with the code or ID ${name}. Other themes go in a file: themespace catalog themes.json ${name}`,
    );
  });

/** The themes in a catalogue file, a list of themes, or one theme. */
export function entries(file: unknown): Added[] {
  const themes = (file as { themes?: unknown } | null)?.themes;
  const list = Array.isArray(file) ? file : Array.isArray(themes) ? themes : [file];
  return list.map((entry, i) => {
    if (ours.has(entry)) return { theme: entry as Theme, code: codeOfShipped.get(entry.id) };
    const code = typeof entry?.code === "string" ? readCode(entry.code) : null;
    try {
      return {
        theme: parseTheme(entry?.theme ?? entry),
        ...(code && { code }),
        ...(entry.private === true && { private: true }),
      };
    } catch (error) {
      if (list.length === 1) throw error;
      throw new Error(`Theme ${i + 1}: ${(error as Error).message}`);
    }
  });
}

/**
 * Puts together the themes an app offers, from any of `themespace`, `pick(…)`, themes of
 * its own, a file made by `themespace catalog`, and `tinted`, which always comes last.
 */
export function createCatalog(
  sources: readonly (Theme | readonly Theme[] | object)[],
  { main = 6 }: { /** How many to show on the panel's first page. */ main?: number } = {},
): Catalog {
  const themes: Theme[] = [],
    codes = new Map<string, string>();
  /** The same theme twice counts once. Another with its ID gets one of its own. */
  function push(all: Theme[], { theme, code }: Added) {
    let next = theme;
    for (let n = 2; ; n++) {
      const same = all.find((t) => t.id === next.id);
      if (!same) all.push(next);
      if (!same || JSON.stringify(same) === JSON.stringify(next)) break;
      next = { ...theme, id: `${theme.id}-${n}` };
    }
    if (code && !codes.has(code)) codes.set(code, next.id);
  }
  for (const source of sources)
    if (source !== tinted) for (const entry of entries(source)) push(themes, entry);
  if (!themes.length) throw new Error("A catalogue needs a theme besides `tinted`.");

  const later = new Map(
    sources.includes(tinted)
      ? [...codeOfShipped].filter(([id]) => !presets.some((t) => t.id === id))
      : [],
  );
  const laterCodes = new Set(later.values());
  let every: readonly Theme[] = themes;
  let loading: Promise<readonly Theme[]> | undefined;
  const load = () =>
    (loading ??= later.size
      ? import("../../../web/data/catalog.json").then(
          (file) => {
            const all = [...themes];
            for (const theme of file.default as unknown as Theme[])
              push(all, { theme, code: later.get(theme.id) });
            return (every = all);
          },
          (error) => {
            loading = undefined;
            throw error;
          },
        )
      : Promise.resolve(themes));
  const find = (id: string) => every.find((t) => t.id === id);
  return {
    themes,
    featured: themes.slice(0, main),
    hasMore: themes.length > main || later.size > 0,
    rest: () => every.slice(themes.length),
    load,
    has: (id) => !!find(id) || later.has(id),
    find,
    codeOf(id) {
      for (const [code, theme] of codes) if (theme === id) return code;
      return find(id) ? undefined : later.get(id);
    },
    async byCode(code) {
      if (!codes.has(code) && laterCodes.has(code)) await load();
      const id = codes.get(code);
      return id === undefined ? undefined : find(id);
    },
    fallback: (appearance) => themes.find((t) => t.modes[appearance]) ?? themes[0],
  };
}

/** Everything ThemeSpace ships: what an app that chooses nothing offers. */
export const everything = createCatalog([themespace, tinted]);
