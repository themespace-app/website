"use client";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent,
} from "react";
import {
  inFiles,
  isGroup,
  itemsOf,
  nameOf,
  pairName,
  pieceOf,
  piecesInOrder,
  title,
  wears,
  type Hub,
  type Piece,
} from "@/lib/hub-demo";
import { across, rows, settle, size, wide, type Area } from "@/lib/hub-places";
import { Icon, type IconName } from "./icons";
import { Badge, Popup, Row, Segment, Tile, useRoom, Scroll } from "./parts";
import { QuickPopup } from "./quick";

const PEG = 22;
export const columnsOf = (width: number) =>
  Math.max(6, Math.trunc((width - 16) / PEG));
export const areasOf = (hub: Hub, columns: number) =>
  columns >= wide
    ? settle(itemsOf(hub.pieces), hub.places, undefined, columns)
    : rows(itemsOf(hub.pieces), hub.places, columns);

/** What's being dragged, where it's held, and where the pointer is on the pegs. */
export type Drag = {
  app?: string;
  /** All of a group. */
  group?: string;
  /** A window on the desktop, which has nowhere of its own to go. */
  window?: boolean;
  grab: [number, number];
  x: number;
  y: number;
  /** What it would join, or where it would go. */
  onto?: string;
  slot?: Area;
  /** Whether nothing is under it. */
  outside?: boolean;
};
const inside = (area: Area, x: number, y: number) =>
  x >= area.x && y >= area.y && x < area.x + area.w && y < area.y + area.h;
/** Where something would go from here. */
export function aim(hub: Hub, drag: Drag): Drag {
  const { columns } = hub,
    areas = areasOf(hub, columns),
    [x, y] = [drag.x / PEG, drag.y / PEG];
  const home = drag.group ?? pieceOf(hub.pieces, drag.app!)!.id;
  const under = Object.keys(areas).find((id) => inside(areas[id], x, y));
  const next: Drag = {
    ...drag,
    onto: undefined,
    slot: undefined,
    outside: !under,
  };
  if (drag.window) {
    if (under === home) return next;
    const away = (id: string) => {
      const area = areas[id];
      return Math.hypot(
        Math.max(area.x - x, 0, x - area.x - area.w),
        Math.max(area.y - y, 0, y - area.y - area.h),
      );
    };
    // Whatever is closest, so letting go always does something.
    const others = Object.keys(areas).filter((id) => id !== home);
    return {
      ...next,
      onto: under ?? others.toSorted((a, b) => away(a) - away(b))[0],
    };
  }
  if (drag.app && under && under !== home) return { ...next, onto: under };
  const piece = hub.pieces.find(({ id }) => id === home)!;
  if (columns < wide || (drag.app && under === home && isGroup(piece)))
    return next;
  const { w, h } = size(drag.app ? 1 : piece.apps.length, columns);
  const at = (to: number, held: number) => Math.round((to - held) / PEG);
  return {
    ...next,
    slot: {
      x: Math.min(columns - w, Math.max(0, at(drag.x, drag.grab[0]))),
      y: Math.max(0, at(drag.y, drag.grab[1])),
      w,
      h,
    },
  };
}

/** Lets something be dragged off the Board, unless it's a finger that scrolls. */
export type Handles = (what: { app?: string; group?: string }) => {
  onPointerDown: (e: PointerEvent<HTMLElement>) => void;
  onPointerMove: (e: PointerEvent<HTMLElement>) => void;
  onPointerUp: (e: PointerEvent<HTMLElement>) => void;
  onPointerCancel: () => void;
};

export function Board({
  drag,
  handles,
  dragged,
  landedRef,
}: {
  drag?: Drag;
  handles: Handles;
  /** Whether the click that's coming only ends a drag. */
  dragged: () => boolean;
  /** Where something was let go. */
  landedRef: { current?: { id: string; x: number; y: number } };
}) {
  const { hub, act, width, covered } = useRoom();
  const columns = columnsOf(width),
    areas = areasOf(hub, columns);
  const field = useRef<HTMLDivElement>(null);
  const [menu, setMenu] = useState<{
    of: string;
    by: HTMLElement;
    changing?: boolean;
  }>();
  useEffect(() => act({ do: "columns", columns }), [act, columns]);
  // It goes to its place from where it was let go.
  useLayoutEffect(() => {
    const from = landedRef.current;
    landedRef.current = undefined;
    const it =
      from &&
      field.current!.querySelector<HTMLElement>(`[data-group="${from.id}"]`);
    if (!it || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    it.animate([{ translate: `${from.x}px ${from.y}px` }, {}], {
      duration: 210,
      easing: "ease-out",
    });
  }, [hub.places, landedRef]);
  useEffect(() => {
    if (!hub.finding) return;
    const it = field.current!.querySelector<HTMLElement>(
      `[data-piece="${hub.finding}"]`,
    );
    // Not scrollIntoView: that would move the page too.
    const scroller = field.current!.closest(".hb-scroll")!;
    const at = it!.getBoundingClientRect(),
      room = scroller.getBoundingClientRect();
    if (at.bottom > room.bottom) scroller.scrollTop += at.bottom - room.bottom;
    it!.focus({ preventScroll: true });
  }, [hub.finding]);

  const lowest = Math.max(...Object.values(areas).map(({ y, h }) => y + h + 2));
  const order = piecesInOrder(hub);
  const plate = (piece: Piece, carried = false) => {
    const area = areas[piece.id],
      group = isGroup(piece) || (carried && !!drag?.group);
    const { w, h } = size(piece.apps.length, columns);
    const own = drag && !drag.window && !carried;
    return (
      <div
        key={piece.id}
        className="hb-plate"
        data-group={carried ? undefined : piece.id}
        data-crowd={group || undefined}
        data-hot={(!carried && drag?.onto === piece.id) || undefined}
        data-faded={
          (own && (group ? drag.group : drag.app) === piece.id) || undefined
        }
        style={
          {
            width: w * PEG,
            height: h * PEG,
            translate: carried
              ? undefined
              : `${area.x * PEG}px ${area.y * PEG}px`,
            "--across": across(piece.apps.length, columns),
          } as CSSProperties
        }
      >
        {group &&
          (!carried && hub.naming === piece.id ? (
            <Naming piece={piece} />
          ) : (
            <button
              type="button"
              className="hb-plate-tab"
              title={
                menu
                  ? undefined
                  : `${title(piece)}, in ${pairName(wears(hub, piece))}`
              }
              aria-label={`Group: ${title(piece)}`}
              aria-haspopup="menu"
              onClick={(e) => {
                if (dragged()) return;
                setMenu(
                  menu?.of === piece.id
                    ? undefined
                    : { of: piece.id, by: e.currentTarget },
                );
              }}
              onContextMenu={(e) => {
                e.preventDefault();
                setMenu({ of: piece.id, by: e.currentTarget });
              }}
              onDoubleClick={() => {
                setMenu(undefined);
                act({ do: "naming", id: piece.id });
              }}
              onKeyDown={(e) => moveBy(e, piece.id)}
              {...handles({ group: piece.id })}
            >
              <span>{title(piece)}</span>
            </button>
          ))}
        <div className="hb-plate-body">
          {piece.apps.map((app) => (
            <button
              key={app}
              type="button"
              className="hb-piece"
              data-piece={carried ? undefined : app}
              data-faded={(own && group && drag.app === app) || undefined}
              title={
                menu || drag
                  ? undefined
                  : `${nameOf(app)}, in ${pairName(wears(hub, piece))}\n${
                      group
                        ? "Drag it off to take it out of the group."
                        : "Drag it onto another app to group them."
                    }`
              }
              aria-label={`${nameOf(app)}, ${group ? `in ${title(piece)}` : "on its own"}`}
              aria-haspopup="menu"
              onClick={(e) => {
                if (dragged()) return;
                setMenu(
                  menu?.of === app
                    ? undefined
                    : { of: app, by: e.currentTarget },
                );
              }}
              onContextMenu={(e) => {
                e.preventDefault();
                setMenu({ of: app, by: e.currentTarget });
              }}
              onKeyDown={(e) => !group && moveBy(e, piece.id)}
              {...handles({ app })}
            >
              <Tile
                wears={wears(hub, piece)}
                mode={hub.modes[app]}
                width={102}
                height={74}
              />
              <span>
                <Badge app={app} size={26} />
                <span>
                  <b>{nameOf(app)}</b>
                  <small>{pairName(wears(hub, piece))}</small>
                </span>
              </span>
            </button>
          ))}
        </div>
      </div>
    );
  };
  const moveBy = (e: React.KeyboardEvent, id: string) => {
    const by = {
      ArrowLeft: [-1, 0],
      ArrowRight: [1, 0],
      ArrowUp: [0, -1],
      ArrowDown: [0, 1],
    }[e.key];
    const place = hub.places[id];
    if (!by || !place || columns < wide) return;
    e.preventDefault();
    const to: [number, number] = [
      Math.min(columns - areas[id].w, Math.max(0, place[0] + by[0])),
      Math.max(0, place[1] + by[1]),
    ];
    if (to.join() !== place.join()) act({ do: "move", id, at: to });
  };

  const taken =
    drag &&
    !drag.window &&
    (drag.group
      ? hub.pieces.find(({ id }) => id === drag.group)
      : {
          ...pieceOf(hub.pieces, drag.app!)!,
          name: "",
          apps: [drag.app!],
        });
  const open = menu && order.find((piece) => piece.id === menu.of);
  const close = () => setMenu(undefined);
  // The menu becomes a list of themes.
  const its = open ?? (menu && pieceOf(hub.pieces, menu.of)),
    change = () => setMenu({ ...menu!, changing: true });
  return (
    <>
      <header className="hb-board-top">
        <span className="hb-mark" aria-hidden="true" />
        <h2>Hub</h2>
        <button type="button" onClick={() => act({ do: "page", page: "apps" })}>
          Add apps
        </button>
        <button type="button" onClick={() => act({ do: "tidy" })}>
          Tidy up
        </button>
      </header>
      <Scroll>
        <div
          className="hb-field"
          style={{
            minHeight: lowest * PEG + covered,
            backgroundPositionX: (width - columns * PEG) / 2,
          }}
        >
          <div
            ref={field}
            data-field
            style={{ left: (width - columns * PEG) / 2 }}
          >
            {drag?.slot && (
              <svg
                className="hb-slot"
                style={{
                  left: drag.slot.x * PEG,
                  top: (drag.slot.y + 1) * PEG,
                  width: drag.slot.w * PEG,
                  height: (drag.slot.h - 1) * PEG,
                }}
                aria-hidden="true"
              >
                <rect width="100%" height="100%" rx="14" />
              </svg>
            )}
            {order.map((piece) => plate(piece))}
            {taken && (
              <div
                className="hb-carried"
                style={{
                  translate: `${drag.x - drag.grab[0]}px ${drag.y - drag.grab[1]}px`,
                }}
                aria-hidden="true"
                inert
              >
                {plate(taken, true)}
              </div>
            )}
          </div>
        </div>
      </Scroll>
      {menu?.changing && its && (
        <QuickPopup by={menu.by} piece={its} close={close} />
      )}
      {menu && !menu.changing && (
        <Popup
          by={menu.by}
          close={close}
          label={open ? title(open) : nameOf(menu.of)}
        >
          {open && isGroup(open) ? (
            <GroupMenu piece={open} close={close} change={change} />
          ) : (
            <AppMenu app={menu.of} close={close} change={change} />
          )}
        </Popup>
      )}
    </>
  );
}

function Naming({ piece }: { piece: Piece }) {
  const { act } = useRoom();
  const [text, setText] = useState(title(piece));
  const input = useRef<HTMLInputElement>(null);
  const over = useRef(false);
  useEffect(() => {
    input.current!.focus({ preventScroll: true });
    // All of it, to type over.
    input.current!.select();
  }, []);
  return (
    <input
      ref={input}
      className="hb-naming"
      value={text}
      maxLength={40}
      placeholder="Name this group"
      aria-label="Group name"
      onChange={(e) => setText(e.target.value)}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Escape") {
          over.current = true;
          act({ do: "naming" });
        }
        if (e.key === "Enter") e.currentTarget.blur();
      }}
      onBlur={() => {
        if (!over.current) act({ do: "name", id: piece.id, name: text });
      }}
    />
  );
}

/** The part of a menu about the theme of a group or app. */
type Menu = { close: () => void; change: () => void };
function ThemeRows({ piece, close, change }: Menu & { piece: Piece }) {
  const { hub, act } = useRoom();
  return (
    <>
      <Row sign="sign theme" text="Change theme" onClick={change} />
      <Row
        sign="sign copy"
        text="Copy theme"
        end="Ctrl C"
        can={!!wears(hub, piece)}
        onClick={() => {
          close();
          act({ do: "copy theme", id: piece.id });
        }}
      />
      <Row
        sign="sign paste"
        text={hub.copied ? `Paste ${pairName(hub.copied)}` : "Paste theme"}
        end="Ctrl V"
        can={!!hub.copied}
        onClick={() => {
          close();
          act({ do: "paste", id: piece.id });
        }}
      />
    </>
  );
}
function GroupMenu({ piece, close, change }: Menu & { piece: Piece }) {
  const { act } = useRoom();
  return (
    <>
      <ThemeRows piece={piece} close={close} change={change} />
      <hr />
      <Row
        sign="sign rename"
        text="Rename"
        onClick={() => {
          close();
          act({ do: "naming", id: piece.id });
        }}
      />
      <Row
        sign="sign split"
        text="Split up"
        onClick={() => {
          close();
          act({ do: "split", id: piece.id });
        }}
      />
    </>
  );
}
function AppMenu({ app, close, change }: Menu & { app: string }) {
  const { hub, act, open } = useRoom();
  const [joining, setJoining] = useState(false);
  const piece = pieceOf(hub.pieces, app)!;
  const row = (sign: IconName, text: string, run: () => void) => (
    <Row
      sign={sign}
      text={text}
      onClick={() => {
        close();
        run();
      }}
    />
  );
  const others = hub.pieces
    .filter((other) => other !== piece)
    .toSorted((a, b) =>
      title(a).toLowerCase() < title(b).toLowerCase() ? -1 : 1,
    );
  return (
    <>
      {inFiles[app]?.starts && (
        <>
          {row("sign start", `Open ${nameOf(app)}`, () => open(app))}
          <hr />
        </>
      )}
      <ThemeRows piece={piece} close={close} change={change} />
      {app !== "hub" && wears(hub, piece) && (
        // The menu stays, to see it.
        <Segment
          options={["Auto", "Light", "Dark"]}
          now={
            ({ light: "Light", dark: "Dark" } as const)[hub.modes[app]] ??
            "Auto"
          }
          pick={(name) =>
            act({
              do: "shows",
              app,
              mode:
                name === "Auto"
                  ? undefined
                  : name === "Light"
                    ? "light"
                    : "dark",
            })
          }
          style={{ margin: "4px 0" }}
        />
      )}
      <hr />
      {isGroup(piece) &&
        row("sign out", "Take out of its group", () => act({ do: "out", app }))}
      {others.length > 0 && (
        <Row
          sign="sign group"
          text="Group with"
          end={<Icon of={joining ? "up" : "down"} />}
          aria-expanded={joining}
          onClick={() => setJoining(!joining)}
        />
      )}
      {joining &&
        others.map((other) => (
          <Row
            key={other.id}
            className="hb-row hb-row-in"
            text={title(other)}
            // One without a theme has none to give, so it takes this one's.
            end={
              wears(hub, other) && wears(hub, piece)
                ? pairName(wears(hub, other))
                : ""
            }
            onClick={() => {
              close();
              act({ do: "group", app, with: other.apps[0] });
            }}
          >
            <Badge app={other.apps[0]} size={20} />
          </Row>
        ))}
      {row("sign history", "See history", () => act({ do: "history", app }))}
      {app !== "hub" && (
        <>
          <hr />
          {piece.wears &&
            row("sign back", "Use its own theme", () =>
              act({ do: "own", app }),
            )}
          {row("sign remove", "Take off the hub", () =>
            act({ do: "remove", app }),
          )}
        </>
      )}
    </>
  );
}
