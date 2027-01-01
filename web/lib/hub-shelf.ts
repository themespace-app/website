import type { Appearance, Theme } from "@core/theme";
import {
  classics,
  collections,
  colorName,
  isIn,
  type ColorId,
} from "./explore";
import { wears, type Hub } from "./hub-demo";
import { fits, has, isOfficial, modes, themeOf } from "./hub-themes";

/*
 * Which themes a list in the hub shows: a port of src/window/filters.rs in
 * themespace-app/hub, with the same words.
 */
export const tabs = [
  "All",
  "Favorites",
  "Mine",
  "In use",
  "Official",
  "Community",
  "Collections",
] as const;
export type Tab = (typeof tabs)[number];
export type Side = Appearance | undefined;
export type Filters = {
  query: string;
  tab: Tab;
  /** The open collection. Without one, that tab lists them all. */
  collection?: string;
  color?: ColorId;
  /** The favorites as the tab was opened, so one that loses its star stays. */
  starred: string[];
};
export const noFilters: Filters = { query: "", tab: "All", starred: [] };

export const isTyping = ({ query }: Filters) => !!query.trim();
export const isListing = ({ tab, collection }: Filters) =>
  tab === "Collections" && !collection;
/** A search or a color is for themes, not for the names of collections. */
export const widened = (filters: Filters): Filters =>
  isListing(filters) && (isTyping(filters) || filters.color)
    ? { ...filters, tab: "All" }
    : filters;

/** Every theme there is, once, with any other that's worn or starred. */
export function every(hub: Hub, themes: Theme[]) {
  const kept = [
    ...hub.favorites.map((id) => ({ light: id, dark: id })),
    ...hub.pieces.flatMap((piece) => wears(hub, piece) ?? []),
    ...hub.pieces.flatMap((piece) => piece.wears ?? []),
  ].flatMap(({ light, dark }) => [light, dark]);
  const known = new Set(themes.map(({ id }) => id));
  return [
    ...themes,
    ...[...new Set(kept)].filter((id) => !known.has(id)).map(themeOf),
  ];
}

const inside = (collection: string, theme: Theme) =>
  isIn(collection, { id: theme.id, theme, preset: true });
/**
 * The themes of a tab that fit the rest. A search puts the best first, and a
 * collection has its own order. Nobody has made any here, so Mine is empty.
 * For Community, `all` is what people published.
 */
export function filtered(
  all: Theme[],
  filters: Filters,
  side: Side,
  isWorn: (theme: Theme) => boolean,
) {
  const { tab, collection, color, query, starred } = filters;
  const found = all.filter((theme) => {
    if (tab === "Mine") return false;
    if (tab === "Official" && !isOfficial(theme)) return false;
    if (tab === "Favorites" && !starred.includes(theme.id)) return false;
    if (tab === "In use" && !isWorn(theme)) return false;
    if (tab === "Collections" && collection && !inside(collection, theme))
      return false;
    return (side ? [side] : modes).some(
      (mode) =>
        has(theme, mode) &&
        (!color || colorName(theme.modes[mode]!.background, 0.012) === color),
    );
  });
  if (isTyping(filters))
    return found
      .map((theme) => ({ theme, how: fits(theme, query) }))
      .filter(({ how }) => how !== undefined)
      .toSorted((a, b) => a.how! - b.how!)
      .map(({ theme }) => theme);
  if (tab === "Collections" && collection === "Classics")
    return found.toSorted(
      (a, b) => classics.indexOf(a.name) - classics.indexOf(b.name),
    );
  return found;
}
/** The collections with anything in them that fits. */
export const filled = (all: Theme[], filters: Filters, side: Side) =>
  collections
    .map((name) => ({
      name,
      themes: filtered(
        all,
        { ...filters, tab: "Collections", collection: name },
        side,
        () => false,
      ),
    }))
    .filter(({ themes }) => themes.length);

/** Why a list is empty. */
export function nothing(filters: Filters, side: Side) {
  const { tab, color, starred } = filters;
  const words = filters.query.trim();
  if (tab === "Community" && !color && !side)
    return words
      ? `Nobody has published a theme called "${words}".`
      : "Nobody has published a theme yet.";
  if (words) return `No theme matches "${words}". Try a color, like blue.`;
  if (color) return "None in that color here.";
  if (tab === "Favorites" && !starred.length)
    return "Star a theme, and it's here next time.";
  if (side) return `No ${side} ones here.`;
  if (tab === "Mine") return "Themes you make or add appear here.";
  if (tab === "In use") return "No app is wearing a theme yet.";
  return "None in that color here.";
}
/** What people published, as far as it's here. */
export type Community = { themes: Theme[]; says?: string; isStuck?: boolean };
/** Why a list is empty, also when that isn't up to the filters. */
export const emptyIn = (community: Community, filters: Filters, side: Side) =>
  (filters.tab === "Community" && community.says) || nothing(filters, side);
export const starName = (theme: Theme, on: boolean) =>
  on ? `Take ${theme.name} out of favorites` : `Add ${theme.name} to favorites`;
