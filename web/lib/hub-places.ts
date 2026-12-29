/*
 * Where things are on the hub's Board, in pegs. This is places.rs of
 * themespace-app/hub, so everything lands where it does there.
 */
export type Area = { x: number; y: number; w: number; h: number };
export type Places = Record<string, [number, number]>;
/** What's on the Board, and how many apps are in it. */
export type Items = { id: string; apps: number }[];

/** A Board narrower than this has rows, not places. */
export const wide = 36;

/** Touching counts, so there's always a peg between two. */
const hits = (a: Area, b: Area) =>
  a.x < b.x + b.w + 1 &&
  b.x < a.x + a.w + 1 &&
  a.y < b.y + b.h + 1 &&
  b.y < a.y + a.h + 1;

/** How many apps a group has beside each other. */
export function across(apps: number, columns: number) {
  const most = Math.min(6, Math.max(1, Math.trunc((columns - 1) / 5)));
  const rows = Math.max(1, Math.ceil(apps / most));
  return Math.max(1, Math.ceil(apps / rows));
}
/** The first row of pegs is for a group's name. */
export function size(apps: number, columns: number) {
  const beside = across(apps, columns);
  return { w: beside * 5 + 1, h: Math.ceil(apps / beside) * 6 + 1 };
}
/** From the top, and what has no place last. */
export const inOrder = (items: Items, places: Places) =>
  items.toSorted((a, b) => {
    const [x, y] = places[a.id] ?? [Infinity, Infinity],
      [i, j] = places[b.id] ?? [Infinity, Infinity];
    return y === j ? (x === i ? 0 : x - i) : y - j;
  });

/** Inside the Board, none over another. `first` stays where it is. */
export function settle(
  items: Items,
  places: Places,
  first: string | undefined,
  columns: number,
) {
  const done: Record<string, Area> = {};
  const sorted = inOrder(items, places).toSorted(
    (a, b) => Number(a.id !== first) - Number(b.id !== first),
  );
  for (const { id, apps } of sorted) {
    const { w, h } = size(apps, columns),
      last = Math.max(0, columns - w);
    const free = (area: Area) =>
      !Object.values(done).some((other) => hits(area, other));
    const place = places[id];
    const area = place
      ? {
          x: Math.min(last, Math.max(0, place[0])),
          y: Math.max(0, place[1]),
          w,
          h,
        }
      : { x: 0, y: 0, w, h };
    while (!free(area)) {
      if (place || area.x === last) {
        area.y++;
        if (!place) area.x = 0;
      } else area.x++;
    }
    done[id] = area;
  }
  return done;
}

export function rows(items: Items, places: Places, columns: number) {
  const done: Record<string, Area> = {};
  let x = 0,
    y = 0,
    tall = 0;
  for (const { id, apps } of inOrder(items, places)) {
    const { w, h } = size(apps, columns);
    if (x > 0 && x + w > columns) {
      x = 0;
      y += tall + 1;
      tall = 0;
    }
    done[id] = { x, y, w, h };
    x += w + 1;
    tall = Math.max(tall, h);
  }
  return done;
}
