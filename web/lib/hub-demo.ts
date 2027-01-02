import type { Appearance } from "@core/theme";
import { findApp } from "./apps";
import { inOrder, settle, rows, wide, type Places } from "./hub-places";
import { noFilters, type Filters, type Side } from "./hub-shelf";
import { only, ownLook, themeOf } from "./hub-themes";

/*
 * What the hub on the website does, without its looks: a port of window.rs,
 * waiting.rs, looks.rs and history.rs in themespace-app/hub, with the same
 * words. Nothing here reaches a real app.
 */
export type Pair = Record<Appearance, string>;
/** A group, or an app on its own, which has the app's ID. */
export type Piece = {
  id: string;
  name: string;
  apps: string[];
  wears?: Pair;
};
type Waiting = Record<string, Pair>;
export type Look = { name: string; pieces: Piece[] };
export type Entry = {
  id: number;
  at: number;
  /** Where it was picked, if that's inside an app. */
  inside?: boolean;
  /** What it was, when that isn't plain from what changed. */
  lead?: string;
  said: string;
  /** The whole Board, before it. */
  before: Piece[];
  /** What it changed and what that became, if it was undone by itself. */
  off?: [Piece[], Piece[]];
};
type Step = { rows: number } | { flip: number } | undefined;
type Before = {
  pieces: Piece[];
  places: Places;
  looks: Look[];
  dropped: Waiting;
  step: Step;
};
type History = {
  /** The newest first. */
  entries: Entry[];
  /** How many of the newest are undone. */
  undone: number;
  /** The Board after the newest, while that's undone. */
  newest?: Piece[];
};
export type Page =
  "board" | "themes" | "apps" | "looks" | "history" | "settings" | "account";
type Library = Filters & {
  /** Whether clicking a theme sets it for a group. */
  setting: boolean;
  whose?: string;
  allWorn: boolean;
  /** What was worn when the page opened, so cards stay put while someone clicks. */
  order: { first: string[]; apps: Record<string, number> };
  open?: string;
  code: boolean;
};
export type Hub = {
  pieces: Piece[];
  places: Places;
  /** How wide the Board is, in pegs. */
  columns: number;
  /** Themes that show but aren't saved. */
  waiting: Waiting;
  /** What waited before each step. */
  steps: Waiting[];
  /** Only the hub wears it. */
  preview?: string;
  looks: Look[];
  undo: Before[];
  past: History;
  /** The app History is only about. */
  pastOf?: string;
  toast?: { text: string; undo: boolean; id: number };
  copied?: Pair;
  /** The group whose name is being typed. */
  naming?: string;
  mode: Appearance | "system";
  /** The apps that are always light or always dark. */
  modes: Record<string, Appearance>;
  page: Page;
  library: Library;
  /** The themes with a star, in the order they got it. */
  favorites: string[];
  /** Leaves out what's only for the other one, in every list. */
  side: Side;
  /** The app whose details are open, and the one to find on the Board. */
  opened?: string;
  finding?: string;
  next: number;
};

export type Act =
  | { do: "group"; app: string; with: string }
  | { do: "out"; app: string; at?: [number, number] }
  | { do: "split"; id: string }
  | { do: "name"; id: string; name: string }
  | { do: "naming"; id?: string }
  | { do: "move"; id: string; at: [number, number] }
  | { do: "tidy" }
  | { do: "undo" }
  | { do: "redo" }
  | { do: "own look" }
  | { do: "put on"; id: string; theme: string; mode?: Appearance }
  | { do: "accept"; ids: string[]; mode?: Appearance }
  | { do: "reject"; ids: string[]; mode?: Appearance }
  | { do: "preview"; theme?: string }
  | { do: "add"; app: string }
  | { do: "remove"; app: string }
  | { do: "own"; app: string }
  /** Someone picked it in ThemeSpace's plugin inside an app. */
  | { do: "inside"; app: string; theme: string }
  | { do: "show"; app: string }
  | { do: "set for"; id: string }
  | { do: "say"; text: string }
  | { do: "quiet"; id: number }
  | { do: "copy theme"; id: string }
  | { do: "paste"; id: string }
  | { do: "history"; app: string }
  | { do: "save look" }
  | { do: "put on look"; i: number }
  | { do: "name look"; i: number; name: string }
  | { do: "delete look"; i: number }
  | { do: "flip"; i: number }
  | { do: "undo to"; i: number }
  | { do: "redo to"; i: number }
  | { do: "page"; page: Page }
  | { do: "library"; set: Partial<Library> }
  | { do: "star"; theme: string }
  | { do: "side"; side: Side }
  | { do: "open details"; app?: string }
  | { do: "mode"; mode: Hub["mode"] }
  /** Without a mode, the app goes with the computer again. */
  | { do: "shows"; app: string; mode?: Appearance }
  | { do: "columns"; columns: number };

/** The apps on the desktop. */
export const desktopApps = ["neovim", "obsidian", "ghostty", "vesktop", "btop"];
/** What the hub finds besides those, where it changes them, and what it says. */
const extension =
  "Installs the ThemeSpace extension, whose panel changes the whole group.";
const darkOnly =
  "It can't tell light from dark, so it always wears the dark one.";
export const inFiles: Record<
  string,
  {
    file: string;
    notes: string[];
    installs?: boolean;
    starts?: boolean;
    restarts?: boolean;
    /** It only shows a theme the next time it runs. */
    fresh?: boolean;
  }
> = {
  ghostty: {
    file: "~/.config/ghostty/config.ghostty",
    notes: [],
    starts: true,
  },
  neovim: {
    file: "~/.config/nvim/init.lua",
    notes: ["Adds :ThemeSpace, which changes the whole group."],
  },
  obsidian: {
    file: "~/Notes/.obsidian/appearance.json",
    notes: [
      "In every vault.",
      "Adds ThemeSpace to its side bar, which changes the whole group, once you turn on community plugins there.",
    ],
    starts: true,
  },
  vesktop: {
    file: "~/.config/vesktop/settings/settings.json",
    notes: ["Its first theme shows once it's restarted."],
    starts: true,
    restarts: true,
  },
  btop: { file: "~/.config/btop/btop.conf", notes: [darkOnly] },
  vscode: {
    file: "~/.config/Code/User/settings.json",
    notes: [extension],
    installs: true,
    starts: true,
  },
  zed: { file: "~/.config/zed/settings.json", notes: [], starts: true },
  bat: {
    file: "~/.config/bat/config",
    notes: ["Shows the next time it runs."],
    fresh: true,
  },
  tmux: {
    file: "~/.config/tmux/tmux.conf",
    notes: [
      darkOnly,
      "Adds the command themespace, which changes the whole group.",
    ],
  },
  cursor: {
    file: "~/.config/Cursor/User/settings.json",
    notes: [extension],
    installs: true,
    starts: true,
  },
  kitty: {
    file: "~/.config/kitty/dark-theme.auto.conf",
    notes: [
      "Its own colors come back in new windows, later.",
      "Adds ThemeSpace on Ctrl Shift P then T, which changes the whole group.",
    ],
    starts: true,
  },
  helix: { file: "~/.config/helix/config.toml", notes: [darkOnly] },
};
/** In the order the hub finds them. */
const finds = [
  "ghostty",
  "vscode",
  "zed",
  "bat",
  "tmux",
  "cursor",
  "kitty",
  "neovim",
  "helix",
  "btop",
  "obsidian",
  "vesktop",
];
export const foundApps = (hub: Hub) =>
  finds.filter((app) => !pieceOf(hub.pieces, app));

const both = (theme: string): Pair => ({ light: theme, dark: theme });
const alone = (app: string, theme: string): Piece => ({
  id: app,
  name: "",
  apps: [app],
  wears: both(theme),
});
/** The hub has shorter names for some. */
const names: Record<string, string> = { hub: "Hub", bat: "bat" };
export const nameOf = (app: string) => names[app] ?? findApp(app)?.name ?? app;
const byName = (apps: string[]) =>
  apps.toSorted((a, b) =>
    nameOf(a).toLowerCase() < nameOf(b).toLowerCase() ? -1 : 1,
  );
const listed = (names: string[]) =>
  names.length < 3
    ? names.join(" and ")
    : `${names[0]}, ${names[1]} and ${names.length - 2} more`;

export const pieceOf = (pieces: Piece[], app: string) =>
  pieces.find((piece) => piece.apps.includes(app));
export const isGroup = (piece: Piece) => piece.apps.length > 1;
export const title = (piece: Piece) =>
  piece.name || listed(piece.apps.map(nameOf));
/** Whether its title is a name, not a list of apps. */
export const isOne = (piece: Piece) => !isGroup(piece) || !!piece.name;
export const pairName = (pair?: Pair) => {
  if (!pair) return "Own theme";
  const [light, dark] = [themeOf(pair.light).name, themeOf(pair.dark).name];
  return light === dark ? light : `${light} / ${dark}`;
};
const samePair = (a?: Pair, b?: Pair) =>
  a?.light === b?.light && a?.dark === b?.dark;
export const itemsOf = (pieces: Piece[]) =>
  pieces
    .toSorted(
      (a, b) =>
        Number(isGroup(b)) - Number(isGroup(a)) ||
        (title(a).toLowerCase() < title(b).toLowerCase() ? -1 : 1),
    )
    .map((piece) => ({ id: piece.id, apps: piece.apps.length }));
/** Every piece, as they are on the Board from the top. */
export const piecesInOrder = (hub: Hub) =>
  inOrder(itemsOf(hub.pieces), hub.places).map(({ id }) =>
    hub.pieces.find((piece) => piece.id === id)!,
  );
/** What it wears now, saved or not. */
export const wears = (hub: Hub, piece: Piece) =>
  hub.waiting[piece.id] ?? piece.wears;
/** What's saved for an app. */
export const wornBy = (hub: Hub, app: string) =>
  pieceOf(hub.pieces, app)?.wears;
/**
 * Whether an app shows what waits, with the rest of its group. One in its own
 * theme waits too, and so does one that nobody would see it in until later.
 */
const canTry = (piece: Piece, app: string) =>
  app === "hub" || (!!piece.wears && !inFiles[app]?.fresh);
/** What a window on the desktop wears, saved or not. */
export function shownOn(hub: Hub, app: string) {
  const piece = pieceOf(hub.pieces, app);
  return piece && (canTry(piece, app) ? wears(hub, piece) : piece.wears);
}
/** What the hub's own window wears. */
export function outfit(hub: Hub) {
  const itself = pieceOf(hub.pieces, "hub")!;
  const pair = hub.preview
    ? both(hub.preview)
    : (wears(hub, itself) ?? both(ownLook.id));
  const stuck = hub.preview ? only(themeOf(hub.preview)) : undefined;
  return { pair, mode: stuck ?? hub.mode, stuck };
}
/** Apps that only change once a theme is accepted. */
export const later = (piece: Piece) =>
  piece.apps.filter((app) => !canTry(piece, app)).map(nameOf);
/** The modes something would change in. Half of an app's own theme isn't known. */
export function changing(hub: Hub, piece: Piece): (Appearance | undefined)[] {
  const now = hub.waiting[piece.id],
    was = piece.wears;
  if (!now) return [];
  if (!was) return [undefined];
  return (["light", "dark"] as const).filter((mode) => was[mode] !== now[mode]);
}

const drop = <T>(from: Record<string, T>, ids: string[]) =>
  Object.fromEntries(
    Object.entries(from).filter(([id]) => !ids.includes(id)),
  ) as Record<string, T>;
const within = (mode?: Appearance) => (mode ? ` in ${mode} mode` : "");
/** The first pair, with the second's theme in one mode, or all of the second. */
const mixed = (pair: Pair, other: Pair, mode?: Appearance): Pair =>
  mode ? { ...pair, [mode]: other[mode] } : other;

/* The history */
const without = (pieces: Piece[], others: Piece[]) =>
  pieces.filter(
    (piece) =>
      !others.some(
        (other) =>
          piece.name === other.name &&
          piece.apps.join() === other.apps.join() &&
          samePair(piece.wears, other.wears),
      ),
  );
/** A Board with some pieces in place of others, if those are on it. */
function swapped(board: Piece[], from: Piece[], to: Piece[]) {
  const rest = without(board, from);
  if (
    without(from, board).length ||
    to.some((piece) => piece.apps.some((app) => pieceOf(rest, app)))
  )
    return;
  return [...rest, ...to];
}
/** The Board after an entry, or at the start. */
export const after = (hub: Hub, i: number) =>
  i > 0
    ? hub.past.entries[i - 1].before
    : hub.past.undone
      ? hub.past.newest!
      : hub.pieces;
export function changed(hub: Hub, i: number): [Piece[], Piece[]] {
  const entry = hub.past.entries[i],
    then = after(hub, i);
  return (
    entry.off ?? [without(entry.before, then), without(then, entry.before)]
  );
}
/** What to take off the Boards since, and what to put there, to flip an entry. */
function swap(hub: Hub, i: number) {
  const [was, became] = changed(hub, i);
  return hub.past.entries[i].off ? [was, became] : [became, was];
}
/** Whether nothing since changed the same apps, also if that's undone. */
export function canFlip(hub: Hub, i: number) {
  const [from, to] = swap(hub, i),
    { entries, newest, undone } = hub.past;
  return [
    ...entries.slice(0, i).map((entry) => entry.before),
    ...(newest ? [newest] : []),
    ...(i >= undone ? [hub.pieces] : []),
  ].every((board) => swapped(board, from, to));
}
/** Undoes or redoes an entry by itself, in every Board since. */
function flipped(hub: Hub, i: number): History {
  const [from, to] = swap(hub, i),
    both = changed(hub, i),
    { entries, newest, undone } = hub.past;
  return {
    undone,
    newest: newest && (swapped(newest, from, to) ?? newest),
    entries: entries.map((entry, n) =>
      n < i
        ? { ...entry, before: swapped(entry.before, from, to) ?? entry.before }
        : n === i
          ? { ...entry, off: entry.off ? undefined : both }
          : entry,
    ),
  };
}
/** The Board is now as it was after an entry. */
function at(past: History, i: number, was: Piece[]): History {
  let undone = Math.min(i, past.entries.length);
  while (past.entries[undone]?.off) undone++;
  return {
    ...past,
    undone,
    newest: undone ? (past.undone ? past.newest : was) : undefined,
  };
}

export type Sign =
  | "start"
  | "theme"
  | "copy"
  | "paste"
  | "group"
  | "out"
  | "in"
  | "add"
  | "look"
  | "history"
  | "rename"
  | "split"
  | "back"
  | "remove"
  | "again";
type Crowd = { title: string; apps: string[]; wears?: Pair };
export type Did = {
  text: string;
  sign: Sign;
  who: Crowd;
  /** What happened to them. It's empty when that's only a theme. */
  what: string;
  with?: Crowd;
  app: string;
  wears?: [Pair | undefined, Pair | undefined];
};
/** What's different between two Boards. */
export function differences(before: Piece[], now: Piece[]): Did[] {
  const all: Did[] = [];
  const say = (did: Did) => {
    if (!all.some(({ text }) => text === did.text)) all.push(did);
  };
  const one = (app: string, piece: Piece): Crowd => ({
    title: nameOf(app),
    apps: [app],
    wears: piece.wears,
  });
  const crowd = (piece: Piece): Crowd => ({
    title: title(piece),
    apps: piece.apps,
    wears: piece.wears,
  });
  const verb = (piece: Piece, single: string, many: string) =>
    isOne(piece) ? single : many;
  for (const [from, to, what, sign, how] of [
    [now, before, "added", "add", "was added to the Board"],
    [before, now, "taken off", "remove", "was taken off the hub"],
  ] as const)
    for (const piece of from)
      for (const app of piece.apps)
        if (!pieceOf(to, app))
          say({
            text: `${nameOf(app)} ${how}`,
            sign,
            who: one(app, piece),
            what,
            app,
          });
  const dressed = (was: Piece, piece: Piece) => {
    if (samePair(was.wears, piece.wears)) return;
    const own = verb(
      piece,
      "got its own theme back",
      "got their own themes back",
    );
    say({
      text: `${title(piece)} ${piece.wears ? `changed to ${pairName(piece.wears)}` : own}`,
      sign: piece.wears ? "theme" : "back",
      who: crowd(piece),
      what: "",
      app: piece.apps[0],
      wears: [was.wears, piece.wears],
    });
  };
  for (const piece of now) {
    const app = piece.apps[0];
    if (!isGroup(piece)) {
      const was = pieceOf(before, app);
      if (!was) continue;
      const others = was.apps
        .filter((other) => other !== app)
        .flatMap((other) => pieceOf(now, other) ?? []);
      if (others.some(isGroup))
        say({
          text: `${nameOf(app)} left ${title(was)}`,
          sign: "out",
          who: one(app, piece),
          what: "left",
          with: crowd(was),
          app,
        });
      else if (others.length)
        say({
          text: `${title(was)} ${verb(was, "was", "were")} split up`,
          sign: "split",
          who: crowd(was),
          what: "split up",
          app,
        });
      dressed(was, piece);
      continue;
    }
    // The group it was, if it was one: the one most of its apps were in.
    const shared = (was: Piece) =>
      was.apps.filter((other) => piece.apps.includes(other)).length;
    const was = before
      .filter((other) => isGroup(other) && shared(other))
      .toSorted((a, b) => shared(b) - shared(a))[0];
    if (!was) {
      if (piece.apps.some((other) => pieceOf(before, other))) {
        const names = listed(piece.apps.map(nameOf));
        say({
          text: `${names} were grouped${piece.name && `, as ${piece.name}`}`,
          sign: "group",
          who: { ...crowd(piece), title: names },
          what: "grouped",
          app,
        });
      }
      continue;
    }
    for (const joined of piece.apps)
      if (!was.apps.includes(joined))
        say({
          text: `${nameOf(joined)} joined ${title(was)}`,
          sign: "in",
          who: one(joined, piece),
          what: "joined",
          with: crowd(was),
          app: joined,
        });
    if (was.name !== piece.name)
      say({
        text: piece.name
          ? `${title(was)} ${verb(was, "was", "were")} renamed ${piece.name}`
          : `${title(was)} lost its name`,
        sign: "rename",
        who: crowd(was),
        what: piece.name ? "renamed to" : "lost its name",
        with: piece.name ? { title: piece.name, apps: [] } : undefined,
        app,
      });
    dressed(was, piece);
  }
  return all;
}

/* Putting things together */
const sorted = (piece: Piece): Piece => ({
  ...piece,
  apps: byName(piece.apps),
});
/** The Board without an app, which leaves an app on its own as that. */
const pulled = (pieces: Piece[], app: string) =>
  pieces.flatMap((piece) => {
    if (!piece.apps.includes(app)) return [piece];
    const rest = piece.apps.filter((other) => other !== app);
    if (!rest.length) return [];
    return rest.length > 1
      ? [{ ...piece, apps: rest }]
      : [{ id: rest[0], name: "", apps: rest, wears: piece.wears }];
  });
/** Changes the whole Board to how it was once. Gives back what waited and was dropped. */
function arrange(hub: Hub, wanted: Piece[]) {
  let { pieces, next } = hub;
  const places = { ...hub.places };
  for (const want of wanted) {
    const here = want.apps.filter((app) => pieceOf(pieces, app));
    if (!here.length) continue;
    // One that has others in it stays theirs.
    const same = pieces.find(
      (piece) =>
        isGroup(piece) &&
        piece.apps.every((app) => here.includes(app)) &&
        piece.apps.some((app) => here.includes(app)),
    );
    const id = here.length > 1 ? (same?.id ?? `group-${next++}`) : here[0];
    const was = here
      .map((app) => places[pieceOf(hub.pieces, app)!.id])
      .find(Boolean);
    for (const app of here) pieces = pulled(pieces, app);
    if (!places[id] && was) places[id] = was;
    pieces = [
      ...pieces,
      sorted({
        id,
        name: here.length > 1 ? want.name : "",
        apps: here,
        wears: want.wears,
      }),
    ];
  }
  const touched = wanted.flatMap(({ apps }) =>
    apps.flatMap((app) => pieceOf(pieces, app)?.id ?? []),
  );
  const stays = (id: string) =>
    !touched.includes(id) && pieces.some((piece) => piece.id === id);
  const keep = Object.entries(hub.waiting);
  const now: Hub = {
    ...hub,
    pieces,
    places,
    next,
    waiting: Object.fromEntries(keep.filter(([id]) => stays(id))),
    preview: touched.includes(pieceOf(pieces, "hub")!.id)
      ? undefined
      : hub.preview,
  };
  return {
    now,
    dropped: Object.fromEntries(keep.filter(([id]) => !stays(id))),
  };
}
/** Makes the Board as it was: only what the hub added comes or goes. */
function become(hub: Hub, board: Piece[]) {
  let pieces = hub.pieces;
  for (const app of board.flatMap((piece) => piece.apps))
    if (!pieceOf(pieces, app))
      pieces = [...pieces, { id: app, name: "", apps: [app] }];
  for (const app of pieces.flatMap((piece) => piece.apps))
    if (!pieceOf(board, app)) pieces = pulled(pieces, app);
  const { now, dropped } = arrange(
    { ...hub, pieces },
    without(board, pieces).toSorted((a, b) => a.apps.length - b.apps.length),
  );
  const still = Object.entries(dropped).filter(([id]) =>
    now.pieces.some((piece) => piece.id === id),
  );
  return { ...now, waiting: { ...now.waiting, ...Object.fromEntries(still) } };
}

/** Gives the last app of a group that ended its place, and forgets what's gone. */
function findPlaces(hub: Hub, before: Piece[]): Hub {
  const places = { ...hub.places };
  for (const { id } of itemsOf(hub.pieces)) {
    const was = pieceOf(before, id);
    if (!was || !isGroup(was) || places[id]) continue;
    if (hub.pieces.some((piece) => piece.id === was.id) || !places[was.id])
      continue;
    places[id] = places[was.id];
    delete places[was.id];
  }
  for (const id of Object.keys(places))
    if (!hub.pieces.some((piece) => piece.id === id)) delete places[id];
  return { ...hub, places };
}
function settled(hub: Hub, first?: string): Hub {
  const areas = settle(
    itemsOf(hub.pieces),
    hub.places,
    first,
    Math.max(wide, hub.columns),
  );
  return {
    ...hub,
    places: Object.fromEntries(
      Object.entries(areas).map(([id, { x, y }]) => [id, [x, y]]),
    ),
  };
}
/** Something was saved, so a mode that didn't wait is what's saved now. */
function follow(hub: Hub, before: Piece[]): Hub {
  const waiting = { ...hub.waiting };
  for (const [id, pair] of Object.entries(waiting)) {
    const was = before.find((piece) => piece.id === id)?.wears,
      piece = hub.pieces.find((piece) => piece.id === id);
    if (!piece) {
      delete waiting[id];
      continue;
    }
    if (!was || !piece.wears) continue;
    waiting[id] = {
      light: pair.light === was.light ? piece.wears.light : pair.light,
      dark: pair.dark === was.dark ? piece.wears.dark : pair.dark,
    };
  }
  return shown({ ...hub, waiting });
}
/** What's as it's saved doesn't wait. */
const shown = (hub: Hub): Hub => ({
  ...hub,
  waiting: Object.fromEntries(
    Object.entries(hub.waiting).filter(([id, pair]) => {
      const piece = hub.pieces.find((piece) => piece.id === id);
      return piece && !samePair(piece.wears, pair);
    }),
  ),
});
const say = (hub: Hub, text: string, undo = false): Hub => ({
  ...hub,
  next: hub.next + 1,
  toast: { text, undo, id: hub.next },
});

/** Lists what changed on the Board, if anything did. */
function list(
  hub: Hub,
  before: Hub,
  when: number,
  { lead, said, inside }: Pick<Partial<Entry>, "lead" | "said" | "inside">,
): Hub {
  const what = differences(before.pieces, hub.pieces).map(({ text }) => text);
  if (!what.length) return hub;
  const told =
    what.length > 3
      ? [...what.slice(0, 2), `${what.length - 2} more changes`]
      : what;
  const entry: Entry = {
    id: hub.next,
    at: when,
    lead,
    inside,
    said: said ?? told.join(". "),
    before: before.pieces,
  };
  return {
    ...hub,
    next: hub.next + 1,
    past: {
      entries: [entry, ...hub.past.entries.slice(hub.past.undone)].slice(0, 50),
      undone: 0,
    },
  };
}

/** Saves something someone did, and says so. */
function save(
  before: Hub,
  hub: Hub,
  when: number,
  {
    said,
    first,
    dropped = {},
    step,
    ...entry
  }: {
    said?: string;
    first?: string;
    dropped?: Waiting;
    step?: Step;
  } & Pick<Partial<Entry>, "lead" | "inside"> & { listed?: string },
): Hub {
  let now = follow(
    settled(findPlaces(hub, before.pieces), first),
    before.pieces,
  );
  if (!step) {
    const with_ = list(now, before, when, { ...entry, said: entry.listed });
    if (with_ !== now) step = { rows: 1 };
    now = with_;
  }
  const { pieces, places, looks } = before;
  if (
    pieces === now.pieces &&
    looks === now.looks &&
    !Object.keys(dropped).length &&
    JSON.stringify(places) === JSON.stringify(now.places)
  )
    return now;
  now = {
    ...now,
    undo: [...before.undo, { pieces, places, looks, dropped, step }],
    steps: [],
    toast: undefined,
  };
  return said ? say(now, said, true) : now;
}

/** Puts both modes on, to be accepted. */
function wear(hub: Hub, piece: Piece, pair: Pair, name = pairName(pair)): Hub {
  if (samePair(wears(hub, piece), pair))
    return say(
      hub,
      `${title(piece)} already ${isOne(piece) ? "has" : "have"} ${name} on.`,
    );
  return shown({
    ...hub,
    steps: [...hub.steps, hub.waiting],
    waiting: { ...hub.waiting, [piece.id]: pair },
    toast: undefined,
  });
}
const wearing = (hub: Hub, id: string, pair?: Pair): Hub => ({
  ...hub,
  pieces: hub.pieces.map((piece) =>
    piece.id === id ? { ...piece, wears: pair } : piece,
  ),
});
/** The group the hub is in shows what's put on it, not what's previewed. */
const seen = (hub: Hub, id: string): Hub =>
  pieceOf(hub.pieces, "hub")!.id === id ? { ...hub, preview: undefined } : hub;

/** What was worn when the page opened, and by how many apps. */
function cardOrder(hub: Hub, library: Library): Library["order"] {
  const apps: Record<string, number> = {};
  for (const piece of hub.pieces) {
    const pair = wears(hub, piece);
    if (pair)
      for (const id of [pair.light, pair.dark])
        apps[id] = (apps[id] ?? 0) + piece.apps.length;
  }
  const whose = hub.pieces.find((piece) => piece.id === library.whose),
    pair = library.setting && whose ? wears(hub, whose) : undefined;
  return { first: pair ? [pair.light, pair.dark] : [], apps };
}
function browse(hub: Hub, set: Partial<Library>): Hub {
  const library = { ...hub.library, ...set };
  const moved = [
    "tab",
    "collection",
    "color",
    "setting",
    "whose",
    "open",
    "query",
  ].some((key) => key in set);
  return {
    ...hub,
    library: moved
      ? {
          ...library,
          order: cardOrder(hub, library),
          starred: hub.favorites,
        }
      : library,
  };
}
/** Whose theme is being set, once anyone's is. It's more likely an app than the hub. */
export const whoseOf = (hub: Hub) => {
  const order = piecesInOrder(hub);
  return (
    order.find((piece) => piece.id === hub.library.whose) ??
    order.find((piece) => !piece.apps.includes("hub")) ??
    order[0]
  );
};

export function act(hub: Hub, what: Act, when = Date.now()): Hub {
  const find = (id: string) => hub.pieces.find((piece) => piece.id === id);
  switch (what.do) {
    case "group": {
      const onto = pieceOf(hub.pieces, what.with),
        from = pieceOf(hub.pieces, what.app);
      if (!onto || !from || onto === from) return hub;
      const isNew = !isGroup(onto);
      const id = isNew ? `group-${hub.next}` : onto.id;
      const piece = sorted({
        ...onto,
        id,
        apps: [...onto.apps, what.app],
        // One without a theme has none to give.
        wears: onto.wears ?? from.wears,
      });
      const places = { ...hub.places },
        waiting = { ...hub.waiting };
      if (isNew) {
        if (places[onto.id]) places[id] = places[onto.id];
        delete places[onto.id];
        if (waiting[onto.id]) waiting[id] = waiting[onto.id];
        delete waiting[onto.id];
      }
      const now = {
        ...hub,
        next: hub.next + 1,
        places,
        waiting,
        pieces: [
          ...pulled(hub.pieces, what.app).filter(({ id }) => id !== onto.id),
          piece,
        ],
      };
      return {
        ...save(hub, now, when, {
          first: id,
          said: isNew
            ? `${title(piece)} change theme together now.`
            : `${nameOf(what.app)} joined ${title(onto)}, and wears the same theme.`,
        }),
        // Its name is there to type over.
        naming: isNew ? id : undefined,
      };
    }
    case "out": {
      const from = pieceOf(hub.pieces, what.app);
      if (!from || !isGroup(from)) return hub;
      let now: Hub = {
        ...hub,
        pieces: [
          ...pulled(hub.pieces, what.app),
          { id: what.app, name: "", apps: [what.app], wears: from.wears },
        ],
      };
      now = findPlaces(now, hub.pieces);
      if (what.at) now.places = { ...now.places, [what.app]: what.at };
      return save(hub, now, when, {
        first: what.app,
        said: `${nameOf(what.app)} is on its own, and keeps its theme.`,
      });
    }
    case "split": {
      const piece = find(what.id);
      if (!piece) return hub;
      const now = {
        ...hub,
        pieces: [
          ...hub.pieces.filter((other) => other !== piece),
          ...piece.apps.map((app) => ({
            id: app,
            name: "",
            apps: [app],
            wears: piece.wears,
          })),
        ],
      };
      return save(hub, now, when, {
        said: `${title(piece)} is split up. Every app keeps its theme.`,
      });
    }
    case "naming":
      return { ...hub, naming: what.id };
    case "name": {
      const piece = find(what.id),
        name = what.name.trim();
      const closed = { ...hub, naming: undefined };
      // The apps' names are what it's called without one.
      if (!piece || name === piece.name || what.name === title(piece))
        return closed;
      return save(
        hub,
        {
          ...closed,
          pieces: hub.pieces.map((other) =>
            other === piece ? { ...piece, name } : other,
          ),
        },
        when,
        {},
      );
    }
    case "move":
      return save(
        hub,
        { ...hub, places: { ...hub.places, [what.id]: what.at } },
        when,
        { first: what.id },
      );
    case "tidy": {
      const areas = rows(
        itemsOf(hub.pieces),
        hub.places,
        Math.max(wide, hub.columns),
      );
      const places = Object.fromEntries(
        Object.entries(areas).map(([id, { x, y }]) => [id, [x, y]]),
      ) as Places;
      return save(hub, { ...hub, places }, when, { said: "Tidied up." });
    }
    case "undo": {
      if (hub.steps.length)
        return shown({
          ...hub,
          waiting: hub.steps.at(-1)!,
          steps: hub.steps.slice(0, -1),
          toast: undefined,
        });
      const step = hub.undo.at(-1);
      if (!step) return hub;
      const { rows, flip } = { rows: 0, flip: -1, ...step.step };
      const i = hub.past.entries.findIndex((entry) => entry.id === flip);
      let now: Hub = {
        ...hub,
        past:
          i >= 0
            ? flipped(hub, i)
            : rows
              ? at(hub.past, hub.past.undone + rows, hub.pieces)
              : hub.past,
        pieces: step.pieces,
        places: step.places,
        looks: step.looks,
        undo: hub.undo.slice(0, -1),
        waiting: { ...step.dropped, ...hub.waiting },
        toast: undefined,
        naming: undefined,
      };
      now = follow(settled(findPlaces(now, hub.pieces)), hub.pieces);
      return now;
    }
    case "redo": {
      const i = hub.past.entries
        .slice(0, hub.past.undone)
        .findLastIndex((entry) => !entry.off);
      return i < 0 ? hub : act(hub, { do: "redo to", i }, when);
    }
    case "own look":
      return save(
        hub,
        unwait(
          wearing(hub, pieceOf(hub.pieces, "hub")!.id, both(ownLook.id)),
          "hub",
        ),
        when,
        { said: "The hub is back in its own colors." },
      );
    case "put on": {
      const piece = find(what.id);
      if (!piece) return hub;
      const theme = themeOf(what.theme),
        mode = what.mode ?? only(theme);
      const pair = {
        ...(wears(hub, piece) ?? both(what.theme)),
        ...(mode ? { [mode]: what.theme } : both(what.theme)),
      };
      return wear(seen(hub, piece.id), piece, pair, theme.name);
    }
    case "accept": {
      const pieces = hub.pieces.filter(
        (piece) => what.ids.includes(piece.id) && hub.waiting[piece.id],
      );
      if (!pieces.length) return hub;
      let now = hub;
      const pairs = pieces.map((piece) => {
        const pair = piece.wears
          ? mixed(piece.wears, hub.waiting[piece.id], what.mode)
          : hub.waiting[piece.id];
        now = wearing(now, piece.id, pair);
        return pair;
      });
      const [piece] = pieces,
        count = pieces.reduce((n, one) => n + changing(hub, one).length, 0);
      const name = what.mode
        ? themeOf(pairs[0][what.mode]).name
        : pairName(pairs[0]);
      return save(hub, now, when, {
        said:
          pieces.length > 1
            ? `Accepted ${count} changes.`
            : `${title(piece)} now ${isOne(piece) ? "wears" : "wear"} ${name}${within(what.mode)}.`,
      });
    }
    case "reject": {
      const pieces = hub.pieces.filter((piece) => what.ids.includes(piece.id));
      const waiting = { ...hub.waiting };
      for (const piece of pieces) {
        if (piece.wears && waiting[piece.id])
          waiting[piece.id] = mixed(waiting[piece.id], piece.wears, what.mode);
        else delete waiting[piece.id];
      }
      const [piece] = pieces;
      const own = isGroup(piece) ? "their own themes" : "its own theme";
      const name = !piece.wears
        ? own
        : what.mode
          ? themeOf(piece.wears[what.mode]).name
          : pairName(piece.wears);
      return say(
        shown({ ...hub, waiting, steps: [...hub.steps, hub.waiting] }),
        pieces.length > 1
          ? "Everything is back to how it was."
          : `${title(piece)} ${isOne(piece) ? "is" : "are"} back in ${name}${within(what.mode)}.`,
        true,
      );
    }
    case "preview":
      return { ...hub, preview: what.theme, toast: undefined };
    case "add":
      if (pieceOf(hub.pieces, what.app)) return hub;
      return save(
        hub,
        {
          ...hub,
          pieces: [...hub.pieces, { id: what.app, name: "", apps: [what.app] }],
        },
        when,
        {
          said: `${nameOf(what.app)} is on the Board. It keeps its own theme until you give it one.`,
        },
      );
    case "remove": {
      const was = wornBy(hub, what.app);
      return save(
        hub,
        { ...hub, pieces: pulled(hub.pieces, what.app), opened: undefined },
        when,
        {
          said: `${nameOf(what.app)} is off the hub${was ? ", in its own theme" : ""}.`,
        },
      );
    }
    case "own":
      return save(
        hub,
        unwait(
          {
            ...hub,
            pieces: [
              ...pulled(hub.pieces, what.app),
              { id: what.app, name: "", apps: [what.app] },
            ],
          },
          what.app,
        ),
        when,
        { said: `${nameOf(what.app)} is back in its own theme.` },
      );
    case "inside": {
      const piece = pieceOf(hub.pieces, what.app);
      if (!piece) return hub;
      const pair = both(what.theme),
        waited = hub.waiting[piece.id];
      if (samePair(piece.wears, pair) && !waited) return hub;
      const now = seen(
        unwait(wearing(hub, piece.id, pair), piece.id),
        piece.id,
      );
      return save(hub, now, when, {
        inside: true,
        dropped: waited ? { [piece.id]: waited } : {},
        said: `${title(piece)} now ${isOne(piece) ? "wears" : "wear"} ${pairName(pair)}, picked in ${nameOf(what.app)}.${waited ? " What waited for it is gone." : ""}`,
      });
    }
    case "show":
      return { ...hub, page: "board", finding: what.app };
    case "set for":
      return browse(
        { ...hub, page: "themes" },
        { setting: true, whose: what.id, open: undefined },
      );
    case "say":
      return say(hub, what.text);
    case "quiet":
      return hub.toast?.id === what.id ? { ...hub, toast: undefined } : hub;
    case "copy theme": {
      const piece = find(what.id),
        pair = piece && wears(hub, piece);
      if (!pair) return hub;
      return say(
        { ...hub, copied: pair },
        `Copied ${pairName(pair)}. Paste it on another app.`,
      );
    }
    case "paste": {
      const piece = find(what.id);
      if (!piece || !hub.copied) return hub;
      return wear(seen(hub, piece.id), piece, hub.copied);
    }
    case "history":
      return { ...hub, page: "history", pastOf: what.app };
    case "save look": {
      let n = 1;
      while (hub.looks.some(({ name }) => name === `Look ${n}`)) n++;
      const pieces = piecesInOrder(hub).map((piece) => ({
        ...piece,
        wears: wears(hub, piece),
      }));
      return save(
        hub,
        { ...hub, looks: [{ name: `Look ${n}`, pieces }, ...hub.looks] },
        when,
        { said: "Saved this look." },
      );
    }
    case "put on look": {
      const look = hub.looks[what.i],
        { now, dropped } = arrange(hub, look.pieces);
      const gone = look.pieces
        .flatMap(({ apps }) => apps)
        .filter((app) => !pieceOf(hub.pieces, app));
      const left =
        gone.length > 1
          ? ` ${gone.length} apps aren't on the Board, so they were left out.`
          : gone.length
            ? ` ${nameOf(gone[0])} isn't on the Board, so it was left out.`
            : "";
      return save(hub, now, when, {
        dropped,
        said: `Put on ${look.name}.${left}`,
        lead: `Put on ${look.name}`,
        listed: `${look.name} was put on`,
      });
    }
    case "name look": {
      const name = what.name.trim();
      if (!name || name === hub.looks[what.i].name) return hub;
      return save(
        hub,
        {
          ...hub,
          looks: hub.looks.map((look, i) =>
            i === what.i ? { ...look, name } : look,
          ),
        },
        when,
        {},
      );
    }
    case "delete look":
      return save(
        hub,
        { ...hub, looks: hub.looks.filter((_, i) => i !== what.i) },
        when,
        { said: `Deleted ${hub.looks[what.i].name}.` },
      );
    case "flip": {
      if (!canFlip(hub, what.i)) return hub;
      const [from, to] = swap(hub, what.i);
      const past = flipped(hub, what.i),
        now = become(hub, swapped(hub.pieces, from, to)!);
      return save(hub, { ...now, past }, when, {
        step: { flip: hub.past.entries[what.i].id },
      });
    }
    case "undo to":
    case "redo to": {
      const redo = what.do === "redo to",
        i = redo ? what.i : what.i + 1,
        was = hub.past.undone;
      let from = hub;
      if (i < was && hub.past.entries[i].off) {
        if (!canFlip(hub, i)) return hub;
        from = { ...hub, past: flipped(hub, i) };
      }
      const board = i ? from.past.entries[i - 1].before : after(from, 0);
      const now = become(from, i === was ? hub.pieces : board);
      const past = at(from.past, i, hub.pieces);
      const count = Math.abs(past.undone - was);
      if (redo)
        return save(hub, { ...now, past }, when, { step: { rows: count } });
      const done = follow(
        settled(findPlaces({ ...now, past }, hub.pieces)),
        hub.pieces,
      );
      return {
        ...done,
        undo: forget(hub.undo, count),
        steps: [],
        toast: undefined,
      };
    }
    case "page":
      if (what.page === "themes")
        return browse(
          { ...hub, page: "themes" },
          hub.page === "themes"
            ? { open: undefined }
            : { whose: hub.library.whose },
        );
      return {
        ...hub,
        page: what.page,
        pastOf: what.page === "history" ? undefined : hub.pastOf,
      };
    case "library":
      return browse(hub, what.set);
    case "star":
      return {
        ...hub,
        favorites: hub.favorites.includes(what.theme)
          ? hub.favorites.filter((id) => id !== what.theme)
          : [...hub.favorites, what.theme],
      };
    case "side":
      return { ...hub, side: what.side };
    case "open details":
      return { ...hub, opened: what.app };
    case "mode":
      return { ...hub, mode: what.mode };
    case "shows": {
      const modes = drop(hub.modes, [what.app]);
      return {
        ...hub,
        modes: what.mode ? { ...modes, [what.app]: what.mode } : modes,
      };
    }
    case "columns": {
      if (what.columns === hub.columns) return hub;
      const now = { ...hub, columns: what.columns };
      return now.columns >= wide &&
        now.pieces.some((piece) => !now.places[piece.id])
        ? settled(now)
        : now;
    }
  }
}
const unwait = (hub: Hub, id: string): Hub => ({
  ...hub,
  waiting: drop(hub.waiting, [id]),
});
/** Takes what the history undid out of what Undo would. */
function forget(undo: Before[], count: number) {
  const left = [...undo];
  while (count > 0 && left.length) {
    const { step } = left.at(-1)!;
    // The Boards from before it aren't in the history now.
    if (step && "flip" in step) return [];
    if (step && step.rows > count) {
      left[left.length - 1] = {
        ...left.at(-1)!,
        step: { rows: step.rows - count },
      };
      return left;
    }
    if (step) count -= step.rows;
    left.pop();
  }
  return left;
}

const look = (name: string, ...sets: [theme: string, ...apps: string[]][]) => ({
  name,
  pieces: [
    ...sets.map(([theme, ...apps], i) =>
      sorted({ id: `${name}-${i}`, name: "", apps, wears: both(theme) }),
    ),
    alone("hub", ownLook.id),
  ],
});
/** Everything on the desktop is on the Board already. */
export function start(when = Date.now()): Hub {
  const group: Piece = {
    id: "group-0",
    name: "",
    apps: ["neovim", "obsidian"],
    wears: both("tokyo-night"),
  };
  const others = [
    alone("ghostty", "nord"),
    alone("vesktop", "orchid"),
    alone("btop", "rose-pine"),
    alone("hub", ownLook.id),
  ];
  const minute = 60_000;
  const hub: Hub = {
    pieces: [group, ...others],
    places: {
      "group-0": [0, 0],
      ghostty: [12, 0],
      vesktop: [19, 0],
      btop: [26, 0],
      hub: [0, 8],
    },
    columns: 27,
    waiting: {},
    steps: [],
    modes: {},
    looks: [
      look(
        "Work",
        ["nord", "neovim", "ghostty", "btop"],
        ["comfy", "obsidian", "vesktop"],
      ),
      look("Evening", ["rose-pine", ...desktopApps]),
    ],
    undo: [],
    past: {
      undone: 0,
      entries: [
        {
          id: 0,
          at: when - 12 * minute,
          said: "Neovim and Obsidian were grouped",
          before: [
            alone("neovim", "tokyo-night"),
            alone("obsidian", "comfy"),
            ...others,
          ],
        },
      ],
    },
    mode: "system",
    page: "board",
    favorites: [],
    side: undefined,
    library: {
      ...noFilters,
      setting: false,
      allWorn: false,
      order: { first: [], apps: {} },
      code: false,
    },
    next: 1,
  };
  return hub;
}
/** Whether a look is what everything here wears. */
export const lookIsOn = (hub: Hub, { pieces }: Look) =>
  pieces.every((piece) => {
    const here = piece.apps.filter((app) => pieceOf(hub.pieces, app));
    if (!here.length) return true;
    const now = pieceOf(hub.pieces, here[0])!;
    return (
      now.apps.join() === here.join() &&
      (here.length === 1 || now.name === piece.name) &&
      samePair(wears(hub, now), piece.wears)
    );
  });
export const ago = (entry: Entry, now: number) => {
  const seconds = Math.max(0, (now - entry.at) / 1000);
  const many = (n: number, what: string) =>
    `${n} ${what}${n === 1 ? "" : "s"} ago`;
  const when =
    seconds < 60
      ? "Just now"
      : seconds < 3600
        ? many(Math.floor(seconds / 60), "minute")
        : many(Math.floor(seconds / 3600), "hour");
  return entry.inside ? `${when}, in an app` : when;
};
