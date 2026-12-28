import {
  parseTheme,
  presets,
  resolve,
  type Appearance,
  type Theme,
} from "@core/theme";

import {
  defaultFontChoice,
  parseFontChoice,
  resolveFonts,
  type FontChoice,
} from "@core/fonts";

export const SETTINGS_KEY = "themespace:settings:v1";
export const GUEST_DRAFT_KEY = "themespace:guest-draft";
export type Preferences = {
  version: 1;
  appearance: "system" | Appearance;
  themeId: string;
  customTheme?: Theme;
  draftTheme?: Theme;
  /** Tracked apart from the theme: changing one never changes the other. */
  fonts: FontChoice;
  density: "comfortable" | "compact";
  motion: "system" | "reduced";
  rememberDraft: boolean;
  exportFormat: "bundle" | "repository";
};
export const defaultPreferences: Preferences = {
  version: 1,
  appearance: "system",
  themeId: "default",
  fonts: defaultFontChoice,
  density: "comfortable",
  motion: "system",
  rememberDraft: true,
  exportFormat: "bundle",
};
export function parsePreferences(raw: unknown): Preferences {
  if (!raw || typeof raw !== "object" || Array.isArray(raw))
    return { ...defaultPreferences };
  const p = raw as Record<string, unknown>;
  if (p.version !== 1) return { ...defaultPreferences };
  let customTheme: Theme | undefined, draftTheme: Theme | undefined;
  try {
    if (p.draftTheme) draftTheme = parseTheme(p.draftTheme);
  } catch {}
  try {
    if (p.customTheme) customTheme = parseTheme(p.customTheme);
  } catch {}
  return {
    version: 1,
    appearance:
      p.appearance === "light" || p.appearance === "dark"
        ? p.appearance
        : "system",
    themeId:
      p.themeId === "draft"
        ? "draft"
        : p.themeId === "custom" && customTheme
          ? "custom"
          : presets.some((t) => t.id === p.themeId)
            ? String(p.themeId)
            : "default",
    ...(customTheme ? { customTheme } : {}),
    ...(draftTheme ? { draftTheme } : {}),
    fonts: parseFontChoice(p.fonts),
    density: p.density === "compact" ? "compact" : "comfortable",
    motion: p.motion === "reduced" ? "reduced" : "system",
    rememberDraft: p.rememberDraft !== false,
    exportFormat: p.exportFormat === "repository" ? "repository" : "bundle",
  };
}
export function readPreferences(
  storage: Pick<Storage, "getItem">,
): Preferences {
  try {
    return parsePreferences(
      JSON.parse(storage.getItem(SETTINGS_KEY) || "null"),
    );
  } catch {
    return { ...defaultPreferences };
  }
}
/** A family as CSS. Faces are declared in core/typefaces.css and load on first use. */
export const fontVariable = (name: string) =>
  name === "Geist"
    ? `var(--font-geist-sans),"Geist"`
    : name === "Geist Mono"
      ? `var(--font-geist-mono),"Geist Mono"`
      : /^(system-ui|ui-)/.test(name)
        ? name
        : `"${name}"`;
export function draftSnapshot(theme: Theme): Theme {
  return parseTheme({
    ...theme,
    name: theme.name.trim() || "My theme",
    author: theme.author.trim() || "You",
  });
}
export function appliedSiteTheme(settings: Preferences) {
  return settings.themeId === "draft"
    ? settings.draftTheme || presets[0]
    : settings.themeId === "custom"
      ? settings.customTheme
      : presets.find((t) => t.id === settings.themeId);
}
export function siteAppearance(settings: Preferences, system: Appearance) {
  const chosen =
    settings.appearance === "system" ? system : settings.appearance;
  const theme = appliedSiteTheme(settings);
  return theme && !theme.modes[chosen] ? theme.defaultAppearance : chosen;
}
const codeParts = [
  "Keyword",
  "String",
  "Number",
  "Function",
  "Type",
  "Comment",
];
/** The site's own look: the hub's grays and violet. `globals.css` has them too, for the first paint. */
const siteColors = {
  dark: {
    bg: "#16161b",
    panel: "#1d1d24",
    soft: "#2a2a33",
    board: "#101014",
    fg: "#f1f1f5",
    muted: "#a9a9b8",
    border: "#30303b",
    primary: "#a9a5ee",
    primaryFg: "#1c1a33",
    input: "#131318",
    code: ["#a9a5ee", "#e3a5c5", "#f0a58f", "#7cc4f5", "#8fd0cf", "#8b8b9a"],
  },
  light: {
    bg: "#f5f5f8",
    panel: "#ffffff",
    soft: "#ececf1",
    board: "#e8e8ee",
    fg: "#262735",
    muted: "#61626f",
    border: "#dcdce4",
    primary: "#6d69b8",
    primaryFg: "#ffffff",
    input: "#fbfbfd",
    code: ["#6d69b8", "#a8437a", "#b0532f", "#1f6cad", "#22757a", "#7a7b88"],
  },
};
/** Both halves of it, to show beside the themes. */
export const siteHalves = [siteColors.light, siteColors.dark].map((c) => ({
  background: c.panel,
  foreground: c.fg,
  muted: c.muted,
  accentFill: c.primary,
}));
export function siteVariables(
  settings: Preferences,
  system: Appearance,
): Record<string, string> {
  const appearance = siteAppearance(settings, system),
    theme = appliedSiteTheme(settings);
  const defaults = siteColors[appearance];
  const fonts = resolveFonts(settings.fonts, theme);
  const sans = (name?: string) =>
    `${fontVariable(name ?? "Geist")},system-ui,sans-serif`;
  const c = theme ? resolve(theme, appearance) : undefined;
  return {
    "--app-bg": c?.background || defaults.bg,
    "--app-panel": c?.surface || defaults.panel,
    "--app-soft": c?.elevated || defaults.soft,
    "--app-board": c?.input || defaults.board,
    "--app-fg": c?.foreground || defaults.fg,
    "--app-muted": c?.muted || defaults.muted,
    "--app-border": c?.border || defaults.border,
    "--app-primary": c?.accent || defaults.primary,
    "--app-primary-fill": c?.accentFill || defaults.primary,
    "--app-primary-fg": c?.accentForeground || defaults.primaryFg,
    "--app-input": c?.input || defaults.input,
    "--app-hover": c?.hover || defaults.soft,
    "--app-success":
      c?.success || (appearance === "dark" ? "#8ebda2" : "#4c775e"),
    "--app-warning":
      c?.warning || (appearance === "dark" ? "#d8bb86" : "#8e682e"),
    "--app-error": c?.error || (appearance === "dark" ? "#de939e" : "#b14e60"),
    ...Object.fromEntries(
      codeParts.map((part, i) => [
        `--code-${part.toLowerCase()}`,
        c?.[`syntax${part}`] || defaults.code[i],
      ]),
    ),
    "--app-overlay": "rgb(7 8 17 / 0.65)",
    "--app-contrast": c?.accentFill || defaults.primary,
    "--app-contrast-fg": c?.accentForeground || defaults.primaryFg,
    "--app-radius": `${theme?.style.radius ?? 9}px`,
    "--app-type-scale": String((theme?.style.size ?? 14) / 14),
    "--app-space-scale": String((theme?.style.spacing ?? 4) / 4),
    "--app-shadow": theme
      ? `0 6px 24px rgb(0 0 0 / ${theme.style.shadow})`
      : "none",
    "--app-sans": sans(fonts.body),
    "--app-heading": sans(fonts.heading ?? fonts.body),
    "--app-ui": sans(fonts.ui ?? fonts.body),
    "--app-mono": `${fontVariable(fonts.mono ?? "Geist Mono")},ui-monospace,monospace`,
    "--app-motion":
      settings.motion === "reduced" ? "0ms" : `${theme?.style.motion ?? 150}ms`,
  };
}
// Base appearance is applied before hydration, in a function so its names stay out of other scripts. Stored palette values are applied by the provider.
export const appearanceBootstrap = `(()=>{try{var p=JSON.parse(localStorage.getItem('${SETTINGS_KEY}')||'{}');var a=p.version===1&&['light','dark'].includes(p.appearance)?p.appearance:matchMedia('(prefers-color-scheme: dark)').matches?'dark':'light';document.documentElement.dataset.siteMode=a}catch{}})()`;

export function createPreferenceStore(
  storage: () => Pick<Storage, "getItem" | "setItem">,
) {
  let raw: string | null | undefined,
    cached: Preferences = { ...defaultPreferences },
    volatile = false;
  return {
    getSnapshot(): Preferences {
      if (volatile) return cached;
      try {
        const next = storage().getItem(SETTINGS_KEY);
        if (next !== raw) {
          raw = next;
          try {
            cached = parsePreferences(JSON.parse(next || "null"));
          } catch {
            cached = { ...defaultPreferences };
          }
        }
      } catch {
        /* Keep a stable in-memory snapshot when reads are unavailable. */
      }
      return cached;
    },
    save(next: Preferences): boolean {
      cached = parsePreferences(next);
      const value = JSON.stringify(cached);
      try {
        storage().setItem(SETTINGS_KEY, value);
        raw = value;
        volatile = false;
        return true;
      } catch {
        volatile = true;
        return false;
      }
    },
    refresh() {
      volatile = false;
      raw = undefined;
    },
  };
}
