import { readCode } from "@core/codes";
import type { Theme } from "@core/theme";

/** How many someone can keep in an account. */
export const favoriteLimit = 500;

/**
 * What a favorite is remembered by. A built-in theme has its ID, whatever its
 * page's address, and a person's theme its code, which its versions share. One
 * that's only in this browser has neither.
 */
export function favoriteOf({
  id,
  theme,
  preset,
  code,
}: {
  id: string;
  theme: Theme;
  preset?: boolean;
  code?: string;
}) {
  // Built-in themes' codes are the short ones.
  if (preset || code?.length === 5) return `preset-${theme.id}`;
  return code ?? `own-${id}`;
}
/** Whether an account can keep it: anything but what's only in a browser. */
export const isKept = (favorite: string) =>
  /^preset-[a-z0-9-]{1,100}$/.test(favorite) || readCode(favorite) === favorite;
