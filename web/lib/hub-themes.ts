import {
  luminance,
  parseTheme,
  presets,
  resolve,
  rgb,
  mix,
  type Appearance,
  type Resolved,
  type Theme,
} from "@core/theme";
import own from "./hub.theme.json";

/*
 * The hub's colors and its search, as themespace-app/hub has them in
 * src/window/look.rs, waiting.rs and themes.rs.
 */
export const ownLook = parseTheme(own);

const known = new Map([ownLook, ...presets].map((theme) => [theme.id, theme]));
/** Takes in the rest of the themes, once they're here. */
export const know = (themes: Theme[]) =>
  themes.forEach((theme) => known.set(theme.id, theme));
const published = new Set<string>();
/** Takes in what people published. Each goes by its code, as anyone can use any name. */
export const knowPublished = (themes: { code: string; theme: Theme }[]) => {
  const all = themes.map(({ code, theme }) => ({
    ...theme,
    id: code.toLowerCase(),
  }));
  know(all);
  all.forEach(({ id }) => published.add(id));
  return all;
};
export const isOfficial = ({ id }: Theme) =>
  id !== ownLook.id && !published.has(id);
export const themeOf = (id: string) => known.get(id) ?? ownLook;

export const modes = ["light", "dark"] as const;
export const has = (theme: Theme, mode: Appearance) => !!theme.modes[mode];
/** Which mode it's for, if not both. */
export const only = (theme: Theme): Appearance | undefined =>
  has(theme, "light") && has(theme, "dark")
    ? undefined
    : has(theme, "light")
      ? "light"
      : "dark";
export const nearest = (theme: Theme, mode: Appearance) => only(theme) ?? mode;

const colors = new WeakMap<Theme, Partial<Record<Appearance, Resolved>>>();
export function colorsOf(theme: Theme, wanted: Appearance) {
  const mode = nearest(theme, wanted);
  const kept = colors.get(theme) ?? {};
  colors.set(theme, kept);
  return (kept[mode] ??= resolve(theme, mode));
}

/** Everything the hub is drawn in, from the theme it wears. */
export function lookOf(theme: Theme, wanted: Appearance) {
  const c = colorsOf(theme, wanted);
  const dark = nearest(theme, wanted) === "dark";
  const sunk = (much: number) =>
    mix(c.background, "#000000", dark ? much : much * 0.3);
  const plate = dark
    ? mix(c.background, c.foreground, 0.095)
    : mix(c.background, "#ffffff", 0.85);
  return {
    board: c.background,
    hole: sunk(0.38),
    plate,
    side: sunk(0.5),
    bar: c.surface,
    rail: sunk(0.3),
    ink: c.foreground,
    quiet: c.muted,
    line: mix(plate, c.foreground, 0.35),
    accent: c.accentFill,
    "on-accent": c.accentForeground,
    "accent-side": mix(c.accentFill, "#000000", 0.32),
    join: c.info,
    part: c.error,
    // For the few parts egui draws itself.
    button: mix(c.background, c.foreground, 0.05),
    "button-hover": mix(c.background, c.foreground, 0.1),
    float: c.elevated,
    border: c.border,
  };
}

function hue(color: string): [number, number] {
  const [r, g, b] = rgb(color);
  const most = Math.max(r, g, b),
    range = most - Math.min(r, g, b);
  if (!range) return [0, 0];
  const sixth =
    most === r
      ? (g - b) / range
      : most === g
        ? (b - r) / range + 2
        : (r - g) / range + 4;
  return [(sixth * 60 + 360) % 360, range / 255];
}
/** What people call a color, or nothing if it's nearly gray. */
export function named(color: string) {
  const [h, strength] = hue(color);
  if (strength < 0.22) return;
  if (h < 12 || h >= 345) return ["red"];
  if (h < 42 && luminance(color) < 0.18) return ["brown", "orange"];
  if (h < 42) return ["orange"];
  if (h < 68) return ["yellow", "gold"];
  if (h < 160) return ["green"];
  if (h < 195) return ["teal", "cyan"];
  if (h < 250) return ["blue"];
  if (h < 290) return ["purple", "violet"];
  return ["pink"];
}
const plain = (text: string) =>
  text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase();
/** How well a theme fits a search, less is better. */
export function fits(theme: Theme, asked: string) {
  const query = asked.trim().toLowerCase();
  const text = plain(`${theme.name} ${theme.author}`);
  const matches = (words: string) =>
    plain(words)
      .split(/\s+/)
      .every((word) => text.includes(word));
  if (theme.name.toLowerCase().startsWith(query)) return 0;
  if (matches(query)) return 1;
  for (const [page, how] of [
    [false, 2],
    [true, 3],
  ] as const) {
    const words = modes.flatMap((mode) => {
      const palette = theme.modes[mode];
      if (!palette) return [];
      return page
        ? (named(palette.background) ?? [])
        : (named(palette.accent) ?? ["gray", "grey"]);
    });
    const isColor = (word: string) =>
      word.length > 2 && words.some((color) => color.startsWith(word));
    if (query.split(/\s+/).every((word) => matches(word) || isColor(word)))
      return how;
  }
}
/** How far two themes' colors are from each other. */
export function apart(a: Theme, b: Theme) {
  const far = modes.flatMap((mode) => {
    const p = a.modes[mode],
      q = b.modes[mode];
    if (!p || !q) return [];
    const between = (one: string, two: string, much: number) => {
      const [h, s] = hue(one),
        [i, t] = hue(two),
        turn = Math.abs(h - i);
      return (
        (Math.min(turn, 360 - turn) / 180) * Math.min(s, t) * much +
        Math.abs(s - t)
      );
    };
    return [
      between(p.accent, q.accent, 3) + between(p.background, q.background, 6),
    ];
  });
  return far.length
    ? far.reduce((sum, one) => sum + one, 0) / far.length
    : Infinity;
}
