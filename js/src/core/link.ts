import { readCode } from "../../../web/lib/codes";
import { decodeThemeShare, encodeThemeShare } from "../../../web/lib/color-tools";
import type { Theme } from "../../../web/lib/theme";
import { entries, shippedCode } from "./catalog";
import type { Added } from "./settings";

/** What someone pasted to bring in a theme. */
export type Pasted =
  /** The theme itself, as JSON or in a link that carries it. */
  | { theme: Theme }
  /** Several themes, as in a file from `exportThemes` or `themespace catalog`. */
  | { themes: Added[] }
  /** A theme code, or a link with one. */
  | { code: string }
  /** The ID in a link to one version of a published theme. */
  | { published: string };

/**
 * Reads a code, a theme's JSON or a ThemeSpace link. It never asks the network, and an
 * app should ask its own server, not the link's.
 */
export function readPasted(entered: string): Pasted {
  const text = entered.replace(/^\ufeff/, "").trim();
  if (/^[[{]/.test(text)) {
    let value: unknown;
    try {
      value = JSON.parse(text);
    } catch {
      throw new Error("That JSON is incomplete or has a mistake in it.");
    }
    const many =
      Array.isArray(value) || Array.isArray((value as { themes?: unknown }).themes);
    return many ? { themes: entries(value) } : { theme: entries(value)[0].theme };
  }
  const shared = text.split("#share=")[1];
  if (shared !== undefined)
    try {
      return { theme: decodeThemeShare(shared) };
    } catch {
      throw new Error("This link is incomplete. Copy all of it.");
    }
  const id = text.match(/\/themes\/([^/?#]+)/)?.[1] ?? "";
  if (/^[0-9a-f-]{36}$/i.test(id)) return { published: id };
  const last = /:\/\//.test(text)
    ? text.replace(/[?#].*$/, "").replace(/\/+$/, "").replace(/^.*\//, "")
    : text;
  const code = shippedCode(id.replace(/^preset-/, "")) ?? readCode(id) ?? readCode(last);
  if (code) return { code };
  throw new Error(
    "That isn't a theme code, link or JSON. Codes are 5 or 8 letters without vowels, like SHJLK or KQMX-HTZR.",
  );
}

/** The page of a theme on ThemeSpace. */
export const themeLink = (server: string, code: string) =>
  `${server.replace(/\/+$/, "")}/themes/${code}`;

/**
 * Opens the website's Studio with this theme, to save or publish there. The theme is
 * after the `#`, which browsers keep to themselves.
 */
export const uploadLink = (server: string, theme: Theme) =>
  `${server.replace(/\/+$/, "")}/#share=${encodeThemeShare(theme)}`;
