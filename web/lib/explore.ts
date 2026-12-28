import {
  contrast,
  resolve,
  rgb,
  type Appearance,
  type Resolved,
  type Theme,
} from "@core/theme";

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

export const kinds = [
  { id: "classics", label: "Classics" },
  { id: "themespace", label: "By ThemeSpace" },
  { id: "people", label: "From people" },
  { id: "vivid", label: "Vivid" },
  { id: "muted", label: "Muted" },
  { id: "high-contrast", label: "High contrast" },
  { id: "low-contrast", label: "Low contrast" },
] as const;
export type KindId = (typeof kinds)[number]["id"];
/** Widely known themes, in the order Discover shows them. A list we keep, not a count. */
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
  { value: "name", label: "A to Z" },
  { value: "color", label: "By color" },
  { value: "dark", label: "Darkest first" },
  { value: "light", label: "Lightest first" },
] as const;
type SortId = (typeof sorts)[number]["value"];

export type Item = {
  id: string;
  theme: Theme;
  preset?: boolean;
  publishedAt?: string;
};
export type Filters = {
  tab: "discover" | "all" | "mine";
  q: string;
  mode: "" | Appearance;
  /** Which color of a theme `color` and `near` look at. */
  by: "background" | "accent";
  color: "" | ColorId;
  /** A picked color: the closest themes come first. */
  near: string;
  kind: "" | KindId;
  family: string;
  sort: SortId;
};
export const noFilters: Filters = {
  tab: "discover",
  q: "",
  mode: "",
  by: "background",
  color: "",
  near: "",
  kind: "",
  family: "",
  sort: "name",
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
/** The family a built-in theme is a version of, or its own name. */
export const familyOf = (item: Item) =>
  families.find(
    ([, match]) => item.preset && match.test(item.theme.name),
  )?.[0] ?? item.theme.name;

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

function isKind(item: Item, look: Look, kind: KindId) {
  switch (kind) {
    case "classics":
      return !!item.preset && classics.includes(item.theme.name);
    case "themespace":
      return !!item.preset && item.theme.author === "ThemeSpace";
    case "people":
      return !item.preset;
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
/** The themes that match, one card for each family, and how many matched. */
export function find<T extends Item>(
  items: T[],
  filters: Filters,
): { cards: Card<T>[]; count: number } {
  const text = filters.q.trim().toLowerCase(),
    near = isHex(text) ? text : filters.near,
    target = near ? oklab(near) : undefined,
    words = isHex(text) ? "" : text;
  const sizes = new Map<string, number>();
  const matches = items.flatMap((item) => {
    const family = familyOf(item);
    if (item.preset) sizes.set(family, (sizes.get(family) ?? 0) + 1);
    if (filters.family && family !== filters.family) return [];
    const { name, author, description } = item.theme;
    const said = `${name} ${author} ${description}`.toLowerCase();
    const fits = looks(item.theme).filter(
      (look) =>
        (!filters.mode || look.mode === filters.mode) &&
        (!filters.color || nameOf(look, filters.by) === filters.color) &&
        (!filters.kind || isKind(item, look, filters.kind)) &&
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
    if (filters.kind === "classics")
      return (
        classics.indexOf(x.item.theme.name) -
        classics.indexOf(y.item.theme.name)
      );
    if (filters.kind === "people")
      return (y.item.publishedAt ?? "").localeCompare(x.item.publishedAt ?? "");
    return byName(x, y);
  });
  const cards = new Map<string, Card<T>>();
  for (const { item, look, family } of matches) {
    const key = words || filters.family || !item.preset ? item.id : family;
    if (!cards.has(key))
      cards.set(key, {
        item,
        mode: look.mode,
        colors: look.colors,
        family,
        versions: (item.preset && sizes.get(family)) || 1,
      });
  }
  return { cards: [...cards.values()], count: matches.length };
}
/** How many themes each color would find. */
export function colorCounts(items: Item[], by: Filters["by"]) {
  const counts = new Map<ColorId, number>();
  for (const { theme } of items)
    for (const id of new Set(looks(theme).map((look) => nameOf(look, by))))
      counts.set(id, (counts.get(id) ?? 0) + 1);
  return counts;
}

const allowed: { [K in keyof Filters]?: readonly string[] } = {
  tab: ["discover", "all", "mine"],
  mode: ["light", "dark"],
  by: ["background", "accent"],
  color: colors.map((c) => c.id),
  kind: kinds.map((k) => k.id),
  sort: sorts.map((s) => s.value),
  family: families.map(([name]) => name),
};
/** The filters an address names. Anything it gets wrong is left out. */
export function readFilters(search: string): Filters {
  const params = new URLSearchParams(search),
    filters = { ...noFilters };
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
