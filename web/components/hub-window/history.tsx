"use client";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import {
  ago,
  canFlip,
  changed,
  differences,
  nameOf,
  pairName,
  pieceOf,
  type Act,
  type Did,
  type Entry,
  type Sign,
} from "@/lib/hub-demo";
import { Icon } from "./icons";
import { useMeasured, widthOf } from "./measure";
import { Badge, Key, Tile, useRoom, Scroll } from "./parts";

const SHOWN = 3,
  LINE = 32,
  TEXT = 37,
  TILES = 86,
  /** How wide the two buttons are, with the gaps before them. */
  KEY = 46;
const colorOf = (sign: Sign) =>
  ["theme", "look", "back"].includes(sign)
    ? "accent"
    : ["group", "in", "add"].includes(sign)
      ? "join"
      : ["out", "split", "remove"].includes(sign)
        ? "part"
        : "quiet";

type Crowd = Did["who"];
const faces = (who?: Crowd) => who?.apps.slice(0, 3) ?? [];
const badges = (count: number) => (count ? 20 + (count - 1) * 18 + 7 : 0);
const wide = (text: string, bold = false) => widthOf(text, 13.5, bold);

/** Someone in a line: their badges, and what they're called. */
function Named({
  who,
  bold,
  room,
}: {
  who: Crowd;
  bold?: boolean;
  room: number;
}) {
  const shown = faces(who);
  return (
    <span className="hb-named" style={{ maxWidth: room }}>
      {shown.length > 0 && (
        <span>
          {shown.map((app, i) => (
            <span key={app} style={{ zIndex: shown.length - i }}>
              <Badge app={app} size={20} />
            </span>
          ))}
        </span>
      )}
      {bold ? <b>{who.title}</b> : <span>{who.title}</span>}
    </span>
  );
}

type Line = {
  y: number;
  width: number;
  height: number;
  /** Which change it's for, or the first it counts. The title has none. */
  first?: number;
  /** Where what happened goes. */
  from?: [number, number];
};
/** Where everything in an entry goes, and how high that is. */
function layout(entry: Entry, all: Did[], room: number) {
  const lines: Line[] = [];
  let y = 0;
  const put = (line: Omit<Line, "y" | "height">) => {
    const height = line.from && line.from[1] > LINE ? LINE * 2 - 4 : LINE;
    lines.push({ ...line, y, height });
    y += height;
  };
  // The icon is before all of it.
  room -= TEXT;
  if (entry.lead) put({ width: room + TEXT });
  const shown = all.slice(0, SHOWN).map((did) => {
    const before = did.wears ? TILES + 8 : 0;
    const what = did.wears
      ? Math.min(room - before, wide(pairName(did.wears[1])))
      : did.with
        ? Math.min(
            room,
            wide(did.what) +
              7 +
              badges(faces(did.with).length) +
              wide(did.with.title),
          )
        : Math.min(room, wide(did.what));
    const who = Math.min(
      room,
      badges(faces(did.who).length) + wide(did.who.title, true),
    );
    return { theme: !!did.wears, before, what, who };
  });
  const fits = ({ before, what, who }: (typeof shown)[number]) =>
    who + 14 + before + what <= room;
  // Themes are in line with each other, all beside the names or all under them.
  const together = shown.every((line) => !line.theme || fits(line));
  const names = Math.max(
    0,
    ...shown.filter((line) => line.theme && fits(line)).map(({ who }) => who),
  );
  shown.forEach((line, first) => {
    const { theme, before, what, who } = line;
    const beside = fits(line) && (together || !theme);
    const from: [number, number] = !beside
      ? [0, LINE * 1.5 - 4]
      : theme
        ? [Math.min(names + 14, room - before - what), LINE / 2]
        : [who + 7, LINE / 2];
    put({
      first,
      from: [from[0] + TEXT, from[1]],
      width: TEXT + Math.max(who, from[0] + before + what),
    });
  });
  if (all.length > SHOWN)
    put({
      first: SHOWN,
      width: TEXT + wide(`and ${all.length - SHOWN} more`),
    });
  return { lines, tall: y };
}

export function Past() {
  const { hub, width, covered, height: H } = useRoom();
  const [now, setNow] = useState(Date.now);
  useMeasured();
  // For how long ago each was.
  useEffect(() => {
    const again = setInterval(() => setNow(Date.now()), 30_000);
    return () => clearInterval(again);
  }, []);
  const of = hub.pastOf,
    { entries, undone } = hub.past;
  const narrow = width < 640,
    count = of ? 1 : 2,
    keys = KEY * count,
    inside = width - 48 - 28;
  const rows = entries
    .map((entry, i) => ({ entry, i }))
    .filter(
      ({ i }) => !of || changed(hub, i).some((pieces) => pieceOf(pieces, of)),
    )
    .map(({ entry, i }) => {
      const when = ago(entry, Math.max(now, entry.at)),
        [was, became] = changed(hub, i);
      const did = differences(was, became).toSorted(
        (a, b) => Number(!a.wears) - Number(!b.wears),
      );
      const room = narrow ? inside : inside - keys - 16 - widthOf(when, 13);
      const { lines, tall } = layout(entry, did, room);
      return {
        entry,
        i,
        when,
        did,
        lines,
        room,
        tall: tall + (narrow ? 37 : 0),
      };
    });
  // The ring goes from one to the next, over those between.
  const tops: number[] = [];
  let y = 0;
  for (const { tall } of rows) {
    tops.push(y);
    y += tall + 29;
  }
  const ring =
    undone < entries.length
      ? { top: tops[undone], height: (rows[undone]?.tall ?? 0) + 20 }
      : { top: y, height: 36 };
  const list = useRef<HTMLDivElement>(null);
  const seen = useRef(undone);
  useLayoutEffect(() => {
    if (of || seen.current === undone) return;
    seen.current = undone;
    // Clear of a note over the end.
    const scroller = list.current!.closest(".hb-scroll")!;
    const top = list.current!.offsetTop + ring.top;
    const low = top + ring.height + 24 + covered;
    if (top - 24 < scroller.scrollTop) scroller.scrollTop = top - 24;
    else if (low > scroller.scrollTop + H) scroller.scrollTop = low - H;
  });
  return (
    <Scroll className="hb-page">
      <h2>{of ? `${nameOf(of)}'s history` : "History"}</h2>
      {!rows.length && (
        <p className="hb-looks-about">
          Nothing yet. Theme and group changes show up here.
        </p>
      )}
      <div className="hb-past" ref={list}>
        {rows.map((row) => (
          <Item key={row.entry.id} {...row} narrow={narrow} alone={!!of} />
        ))}
        {entries.length > 0 && !of && (
          <>
            <p
              className="hb-past-start"
              data-now={undone === entries.length || undefined}
            >
              Start
            </p>
            <i
              className="hb-past-ring"
              style={{ translate: `0 ${ring.top}px`, height: ring.height }}
            />
          </>
        )}
      </div>
      <div style={{ height: 70 + covered }} />
    </Scroll>
  );
}

function Item({
  entry,
  i,
  when,
  did,
  lines,
  room,
  tall,
  narrow,
  alone,
}: {
  entry: Entry;
  i: number;
  when: string;
  did: Did[];
  lines: Line[];
  room: number;
  tall: number;
  narrow: boolean;
  /** Only one app's history, where undoing to here would undo what isn't shown. */
  alone: boolean;
}) {
  const { hub, act } = useRoom();
  const here = hub.past.undone,
    isUndone = i < here || !!entry.off,
    isBelow = i > here;
  const stuck = (isBelow || !!entry.off) && !canFlip(hub, i);
  type Does = [what: string, about: string, does?: Act];
  const one: Does = stuck
    ? [
        "Changed again since",
        `Changed again since, so it can't be ${isUndone ? "redone" : "undone"} by itself`,
      ]
    : i + 1 < here
      ? ["Redo the one below it first", "Redo the one below it first"]
      : i < here
        ? ["Redo this change", "Redo this change", { do: "redo to", i }]
        : i === here
          ? ["Undo this change", "Undo this change", { do: "undo to", i }]
          : isUndone
            ? ["Redo this change", "Redo this change", { do: "flip", i }]
            : ["Undo this change", "Undo just this change", { do: "flip", i }];
  const to: Does =
    i === here
      ? ["Nothing above it to undo", "Nothing above it to undo"]
      : i + 1 === here
        ? ["Nothing below it to redo", "Nothing below it to redo"]
        : isBelow && isUndone
          ? ["It's undone already", "It's undone already"]
          : isBelow
            ? [
                "Undo to here",
                "Undo to here: this and everything above it",
                { do: "undo to", i },
              ]
            : stuck
              ? ["Changed again since", "Changed again since"]
              : [
                  "Redo to here",
                  "Redo to here: this and everything below it",
                  { do: "redo to", i },
                ];
  const key = ([what, about, does]: Does, more: boolean) => (
    <Key
      text=""
      name={`${what}: ${entry.said}`}
      title={about}
      aria-disabled={!does}
      onClick={() => does && act(does)}
    >
      <Icon
        of={`${isUndone ? "redo" : "undo"}${more ? " to" : ""}` as "undo to"}
      />
    </Key>
  );
  const mark = (sign: Sign) => (
    <span
      className="hb-past-sign"
      style={{ "--sign": `var(--hb-${colorOf(sign)})` } as React.CSSProperties}
    >
      <Icon of={`sign ${sign}`} />
    </span>
  );
  const inside = ({ first, from }: Line): ReactNode => {
    if (first === undefined) return null;
    if (!from)
      return (
        <span className="hb-past-what" style={{ left: TEXT, top: LINE / 2 }}>
          <small>and {did.length - SHOWN} more</small>
        </span>
      );
    const one = did[first];
    // One icon is enough for the same kind again, and for all of a look.
    const same = first > 0 && did[first - 1].sign === one.sign;
    return (
      <>
        {!entry.lead && !same && mark(one.sign)}
        <span className="hb-past-what" style={{ left: TEXT, top: LINE / 2 }}>
          <Named who={one.who} bold room={room - TEXT} />
        </span>
        <span
          className="hb-past-what"
          style={{ left: from[0], top: from[1], maxWidth: room - from[0] }}
        >
          {one.wears ? (
            <>
              <Tile wears={one.wears[0]} width={30} height={19} />
              <Icon of="arrow" />
              <Tile wears={one.wears[1]} width={30} height={19} />
              <span style={{ marginLeft: 8 }}>{pairName(one.wears[1])}</span>
            </>
          ) : (
            <>
              <small>{one.what}</small>
              {one.with && <Named who={one.with} room={room} />}
            </>
          )}
        </span>
      </>
    );
  };
  const state = i === here ? "You are here: " : isUndone ? "Undone: " : "";
  return (
    <article
      className="hb-past-item on-card"
      aria-label={`${state}${entry.said}. ${when}`}
      data-undone={isUndone || undefined}
      data-narrow={narrow || undefined}
      style={{ height: tall + 20 }}
    >
      <div className="hb-past-lines">
        {lines.map((line, n) => {
          const { first, y, width, height } = line;
          const style = { top: y, width: width + 12, height };
          if (first === undefined)
            return (
              <span key={n} style={style}>
                {mark("look")}
                <b className="hb-past-lead">{entry.lead}</b>
              </span>
            );
          const shown = line.from
            ? did.slice(first, first + 1)
            : did.slice(first);
          const about = shown
            .map((did) =>
              did.wears
                ? `${did.text}, was ${pairName(did.wears[0])}`
                : did.text,
            )
            .join("\n");
          const { app } = shown[0];
          return line.from && pieceOf(hub.pieces, app) ? (
            <button
              key={n}
              type="button"
              style={style}
              title={about}
              aria-label={`Show on the Board: ${about}`}
              onClick={() => act({ do: "show", app })}
            >
              {inside(line)}
            </button>
          ) : (
            <span key={n} style={style} title={about}>
              {inside(line)}
            </span>
          );
        })}
      </div>
      <small className="hb-past-when">{when}</small>
      <span className="hb-keys">
        {!alone && key(to, true)}
        {key(one, false)}
      </span>
    </article>
  );
}
