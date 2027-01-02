"use client";
import type { Appearance, Theme } from "@core/theme";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
} from "react";
import {
  piecesInOrder,
  title,
  wears,
  type Hub,
  type Piece,
} from "@/lib/hub-demo";
import {
  emptyIn,
  every,
  filled,
  filtered,
  isListing,
  isTyping,
  noFilters,
  tabs,
  widened,
  type Filters,
  type Tab,
} from "@/lib/hub-shelf";
import { has, modes, only } from "@/lib/hub-themes";
import { Dots, opened, Star, Tabs } from "./filters";
import { Icon } from "./icons";
import { Half, Key, Popup, Row, Scroll, useRoom } from "./parts";

const ROW = 38;
/** What's over and under the rows. */
const REST = 170;
const EDGE = 8;
/** The room for its tabs, which never fit in one row. */
const QUICK = 340;

/** How tall what isn't saved is, with this one in it. */
function changesWith(hub: Hub, id: string, window: number) {
  const others = Object.keys(hub.waiting).filter((other) => other !== id);
  const count = others.reduce((sum, other) => {
    const pair = hub.waiting[other];
    return sum + (pair.light === pair.dark ? 2 : modes.length);
  }, 0);
  const lines = (count ? 52 : 44) * (2 + count);
  return 14 + 56 + Math.min(lines, Math.max(110, window * 0.4));
}

/** The list on its own, beside a button. */
export function QuickPopup({
  by,
  piece,
  close,
}: {
  by: HTMLElement;
  piece: Piece;
  close: () => void;
}) {
  const { hub, height } = useRoom();
  return (
    <Popup
      by={by}
      close={close}
      label={`Change ${title(piece)}'s theme`}
      role="dialog"
      className="hb-quick"
      foot={changesWith(hub, piece.id, height) + EDGE}
    >
      <Quick piece={piece} close={close} />
    </Popup>
  );
}

/** A short list of themes, so changing one doesn't mean leaving the page. */
export function Quick({ piece, close }: { piece: Piece; close: () => void }) {
  const { hub, act, themes, load, community, ask, height: window } = useRoom();
  const [filters, setFilters] = useState<Filters>({
    ...noFilters,
    starred: hub.favorites,
  });
  const [at, setAt] = useState(0);
  // What was worn when it opened, so rows stay put while someone tries a few.
  const [first] = useState(() =>
    [piece, ...piecesInOrder(hub).filter((other) => other !== piece)]
      .flatMap((one) => wears(hub, one) ?? [])
      .flatMap(({ light, dark }) => [light, dark]),
  );
  const search = useRef<HTMLInputElement>(null),
    rows = useRef<HTMLDivElement>(null);
  const [seen, setSeen] = useState(0);
  useEffect(() => {
    void load();
    // A keyboard on the screen would cover the list.
    if (!matchMedia("(pointer: coarse)").matches)
      search.current!.focus({ preventScroll: true });
  }, [load]);

  const { side } = hub,
    all = every(hub, themes),
    listing = isListing(filters),
    inside = filters.tab === "Collections" && !!filters.collection;
  const sets = listing ? filled(all, filters, side) : [];
  let found = listing
    ? []
    : filtered(
        filters.tab === "Community" ? community.themes : all,
        filters,
        side,
        ({ id }) => first.includes(id),
      );
  // These have an order of their own.
  const hasOrder = ["Collections", "Community"].includes(filters.tab);
  if (!isTyping(filters) && !hasOrder) {
    const place = ({ id }: Theme) =>
      first.includes(id)
        ? first.indexOf(id)
        : first.length + (filters.starred.includes(id) ? 0 : 1);
    found = found.toSorted((a, b) => place(a) - place(b));
  }
  const count = listing ? sets.length : found.length;
  const height =
    Math.max(
      ROW * 3,
      Math.min(
        ROW * 7.5,
        window - changesWith(hub, piece.id, window) - EDGE * 2 - REST,
      ),
    ) - (inside ? ROW : 0);

  const scroller = () => rows.current!.closest(".hb-scroll")!;
  const open = (tab: Tab, collection?: string) =>
    setFilters(opened(filters, tab, hub.favorites, collection));
  const shown = JSON.stringify([
    filters.tab,
    filters.collection,
    filters.color,
    filters.query,
    side,
  ]);
  const [last, setLast] = useState(shown);
  if (last !== shown) {
    setLast(shown);
    setAt(0);
  }
  useLayoutEffect(() => {
    scroller().scrollTop = 0;
  }, [shown]);
  useEffect(() => {
    const it = scroller();
    const look = () => setSeen(Math.floor(it.scrollTop / ROW));
    it.addEventListener("scroll", look, { passive: true });
    return () => it.removeEventListener("scroll", look);
  }, []);
  const putOn = (theme: Theme, mode?: Appearance) =>
    act({ do: "put on", id: piece.id, theme: theme.id, mode });

  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Escape") return;
    e.stopPropagation();
    const by = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (by) {
      e.preventDefault();
      const to = Math.min(Math.max(0, at + by), Math.max(0, count - 1)),
        it = scroller();
      setAt(to);
      // Just far enough to have it in sight.
      it.scrollTop = Math.min(
        to * ROW,
        Math.max(it.scrollTop, (to + 1) * ROW - it.clientHeight),
      );
    } else if (e.key === "Tab") {
      e.preventDefault();
      const step = e.shiftKey ? tabs.length - 1 : 1;
      open(tabs[(tabs.indexOf(filters.tab) + step) % tabs.length]);
    } else if (e.key === "Enter" && e.target === search.current) {
      e.preventDefault();
      if (listing) {
        if (sets[at]) open("Collections", sets[at].name);
      } else if (found[at]) {
        putOn(found[at]);
        close();
      }
    }
  };
  const from = Math.max(0, seen - 2),
    to = seen + Math.ceil(height / ROW) + 3;
  const pair = wears(hub, piece);
  return (
    <div
      className="hb-quick-list"
      onKeyDown={onKeyDown}
      // The search keeps the keyboard.
      onMouseDown={(e) => {
        if (e.target !== search.current) e.preventDefault();
      }}
    >
      <input
        ref={search}
        className="hb-search"
        type="search"
        value={filters.query}
        placeholder={`Find a theme for ${title(piece)}`}
        aria-label="Search themes"
        onChange={(e) =>
          setFilters(widened({ ...filters, query: e.target.value }))
        }
      />
      <Tabs filters={filters} room={QUICK} open={open} />
      <Dots filters={filters} change={setFilters} />
      {inside && (
        <Row
          role="button"
          sign="left"
          text={filters.collection!}
          aria-label={`All collections, from ${filters.collection}`}
          onClick={() => open("Collections")}
        />
      )}
      <div className="hb-quick-room" style={{ height }}>
        <Scroll>
          <div
            ref={rows}
            style={{ height: count * ROW, paddingTop: from * ROW }}
          >
            {!count && (
              <div className="hb-quick-none">
                <p>{emptyIn(community, filters, side)}</p>
                {filters.tab === "Community" && community.isStuck && (
                  <Key text="Try again" onClick={ask} />
                )}
              </div>
            )}
            {sets.slice(from, to).map(({ name, themes }, i) => (
              <button
                key={name}
                type="button"
                className="hb-quick-row"
                aria-label={name}
                data-at={from + i === at || undefined}
                onClick={() => open("Collections", name)}
              >
                <span className="hb-quick-stack" aria-hidden="true">
                  {themes.slice(0, 3).map((theme) => (
                    <Picture key={theme.id} theme={theme} />
                  ))}
                </span>
                <span>{name}</span>
                <small>{themes.length}</small>
              </button>
            ))}
            {found.slice(from, to).map((theme, i) => (
              <ThemeRow
                key={theme.id}
                theme={theme}
                at={from + i === at}
                on={modes.filter(
                  (mode) => has(theme, mode) && pair?.[mode] === theme.id,
                )}
                putOn={(mode) => {
                  setAt(from + i);
                  putOn(theme, mode);
                }}
              />
            ))}
          </div>
        </Scroll>
      </div>
      <hr />
      <Row
        role="button"
        sign="sign theme"
        text="All themes"
        end={all.length}
        onClick={() => act({ do: "set for", id: piece.id })}
      />
    </div>
  );
}

function Picture({ theme }: { theme: Theme }) {
  const one = only(theme);
  return (
    <span className="hb-quick-picture">
      {(one ? [one] : modes).map((mode) => (
        <Half key={mode} theme={theme} mode={mode} />
      ))}
    </span>
  );
}

function ThemeRow({
  theme,
  at,
  on,
  putOn,
}: {
  theme: Theme;
  at: boolean;
  on: Appearance[];
  putOn: (mode?: Appearance) => void;
}) {
  const one = only(theme);
  const [half, setHalf] = useState<Appearance>();
  return (
    <div className="hb-quick-row" data-at={at || undefined}>
      <button
        type="button"
        className="hb-quick-pick"
        aria-label={theme.name}
        aria-pressed={on.length > 0}
        onClick={() => putOn()}
      />
      <Picture theme={theme} />
      {!one && (
        <span className="hb-quick-halves">
          {modes.map((mode) => (
            <button
              key={mode}
              type="button"
              aria-label={`${theme.name}, ${mode} mode only`}
              onPointerEnter={() => setHalf(mode)}
              onPointerLeave={() => setHalf(undefined)}
              onClick={() => putOn(mode)}
            />
          ))}
        </span>
      )}
      <span data-on={on.length > 0 || undefined}>{theme.name}</span>
      {/* What a click would do, not what it wears. */}
      <small>
        {half
          ? `Just ${half}`
          : one && (one === "light" ? "Light only" : "Dark only")}
      </small>
      {!half && on.length > 0 && (
        <Icon
          of={on.length === 2 ? "check" : on[0] === "light" ? "sun" : "moon"}
        />
      )}
      <Star theme={theme} />
    </div>
  );
}
