import { generateTarget } from "./exporters";
import {
  mix,
  parseTheme,
  presets,
  readableOn,
  resolve,
  rgb,
  slugify,
  type Appearance,
  type Theme,
} from "./theme.js";

/**
 * The files `themespace` puts in apps, with a place for every color, so the
 * exporters here stay the only ones that say what's in them. Each is made from
 * a theme whose colors are all different, which then tell their places.
 *
 * A place is `{{dark.accent}}`, with how it's written after a `|`: `bare` has no
 * `#`, `csv` and `words` are three numbers, `on` is black or white, whichever is
 * readable on it. `{{dark.a+dark.b*0.16}}` is a mix.
 */
export const templateTargets = [
  "alacritty",
  "betterdiscord",
  "btop",
  "foot",
  "gitcomet",
  "gtk",
  "helix",
  "jetbrains",
  "kitty",
  "konsole",
  "lazygit",
  "neovim",
  "obsidian",
  "rofi",
  "smartgit",
  "sublime",
  "waybar",
  "zellij",
] as const;

const name = `Qz"&'<name`;
const author = `Qz"&'<author`;
const description = `Qz"&'<about`;
const base = [
  "background",
  "surface",
  "accent",
  "foreground",
  "muted",
  "success",
  "warning",
  "error",
];
const weights = [0.1, 0.14, 0.15, 0.16, 0.18, 0.2, 0.25, 0.3, 0.45];

/** Dark, unless it's in `light`, so what's readable on it says which it is. */
function sentinel(modes: Appearance[], light: string[] = []): Theme {
  const theme = structuredClone(presets[0]);
  Object.assign(theme, { name, author, description, fonts: {} });
  Object.assign(theme.style, { contrast: 100, radius: 11.5 });
  let next = 0;
  const all = Object.keys(resolve(theme, theme.defaultAppearance));
  const color = (role: string) => {
    next += 1;
    const high = light.includes(role) ? 0xa1 : 0x11;
    const part = (n: number) =>
      (high + (n % 83)).toString(16).padStart(2, "0");
    // Other steps, so two mixes that are alike in one theme aren't in the next.
    const [r, g, b] = light.length ? [29, 61, 43] : [37, 53, 19];
    return `#${part(next * r)}${part(next * g + 3)}${part(Math.floor(next / 83) + next * b)}`;
  };
  const palette = () => {
    const own = Object.fromEntries(base.map((role) => [role, color(role)]));
    const rest = all.filter((role) => !base.includes(role));
    return {
      ...own,
      overrides: Object.fromEntries(rest.map((role) => [role, color(role)])),
    };
  };
  theme.modes = Object.fromEntries(
    modes.map((mode) => [mode, palette()]),
  ) as Theme["modes"];
  theme.defaultAppearance = modes[modes.length - 1];
  return parseTheme(theme);
}

function roles(theme: Theme) {
  const found = new Map<string, string>();
  for (const mode of Object.keys(theme.modes) as Appearance[])
    for (const [role, color] of Object.entries(resolve(theme, mode))) {
      if (found.has(color)) throw new Error(`${role} isn't a color of its own`);
      found.set(color, `${mode}.${role}`);
    }
  return found;
}

/** The mix that gives this color, and that one with the other theme's colors. */
function mixed(
  [color, again]: [string, string],
  known: Map<string, string>,
  other: Map<string, string>,
) {
  const colors = new Map([...other].map(([color, role]) => [role, color]));
  const found = [];
  for (const [a, first] of known)
    for (const [b, second] of known)
      for (const weight of weights)
        if (
          a !== b &&
          first.split(".")[0] === second.split(".")[0] &&
          mix(a, b, weight) === color &&
          mix(colors.get(first)!, colors.get(second)!, weight) === again
        )
          found.push(`${first}+${second}*${weight}`);
  if (found.length !== 1)
    throw new Error(`${color} is ${found.length} mixes: ${found.slice(0, 3)}`);
  return found[0];
}

function template(target: string, modes: Appearance[]) {
  const theme = sentinel(modes);
  const known = roles(theme);
  const plain = new Set([readableOn("#000000"), readableOn("#ffffff")]);
  const files = (of: Theme) =>
    generateTarget(of, target).filter((f) => f.path !== "README.md");
  const hex = /#[0-9a-f]{6}/gi;
  /** Those the exporter always writes, whatever the theme. */
  // Far from what they're mixed with, so how much of each is clear.
  const second = sentinel(modes, [...base.slice(2), "info", "accentFill"]);
  const others = roles(second);
  const again = files(second).map(
    (file) => file.content.match(hex) ?? [],
  );
  /** Which color each black or white one is readable on. */
  const readable = new Map<string, string>();
  for (const role of ["error", "success", "warning"]) {
    const other = files(sentinel(modes, [role]));
    files(theme).forEach((file, i) => {
      const found = other[i].content.match(hex) ?? [];
      (file.content.match(hex) ?? []).forEach((color, n) => {
        if (plain.has(color.toLowerCase()) && found[n] !== color)
          readable.set(`${i} ${n}`, role);
      });
    });
  }
  const words = (text: string) => {
    const escaped = (value: string): [string, string][] => [
      [JSON.stringify(value).slice(1, -1), "json"],
      [value.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;"), "xml"],
      [value.replaceAll("&", "&amp;").replaceAll("<", "&lt;"), "text"],
      [value, ""],
    ];
    for (const [value, place] of [
      [name, "name"],
      [author, "author"],
      [description, "description"],
    ])
      for (const [written, how] of escaped(value))
        text = text.replaceAll(written, `{{${place}${how && "|" + how}}}`);
    return text
      .replaceAll(slugify(name), "{{slug}}")
      .replaceAll(slugify(name).replaceAll("-", "_"), "{{slug|under}}")
      .replace(/"(panel|window)": 11\.5/g, '"$1": {{radius|0-18}}')
      .replace(/"popover": 11\.5/g, '"popover": {{radius|0-16}}')
      .replace(/"(row|control)": 8\.0\d+/g, '"$1": {{radius*0.7|4-12}}')
      .replaceAll("11.5px", "{{radius}}px")
      .replaceAll(`${11.5 * 0.6}px`, "{{radius*0.6}}px")
      .replaceAll(`${11.5 * 1.4}px`, "{{radius*1.4}}px");
  };
  return files(theme).map((file, i) => {
    let n = -1;
    let mode: string = modes[0];
    let text = file.content.replace(hex, (color) => {
      n += 1;
      const role = known.get(color.toLowerCase());
      if (role) {
        mode = role.split(".")[0];
        return `{{${role}}}`;
      }
      const on = readable.get(`${i} ${n}`);
      if (on) return `{{${mode}.${on}|on}}`;
      if (again[i][n] === color) return color;
      const pair: [string, string] = [color.toLowerCase(), again[i][n]];
      return `{{${mixed(pair, known, others)}}}`;
    });
    for (const [color, role] of known) {
      const numbers = rgb(color);
      text = text
        .replace(new RegExp(`(?<![\\d,])${numbers.join(",")}(?![\\d,])`, "g"), `{{${role}|csv}}`)
        .replace(new RegExp(`(?<![\\d ])${numbers.join(" ")}(?!\\d)`, "g"), `{{${role}|words}}`)
        .replace(new RegExp(`(?<= )${numbers.join(" ")}(?!\\d)`, "g"), `{{${role}|words}}`)
        .replace(new RegExp(`(?<![0-9a-f{])${color.slice(1)}(?![0-9a-f])`, "gi"), `{{${role}|bare}}`);
    }
    // Mixes that are written without a `#`.
    const bare = /(?<=value=")[0-9a-f]{6}(?=")/g;
    const those = files(second)[i].content.match(bare) ?? [];
    const all: string[] = file.content.match(bare) ?? [];
    text = text.replace(bare, (color) => {
      const pair: [string, string] = [color, those[all.indexOf(color)]].map(
        (color) => `#${color}`,
      ) as [string, string];
      return `{{${mixed(pair, known, others)}|bare}}`;
    });
    return [words(file.path), words(text)];
  });
}

/** By app, then by which appearances it's for. */
export function appTemplates() {
  return Object.fromEntries(
    templateTargets.map((target) => [
      target,
      {
        system: template(target, ["light", "dark"]),
        light: template(target, ["light"]),
        dark: template(target, ["dark"]),
      },
    ]),
  );
}
