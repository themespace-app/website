import { canonical, readCode } from "../../../web/lib/codes";
import { parseTheme, slugify, type Appearance, type Theme } from "../../../web/lib/theme";
import { everything, type Catalog } from "./catalog";
import { controls, type Changes } from "./controls";

/** Which appearance to use; `system` follows the computer. */
export type Mode = "system" | Appearance;
/** A theme someone made or added. */
export type Added = {
  theme: Theme;
  /** The code it came with. An edited theme has none. */
  code?: string;
  /** The code opens for nobody else, so there's no link to share. */
  private?: boolean;
};
/**
 * What a person chose in an app. It's the same JSON as the Rust crate's
 * `Settings`, and every function here returns a new one.
 */
export type Settings = {
  mode: Mode;
  /** What the sliders changed, over whichever theme is in use. */
  changes: Changes;
  light: Theme;
  dark: Theme;
  added: Added[];
};

export const appearances = ["light", "dark"] as const;
/** What someone starts with. */
export const startWith = (catalog: Catalog): Settings => ({
  mode: "system",
  changes: {},
  light: catalog.fallback("light"),
  dark: catalog.fallback("dark"),
  added: [],
});
export const defaultSettings: Settings = startWith(everything);

export const has = (theme: Theme, appearance: Appearance) =>
  !!theme.modes[appearance];
/** This appearance, or the only one the theme has. */
export const nearest = (theme: Theme, appearance: Appearance): Appearance =>
  has(theme, appearance) ? appearance : appearance === "dark" ? "light" : "dark";
/** The mode to follow: a catalogue without any light themes is always dark. */
export const modeOf = ({ mode, light, dark }: Settings): Mode =>
  !has(light, "light") ? "dark" : !has(dark, "dark") ? "light" : mode;
export const uses = (settings: Settings, id: string, appearance: Appearance) =>
  settings[appearance].id === id;
export const isOwn = (settings: Settings, id: string) =>
  settings.added.some((a) => a.theme.id === id);

/** The code that stands for a theme, if it's known. */
export function codeFor(
  settings: Settings,
  id: string,
  catalog: Catalog = everything,
): string | undefined {
  const mine = settings.added.find((a) => a.theme.id === id);
  return mine ? mine.code : catalog.codeOf(id);
}

/** The featured themes, the person's own, and whatever else is in use. */
export function mainList(settings: Settings, catalog: Catalog = everything): Theme[] {
  const list = [...catalog.featured, ...settings.added.map((a) => a.theme)];
  for (const appearance of appearances)
    if (!list.some((t) => t.id === settings[appearance].id))
      list.push(settings[appearance]);
  return list;
}

/** Without capitals or accents, so "rose" finds "Rosé". */
const plain = (text: string) => text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase();

/** Themes whose name and author hold every word of the search. */
export function search(themes: readonly Theme[], query: string): Theme[] {
  const words = plain(query).split(/\s+/).filter(Boolean);
  return themes.filter((theme) => {
    const text = plain(`${theme.name} ${theme.author}`);
    return words.every((word) => text.includes(word));
  });
}

/** Uses a theme for light or dark, or for every appearance it has. */
export function choose(
  settings: Settings,
  theme: Theme,
  only?: Appearance,
): Settings {
  const next = { ...settings };
  for (const appearance of only ? [only] : appearances)
    if (has(theme, appearance)) next[appearance] = theme;
  return next;
}

/** Adds a theme or replaces the one with its ID, wherever it's in use. */
export function keep(
  settings: Settings,
  added: Added,
  catalog: Catalog = everything,
): Settings {
  const next = { ...settings };
  const { id } = added.theme;
  for (const appearance of appearances)
    if (next[appearance].id === id)
      next[appearance] = has(added.theme, appearance)
        ? added.theme
        : catalog.fallback(appearance);
  next.added = isOwn(settings, id)
    ? settings.added.map((a) => (a.theme.id === id ? added : a))
    : [...settings.added, added];
  return next;
}

export type Kept = {
  settings: Settings;
  /** The theme as it is here, which may have an ID of its own. */
  theme: Theme;
};

/**
 * Keeps a theme without using it. A newer copy of one added before replaces
 * it; any other with the same ID gets an ID of its own, so adding a theme never
 * loses one.
 */
export function insert(
  settings: Settings,
  { theme, ...rest }: Added,
  catalog: Catalog = everything,
): Kept {
  let next = theme;
  for (let n = 2; ; n++) {
    const { id } = next;
    const shipped = catalog.find(id);
    if (shipped && canonical(shipped) === canonical(next))
      return { settings, theme: shipped };
    const old = settings.added.find((a) => a.theme.id === id)?.theme;
    const same = old && old.name === next.name && old.author === next.author;
    if (!catalog.has(id) && (!old || same)) break;
    next = { ...theme, id: `${theme.id}-${n}` };
  }
  return { settings: keep(settings, { theme: next, ...rest }, catalog), theme: next };
}

/** Keeps a theme and uses it. */
export function add(settings: Settings, added: Added, catalog: Catalog = everything): Kept {
  const kept = insert(settings, added, catalog);
  return { ...kept, settings: choose(kept.settings, kept.theme) };
}

/**
 * Adds a theme and uses it so that it shows: one without the half on screen brings its
 * other half with it. Trying a theme wears this without saving it.
 */
export function adopt(
  settings: Settings,
  added: Added,
  systemIsDark: boolean,
  catalog: Catalog = everything,
): Kept {
  const kept = add(settings, added, catalog);
  const mode = modeOf(settings);
  const shown = mode === "system" ? (systemIsDark ? "dark" : "light") : mode;
  return has(kept.theme, shown)
    ? kept
    : { ...kept, settings: { ...kept.settings, mode: nearest(kept.theme, shown) } };
}

/** Keeps themes without changing which are in use, as `insert` does each. */
export function insertAll(
  settings: Settings,
  added: readonly Added[],
  catalog: Catalog = everything,
): { settings: Settings; themes: Theme[] } {
  const themes = added.map((one) => {
    const kept = insert(settings, one, catalog);
    settings = kept.settings;
    return kept.theme;
  });
  return { settings, themes };
}

/**
 * Every theme made or added here, as one file in the format `themespace catalog`
 * writes, so an app can also ship it as its catalogue.
 */
export const exportThemes = (settings: Settings): string =>
  `{\n"themes": [\n${settings.added.map((added) => JSON.stringify(added)).join(",\n")}\n]\n}\n`;

/** Removes an added theme. Where it was in use, the catalogue's first takes its place. */
export function remove(
  settings: Settings,
  id: string,
  catalog: Catalog = everything,
): Settings {
  if (!isOwn(settings, id)) return settings;
  const or = (appearance: Appearance) =>
    settings[appearance].id === id ? catalog.fallback(appearance) : settings[appearance];
  return {
    ...settings,
    light: or("light"),
    dark: or("dark"),
    added: settings.added.filter((a) => a.theme.id !== id),
  };
}

/** An ID nothing else has. */
export function freeId(
  settings: Settings,
  name: string,
  catalog: Catalog = everything,
): string {
  const wanted = slugify(name);
  let id = wanted;
  for (let n = 2; catalog.has(id) || isOwn(settings, id); n++) id = `${wanted}-${n}`;
  return id;
}

/** Reads saved settings. A part that can't be read becomes its default. */
export function readSettings(value: unknown, catalog: Catalog = everything): Settings {
  const saved = (value && typeof value === "object" ? value : {}) as Record<string, unknown>;
  const theme = (raw: unknown): Theme | undefined => {
    try {
      return parseTheme(raw);
    } catch {
      return undefined;
    }
  };
  const slot = (appearance: Appearance) => {
    const found = theme(saved[appearance]);
    return found && has(found, appearance) ? found : catalog.fallback(appearance);
  };
  const changes: Changes = {};
  const given = (saved.changes ?? {}) as Record<string, unknown>;
  for (const { key, min, max } of controls) {
    const moved = given[key];
    if (typeof moved === "number" && Number.isFinite(moved))
      changes[key] = Math.min(max, Math.max(min, moved));
  }
  const added: Added[] = [];
  for (const item of Array.isArray(saved.added) ? saved.added : []) {
    const found = theme(item?.theme),
      code = typeof item?.code === "string" ? readCode(item.code) : null;
    if (found)
      added.push({
        theme: found,
        ...(code && { code }),
        ...(item.private === true && { private: true }),
      });
  }
  return {
    mode: saved.mode === "light" || saved.mode === "dark" ? saved.mode : "system",
    changes,
    light: slot("light"),
    dark: slot("dark"),
    added,
  };
}
