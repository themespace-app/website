import {
  contrast,
  licenses,
  presets,
  resolve,
  rgb,
  type Appearance,
  type Resolved,
  type Theme,
} from "@core/theme";
import sources from "../../core/data/collections.json";
import { github } from "./apps";

/*
 * How Explore sorts themes into colors, looks and families. All of it is
 * worked out from a theme's own colors and name: docs/guide.md, "Explore".
 */
export type Lab = [lightness: number, a: number, b: number];
export function oklab(hex: string): Lab {
  const [r, g, b] = rgb(hex).map((v) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459945 * b),
    m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b),
    s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}
const chroma = ([, a, b]: Lab) => Math.hypot(a, b);
const hue = ([, a, b]: Lab) => ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360;
const distance = (x: Lab, y: Lab) =>
  Math.hypot(x[0] - y[0], x[1] - y[1], x[2] - y[2]);

/** The colors to look for. `to` is where each hue ends, in OKLab degrees. */
export const colors = [
  { id: "blue", label: "Blue", swatch: "#3b82f6", to: 287 },
  { id: "purple", label: "Purple", swatch: "#8b5cf6", to: 322 },
  { id: "pink", label: "Pink", swatch: "#ec4899", to: 366 },
  { id: "red", label: "Red", swatch: "#dc3545", to: 38 },
  { id: "orange", label: "Orange", swatch: "#e8792b", to: 72 },
  { id: "yellow", label: "Yellow", swatch: "#e5b82e", to: 112 },
  { id: "green", label: "Green", swatch: "#3f9d58", to: 165 },
  { id: "teal", label: "Teal", swatch: "#1f9ea8", to: 228 },
  { id: "black", label: "Black", swatch: "#141414", to: 0 },
  { id: "gray", label: "Gray", swatch: "#6b7280", to: 0 },
  { id: "white", label: "White", swatch: "#ffffff", to: 0 },
] as const;
export type ColorId = (typeof colors)[number]["id"];

/** What someone would call a color. `faint` is the least tint that shows. */
export function colorName(hex: string, faint = 0.04): ColorId {
  const lab = oklab(hex);
  if (chroma(lab) < faint)
    return lab[0] > 0.85 ? "white" : lab[0] < 0.24 ? "black" : "gray";
  const h = hue(lab) < 6 ? hue(lab) + 360 : hue(lab);
  return [...colors]
    .filter((c) => c.to)
    .sort((x, y) => x.to - y.to)
    .find((c) => h < c.to)!.id;
}

/**
 * The tabs every list of themes has, in this order. A list leaves out the ones
 * that can't work there: docs/guide.md, "Tabs".
 */
export const tabs = [
  { id: "all", label: "All" },
  { id: "favorites", label: "Favorites" },
  { id: "mine", label: "Mine" },
  { id: "official", label: "Official" },
  { id: "community", label: "Community" },
  { id: "collections", label: "Collections" },
] as const;
export type TabId = (typeof tabs)[number]["id"];
/** The tabs for who's here. One that's open stays, whatever happens to it. */
export const tabsFor = (
  { canKeep, hasMine }: { canKeep: boolean; hasMine: boolean },
  open: TabId,
) =>
  tabs.filter(
    ({ id }) =>
      (id !== "favorites" && id !== "mine") ||
      (canKeep && (id === "favorites" || hasMine || open === id)),
  );

/** How a theme's colors look, whichever they are. */
export const styles = [
  { value: "vivid", label: "Vivid" },
  { value: "muted", label: "Muted" },
  { value: "high-contrast", label: "High contrast" },
  { value: "low-contrast", label: "Low contrast" },
] as const;
type StyleId = (typeof styles)[number]["value"];

/** Widely known themes, in the order they're shown. A list we keep, not a count. */
export const classics = [
  "Catppuccin",
  "Tokyo Night",
  "Dracula",
  "Nord",
  "Gruvbox",
  "Rosé Pine",
  "Solarized",
  "Atom One Dark",
  "Kanagawa",
  "Everforest",
  "GitHub",
  "Monokai",
  "Ayu",
  "SynthWave '84",
  "Flexoki",
  "Vesper",
];

export const sorts = [
  { value: "best", label: "Best known" },
  { value: "name", label: "A to Z" },
  { value: "color", label: "By color" },
  { value: "dark", label: "Darkest first" },
  { value: "light", label: "Lightest first" },
] as const;
type SortId = (typeof sorts)[number]["value"];
/** The same for a list of collections. */
export const setSorts = [
  { value: "best", label: "Best known" },
  { value: "name", label: "A to Z" },
  { value: "size", label: "Most themes" },
] as const;
type SetSortId = (typeof setSorts)[number]["value"];

export type Item = {
  id: string;
  theme: Theme;
  preset?: boolean;
  publishedAt?: string;
};
export type Filters = {
  tab: TabId;
  /** The open collection. Without one, that tab lists them all. */
  collection: string;
  q: string;
  mode: "" | Appearance;
  /** Which color of a theme `color` and `near` look at. */
  by: "background" | "accent";
  color: "" | ColorId;
  /** A picked color: the closest themes come first. */
  near: string;
  family: string;
  style: "" | StyleId;
  license: "" | Theme["license"];
  sort: SortId;
  /** How the list of collections is sorted. */
  sets: SetSortId;
};
export const noFilters: Filters = {
  tab: "all",
  collection: "",
  q: "",
  mode: "",
  by: "background",
  color: "",
  near: "",
  family: "",
  style: "",
  license: "",
  sort: "best",
  sets: "best",
};

const families: [name: string, match: RegExp][] = [
  ["Nightfox", /^(night|carbon|dawn|day|dusk|nord|tera)fox$/i],
  ["Material", /^material(?! dark$)\b/i],
  ...[
    "3024",
    "Atelier",
    "Ayu",
    "Black Metal",
    "Catppuccin",
    "Chicago",
    "Chinoiserie",
    "Da One",
    "Equilibrium",
    "Eva",
    "Everforest",
    "GitHub",
    "Gruvbox",
    "Horizon",
    "Kanagawa",
    "Kissa",
    "Lumina",
    "Monokai",
    "Night Lion",
    "Penumbra",
    "Precious",
    "Primer",
    "Rosé Pine",
    "Selenized",
    "Sequoia",
    "Serendipity",
    "Solarized",
    "Space Gray Eighties",
    "Stranger Theme",
    "Tango",
    "Tokyo City",
    "Tokyo Night",
    "Tokyodark",
    "Tomorrow",
    "Windows",
    "Yesterday",
  ].map((name): [string, RegExp] => [
    name,
    new RegExp(`^${name}(?![\\p{L}\\d])`, "iu"),
  ]),
];
const familyNamed = (name: string) =>
  families.find(([, match]) => match.test(name))?.[0];
/** The family a built-in theme is a version of, or its own name. */
export const familyOf = (item: Item) =>
  (item.preset && familyNamed(item.theme.name)) || item.theme.name;

/** Themes that belong together. The hub has the same ones. */
export const collections = [
  "Classics",
  "ThemeSpace",
  "Atelier",
  "Black Metal",
  "Catppuccin",
  "Da One",
  "Everforest",
  "GitHub",
  "Gruvbox",
  "Lumina",
  "Material",
  "Nightfox",
  "Rosé Pine",
  "Stranger Theme",
  "Tokyo Night",
  "Windows",
  // The ones that are someone else's, each with its license.
  ...sources.map(({ name }) => name),
];
const isFrom = (source: string, theme: Item["theme"]) =>
  theme.description.endsWith(`from the ${source} collection.`);
/** Whether a collection has a theme. What people publish is never in one. */
export function isIn(collection: string, { theme, preset }: Item) {
  if (!preset) return false;
  switch (collection) {
    case "Classics":
      return classics.includes(theme.name);
    case "ThemeSpace":
      return theme.author === "ThemeSpace";
    default:
      return sources.some(({ name }) => name === collection)
        ? isFrom(collection, theme)
        : familyNamed(theme.name) === collection;
  }
}
/** "Ann, Ben, Cleo and 4 more" */
const listed = (names: string[]) => {
  const few = names.length > 4 ? names.slice(0, 3) : names,
    more = names.length - few.length;
  return more
    ? `${few.join(", ")} and ${more} more`
    : few.join(", ").replace(/, ([^,]*)$/, " and $1");
};
/** Who made a collection, its license, and where its colors are from. */
export function creditsOf(collection: string, items: Item[]) {
  const own = sources.find(({ name }) => name === collection);
  if (own)
    return {
      by: own.by,
      license: own.license,
      licenseUrl: own.licenseUrl,
      source: own.url.replace(/^https:\/\/(github\.com\/)?/, ""),
      url: own.url,
    };
  const inside = items.filter((item) => isIn(collection, item)),
    // The rest of a family are the starters, from each theme's own project.
    from = sources.find(({ name }) =>
      inside.some(({ theme }) => isFrom(name, theme)),
    ),
    many =
      from && inside.filter(({ theme }) => isFrom(from.name, theme)).length;
  const all = (of: (theme: Item["theme"]) => string) => [
    ...new Set(inside.map(({ theme }) => of(theme))),
  ];
  const ours = collection === "ThemeSpace";
  return {
    by: listed(all(({ author }) => author).filter((a) => a !== "Unknown")),
    license: listed(all(({ license }) => license)),
    licenseUrl: ours
      ? "https://creativecommons.org/publicdomain/zero/1.0/"
      : from?.licenseUrl,
    source: ours ? "themespace-app/core" : from?.name,
    url: ours ? `${github}core` : from?.url,
    part: many && many < inside.length ? ` (${many} of ${inside.length})` : "",
  };
}
const starters = new Set(presets.map(({ id }) => id));
/** Classics first, then the other starters, then the rest. */
function fame({ theme, preset }: Item) {
  const place = preset ? classics.indexOf(theme.name) : -1;
  if (place >= 0) return place;
  return classics.length + (preset && starters.has(theme.id) ? 0 : 1);
}

type Look = {
  mode: Appearance;
  colors: Resolved;
  background: Lab;
  accent: Lab;
  /** How strong its colors are on average, and its text's contrast. */
  strength: number;
  contrast: number;
};
const known = new WeakMap<Theme, Look[]>();
/** Each side a theme has, its usual one first. */
export function looks(theme: Theme): Look[] {
  const found = known.get(theme);
  if (found) return found;
  const made = (["dark", "light"] as const)
    .filter((mode) => theme.modes[mode])
    .sort((x) => (x === theme.defaultAppearance ? -1 : 1))
    .map((mode) => {
      const colors = resolve(theme, mode);
      const strong = [
        "accent",
        "error",
        "warning",
        "success",
        "syntaxKeyword",
        "syntaxString",
        "syntaxNumber",
      ].map((role) => chroma(oklab(colors[role])));
      return {
        mode,
        colors,
        background: oklab(colors.background),
        accent: oklab(colors.accent),
        strength: strong.reduce((sum, c) => sum + c, 0) / strong.length,
        contrast: contrast(colors.background, colors.foreground),
      };
    });
  known.set(theme, made);
  return made;
}
/** A background shows its tint long before a small accent does. */
const nameOf = (look: Look, by: Filters["by"]) =>
  by === "background"
    ? colorName(look.colors.background, 0.012)
    : colorName(look.colors.accent);

function has(look: Look, style: Filters["style"]) {
  switch (style) {
    case "":
      return true;
    case "vivid":
      return look.strength >= 0.17;
    case "muted":
      return look.strength <= 0.1;
    case "high-contrast":
      return look.contrast >= 13;
    case "low-contrast":
      return look.contrast <= 6.5;
  }
}
const isHex = (text: string) => /^#[0-9a-f]{6}$/i.test(text);

export type Card<T extends Item> = {
  item: T;
  mode: Appearance;
  colors: Resolved;
  family: string;
  /** How many themes its family has, matching or not. */
  versions: number;
};
/**
 * The themes that match, and how many. Versions share a card in the long lists.
 * Favorites and a person's own are passed in as they are.
 */
export function find<T extends Item>(
  items: T[],
  filters: Filters,
): { cards: Card<T>[]; count: number } {
  const text = filters.q.trim().toLowerCase(),
    near = isHex(text) ? text : filters.near,
    target = near ? oklab(near) : undefined,
    words = isHex(text) ? "" : text;
  const inside = filters.tab === "collections" ? filters.collection : "";
  const sizes = new Map<string, number>();
  const matches = items.flatMap((item) => {
    const family = familyOf(item);
    if (item.preset) sizes.set(family, (sizes.get(family) ?? 0) + 1);
    if (filters.family && family !== filters.family) return [];
    if (inside && !isIn(inside, item)) return [];
    if (filters.tab === "official" && !item.preset) return [];
    if (filters.tab === "community" && item.preset) return [];
    if (filters.license && item.theme.license !== filters.license) return [];
    const { name, author, description } = item.theme;
    const said = `${name} ${author} ${description}`.toLowerCase();
    const fits = looks(item.theme).filter(
      (look) =>
        (!filters.mode || look.mode === filters.mode) &&
        (!filters.color || nameOf(look, filters.by) === filters.color) &&
        has(look, filters.style) &&
        // Naming a color finds its themes as well as anything called that.
        (!words || said.includes(words) || nameOf(look, filters.by) === words),
    );
    if (!fits.length) return [];
    const off = (look: Look) => distance(look[filters.by], target!);
    const look = target
      ? fits.reduce((best, next) => (off(next) < off(best) ? next : best))
      : fits[0];
    return [{ item, look, family, off: target ? off(look) : 0 }];
  });
  type Match = (typeof matches)[number];
  const byName = (x: Match, y: Match) =>
    x.item.theme.name.localeCompare(y.item.theme.name, "en");
  const place = (look: Look) => {
    const name = nameOf(look, filters.by);
    return (
      colors.findIndex((c) => c.id === name) * 1000 + hue(look[filters.by])
    );
  };
  matches.sort((x, y) => {
    if (target) return x.off - y.off || byName(x, y);
    if (filters.sort === "color")
      return place(x.look) - place(y.look) || byName(x, y);
    if (filters.sort === "dark")
      return x.look.background[0] - y.look.background[0] || byName(x, y);
    if (filters.sort === "light")
      return y.look.background[0] - x.look.background[0] || byName(x, y);
    if (filters.sort === "best") {
      // The last ones starred come first already.
      if (filters.tab === "favorites") return 0;
      if (filters.tab === "community")
        return (y.item.publishedAt ?? "").localeCompare(
          x.item.publishedAt ?? "",
        );
      if (filters.tab !== "mine")
        return fame(x.item) - fame(y.item) || byName(x, y);
    }
    return byName(x, y);
  });
  const isLong =
    !words &&
    !filters.family &&
    (filters.tab === "all" ||
      filters.tab === "official" ||
      inside === "Tinted Theming");
  const cards = new Map<string, Card<T>>();
  for (const { item, look, family } of matches) {
    const key = isLong && item.preset ? family : item.id;
    if (!cards.has(key))
      cards.set(key, {
        item,
        mode: look.mode,
        colors: look.colors,
        family,
        versions: (isLong && item.preset && sizes.get(family)) || 1,
      });
  }
  return { cards: [...cards.values()], count: matches.length };
}
/** The collections with something that matches, and what licenses they're under. */
export const findSets = <T extends Item>(items: T[], filters: Filters) => {
  const sets = collections
    .map((name) => ({
      name,
      ...find(items, { ...filters, tab: "collections", collection: name }),
      licenses: licensesOf(items.filter((item) => isIn(name, item))),
    }))
    .filter(({ count }) => count > 0);
  if (filters.sets === "name")
    sets.sort((x, y) => x.name.localeCompare(y.name, "en"));
  if (filters.sets === "size") sets.sort((x, y) => y.count - x.count);
  return sets;
};
/** The licenses some themes have, the most used first. */
export function licensesOf(items: Item[]) {
  const counts = new Map<Theme["license"], number>();
  for (const { theme } of items)
    counts.set(theme.license, (counts.get(theme.license) ?? 0) + 1);
  return [...counts].sort((x, y) => y[1] - x[1]).map(([license]) => license);
}
/** How many themes each color would find, with the other filters as they are. */
export const colorCounts = (items: Item[], filters: Filters) =>
  new Map(
    colors.map(({ id }) => [
      id,
      find(items, { ...filters, color: id, near: "" }).count,
    ]),
  );

const allowed: { [K in keyof Filters]?: readonly string[] } = {
  tab: tabs.map((t) => t.id),
  collection: collections,
  style: styles.map((s) => s.value),
  mode: ["light", "dark"],
  by: ["background", "accent"],
  color: colors.map((c) => c.id),
  license: licenses,
  sort: sorts.map((s) => s.value),
  sets: setSorts.map((s) => s.value),
  family: families.map(([name]) => name),
};
/** Tabs there used to be. Addresses with them still open what they did. */
const moved: Record<string, Partial<Filters> | undefined> = {
  classics: { tab: "collections", collection: "Classics" },
  themespace: { tab: "collections", collection: "ThemeSpace" },
  people: { tab: "community" },
  ...Object.fromEntries(styles.map(({ value }) => [value, { style: value }])),
};
/** The filters an address names. Anything it gets wrong is left out. */
export function readFilters(search: string): Filters {
  const params = new URLSearchParams(search),
    old = params.get("tab") ?? "",
    filters = { ...noFilters, ...(Object.hasOwn(moved, old) && moved[old]) };
  // It was a collection before it was a tab.
  if (params.get("collection") === "Community") {
    params.delete("collection");
    params.set("tab", "community");
  }
  for (const key of Object.keys(noFilters) as (keyof Filters)[]) {
    const value = params.get(key);
    if (!value) continue;
    if (
      key === "near"
        ? isHex(value)
        : key === "q" || allowed[key]!.includes(value)
    )
      Object.assign(filters, { [key]: value.slice(0, 80) });
  }
  return filters;
}
export function writeFilters(filters: Filters) {
  const params = new URLSearchParams();
  for (const key of Object.keys(noFilters) as (keyof Filters)[])
    if (filters[key] !== noFilters[key]) params.set(key, filters[key]);
  const text = params.toString();
  return text && `?${text}`;
}
