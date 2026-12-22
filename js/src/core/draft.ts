import { palettesFromImage, type ExtractedColor } from "../../../web/lib/palette-tools";
import {
  hexPattern,
  parseTheme,
  resolveSource,
  type Appearance,
  type BaseRole,
  type Theme,
} from "../../../web/lib/theme";
import { everything, type Catalog } from "./catalog";
import { appearances, choose, freeId, has, keep, type Settings } from "./settings";

/** One of the colours a theme chooses, for an editor to list. */
export type Role = {
  key: BaseRole;
  label: string;
  /** Colours worked out from this one unless a theme sets them itself. */
  follows: readonly string[];
};
const role = (key: BaseRole, label: string, follows: string): Role => ({
  key,
  label,
  follows: follows.split(" "),
});
/** The colours a theme chooses, in the order to show them. */
export const roles: readonly Role[] = [
  role("background", "Background", "elevated border hover selection ansi0"),
  role("surface", "Panels", "input"),
  role("foreground", "Text", "selectionForeground ansi7"),
  role("muted", "Quiet text", "syntaxComment ansi8"),
  role(
    "accent",
    "Accent",
    "accentFill accentForeground focus selection syntaxKeyword syntaxFunction chart1 ansi4 ansi12",
  ),
  role("success", "Success", "accent2 accent2Foreground chart2 ansi2 ansi10"),
  role("warning", "Warning", "accent3 accent3Foreground syntaxString chart3 ansi3 ansi11"),
  role("error", "Error", "chart4 ansi1 ansi9"),
];

/** One of every colour a theme can set, by the name ThemeSpace uses for it. */
export type Shade = { name: string; label: string };
const group = (title: string, ...shades: [name: string, label: string][]) => ({
  title,
  shades: shades.map(([name, label]): Shade => ({ name, label })),
});
/** More than `roles`: also the ones worked out from those unless they're set. */
export const groups: readonly { title: string; shades: readonly Shade[] }[] = [
  group(
    "Foundation",
    ["background", "Background"],
    ["surface", "Panels"],
    ["elevated", "Raised panels"],
    ["input", "Text fields"],
    ["foreground", "Text"],
    ["muted", "Quiet text"],
    ["border", "Borders"],
    ["hover", "Hover"],
  ),
  group(
    "Accents",
    ["accent", "Accent"],
    ["accentFill", "Main buttons"],
    ["accentForeground", "Text on buttons"],
    ["focus", "Focus ring"],
    ["selection", "Selection"],
    ["selectionForeground", "Selected text"],
    ["accent2", "Second accent"],
    ["accent3", "Third accent"],
  ),
  group(
    "Status",
    ["success", "Success"],
    ["warning", "Warning"],
    ["error", "Error"],
    ["info", "Info"],
  ),
  group(
    "Code",
    ["syntaxKeyword", "Keywords"],
    ["syntaxString", "Strings"],
    ["syntaxNumber", "Numbers"],
    ["syntaxFunction", "Functions"],
    ["syntaxType", "Types"],
    ["syntaxComment", "Comments"],
  ),
];

/** A theme being made or edited. Nothing changes until it's saved. */
export type Draft = {
  name: string;
  theme: Theme;
  isEdit: boolean;
  /** Worked-out colours picked by hand, such as `dark focus`, which no longer follow. */
  picked: readonly string[];
};

/** A theme of the person's own, crediting the one it came from. */
const own = (theme: Theme, name: string): Draft => ({
  name,
  theme: {
    ...structuredClone(theme),
    parent: { id: theme.id, name: theme.name, author: theme.author },
    author: "You",
    license: "Unspecified",
    description: "",
  },
  isEdit: false,
  picked: [],
});
/** A new theme that starts with the colours in use. */
export function createDraft(settings: Settings): Draft {
  const { light, dark } = settings;
  const half = has(light, "light") && { light: light.modes.light };
  return own({ ...dark, modes: { ...dark.modes, ...half } }, "My theme");
}
/** A copy of a theme, to change. */
export const copyDraft = (theme: Theme): Draft =>
  own(theme, `${theme.name.slice(0, 75)} copy`);
/** One of the person's own themes, to change. */
export const editDraft = (theme: Theme): Draft => ({
  name: theme.name,
  theme,
  isEdit: true,
  picked: [],
});

/** The app's settings, if this theme were in use. */
export const tryOn = (settings: Settings, draft: Draft, appearance: Appearance): Settings => ({
  ...settings,
  mode: appearance,
  [appearance]: draft.theme,
});

/** Changes a colour, and lets the ones that go with it follow. */
export function setColor(
  draft: Draft,
  { key, follows }: Role,
  appearance: Appearance,
  color: string,
): Draft {
  const palette = draft.theme.modes[appearance];
  if (!palette || !hexPattern.test(color) || palette[key] === color.toLowerCase())
    return draft;
  const overrides = Object.fromEntries(
    Object.entries(palette.overrides).filter(
      ([name]) => !follows.includes(name) || draft.picked.includes(`${appearance} ${name}`),
    ),
  );
  const modes = {
    ...draft.theme.modes,
    [appearance]: { ...palette, [key]: color.toLowerCase(), overrides },
  };
  return { ...draft, theme: { ...draft.theme, modes } };
}

/** Any of the colours in `groups`, as the theme has it before its contrast is applied. */
export const shadeIn = (draft: Draft, { name }: Shade, appearance: Appearance): string =>
  resolveSource(draft.theme, appearance)[name];

/**
 * Changes one of the colours in `groups`. One that's worked out stays as it's picked here
 * when the colour it comes from changes.
 */
export function setShade(
  draft: Draft,
  shade: Shade,
  appearance: Appearance,
  color: string,
): Draft {
  const role = roles.find((r) => r.key === shade.name);
  if (role) return setColor(draft, role, appearance, color);
  const palette = draft.theme.modes[appearance],
    value = color.toLowerCase();
  if (!palette || !hexPattern.test(value) || shadeIn(draft, shade, appearance) === value)
    return draft;
  const overrides = { ...palette.overrides, [shade.name]: value };
  const modes = { ...draft.theme.modes, [appearance]: { ...palette, overrides } };
  return {
    ...draft,
    theme: { ...draft.theme, modes },
    picked: [...draft.picked, `${appearance} ${shade.name}`],
  };
}

/** Takes its colours, light and dark, from the ones `extractColors` found in a picture. */
export function useImage(draft: Draft, colors: ExtractedColor[]): Draft {
  const found = palettesFromImage(colors);
  const modes = Object.fromEntries(appearances.map((a) => [a, found[a]]));
  return { ...draft, theme: { ...draft.theme, modes }, picked: [] };
}

/**
 * Keeps a draft. A new theme is used at once; an edited one changes wherever
 * it's in use, and loses its code, which stands for how it was.
 */
export function saveDraft(
  settings: Settings,
  draft: Draft,
  catalog: Catalog = everything,
): { settings: Settings; theme: Theme } {
  if (!draft.name.trim()) throw new Error("Give the theme a name.");
  // The same rules as any theme file, so it can always be shared.
  const theme = parseTheme({
    ...draft.theme,
    name: draft.name,
    id: draft.isEdit ? draft.theme.id : freeId(settings, draft.name, catalog),
  });
  if (!draft.isEdit)
    return { settings: choose(keep(settings, { theme }, catalog), theme), theme };
  const old = settings.added.find((a) => a.theme.id === theme.id);
  const unchanged = JSON.stringify(old?.theme) === JSON.stringify(theme);
  return { settings: unchanged ? settings : keep(settings, { theme }, catalog), theme };
}
