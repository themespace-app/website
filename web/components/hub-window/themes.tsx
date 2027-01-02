"use client";
import type { Appearance, Theme } from "@core/theme";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
  type ReactNode,
} from "react";
import {
  isGroup,
  isOne,
  nameOf,
  piecesInOrder,
  title,
  wears,
  whoseOf,
  type Hub,
  type Piece,
} from "@/lib/hub-demo";
import { apart, colorsOf, has, modes, only, themeOf } from "@/lib/hub-themes";
import {
  emptyIn,
  every,
  filled,
  filtered,
  isListing,
  isTyping,
  noFilters,
  widened,
  type Filters,
  type Tab,
} from "@/lib/hub-shelf";
import { useCopies } from "./copies";
import { Dots, Star, Tabs } from "./filters";
import { Icon } from "./icons";
import { useMeasured, widthOf } from "./measure";
import { Badge, IconButton, Key, Tile, useRoom, Scroll } from "./parts";

const SIDE = 18;
/** How many of the worn ones show before the rest. */
const WORN = 8;

/** The groups and apps that wear a theme in one mode. */
export const wearing = (hub: Hub, theme: Theme, mode: Appearance) =>
  piecesInOrder(hub).filter((piece) => wears(hub, piece)?.[mode] === theme.id);
export const by = (theme: Theme) => `By ${theme.author}`;

type Section = { name: string; themes: Theme[]; count: number };
function sections(hub: Hub, all: Theme[]): Section[] {
  const { library } = hub;
  const { first, apps } = library.order;
  const worn = (theme: Theme) => theme.id in apps;
  let left = filtered(all, library, hub.side, worn);
  if (isTyping(library) || library.tab !== "All") {
    if (library.tab === "In use" && !isTyping(library))
      left = left.toSorted((a, b) => apps[b.id] - apps[a.id]);
    const name =
      library.collection ?? (isTyping(library) ? "Found" : library.tab);
    return [{ name, themes: left, count: left.length }];
  }
  const done: Section[] = [];
  for (const [name, belongs] of [
    ["Worn now", worn],
    ["Favorites", ({ id }: Theme) => library.starred.includes(id)],
    ["Light and dark", (theme: Theme) => !only(theme)],
    ["Light only", (theme: Theme) => has(theme, "light")],
    ["Dark only", () => true],
  ] as [string, (theme: Theme) => boolean][]) {
    let themes = left.filter(belongs);
    left = left.filter((theme) => !belongs(theme));
    const count = themes.length;
    if (name === "Worn now") {
      const later = ({ id }: Theme) => Number(!first.includes(id));
      themes = themes.toSorted(
        (a, b) => later(a) - later(b) || apps[b.id] - apps[a.id],
      );
      if (!library.allWorn) themes = themes.slice(0, WORN);
    }
    if (count) done.push({ name, themes, count });
  }
  return done;
}

export function Themes() {
  const { hub, act, width, covered, themes, community, ask } = useRoom();
  const { library } = hub,
    narrow = width < 640,
    whose = whoseOf(hub);
  const top = useRef<HTMLElement>(null);
  // Anything that changes the list starts it from the top.
  useLayoutEffect(() => {
    top.current!.parentElement!.querySelector(".hb-scroll")!.scrollTop = 0;
  }, [
    library.query,
    library.tab,
    library.collection,
    library.color,
    library.setting,
    hub.side,
  ]);
  const all = every(hub, themes),
    listing = isListing(library),
    sets = listing ? filled(all, library, hub.side) : [],
    shown = listing
      ? []
      : sections(hub, library.tab === "Community" ? community.themes : all),
    isStuck = library.tab === "Community" && community.isStuck;
  const change = (set: Filters) => act({ do: "library", set });
  const open = (tab: Tab, collection?: string) =>
    act({ do: "library", set: { tab, collection } });
  const set = (
    <Key
      text="Set for a group"
      className="hb-key hb-key-more"
      kind={library.setting ? "on" : "plain"}
      aria-expanded={library.setting}
      onClick={() => act({ do: "library", set: { setting: !library.setting } })}
    >
      <Icon of={library.setting ? "up" : "down"} />
    </Key>
  );
  const search = (
    <input
      className="hb-search"
      type="search"
      value={library.query}
      placeholder="Search by name or color"
      aria-label="Search themes"
      onChange={(e) => change(widened({ ...library, query: e.target.value }))}
      onKeyDown={(e) => e.stopPropagation()}
    />
  );
  const choices = (
    <Tabs
      filters={library}
      room={width - SIDE * 2 - (narrow ? 0 : 160)}
      open={open}
    />
  );
  const dots = <Dots filters={library} change={change} />;
  const status = library.setting && <Status piece={whose} />;
  return (
    <>
      <header
        ref={top}
        className="hb-themes-top"
        data-narrow={narrow || undefined}
      >
        {narrow ? (
          <>
            <div>
              <h2>Themes</h2>
              {set}
            </div>
            {search}
            {choices}
            {dots}
            {status}
          </>
        ) : (
          <>
            <div>
              <h2>Themes</h2>
              {search}
            </div>
            <div>
              {choices}
              {set}
            </div>
            <div>
              {dots}
              {status}
            </div>
          </>
        )}
      </header>
      <Scroll>
        {library.setting && <Whose now={whose} room={width - SIDE * 2} />}
        {(listing
          ? !sets.length
          : shown.every((section) => !section.themes.length)) && (
          <>
            {library.collection && (
              <SectionName
                name={library.collection}
                count={0}
                back={() => open("Collections")}
              />
            )}
            <div className="hb-nothing">
              <p>{emptyIn(community, library, hub.side)}</p>
              <Key
                text={isStuck ? "Try again" : "Show all themes"}
                onClick={() => {
                  if (isStuck) return ask();
                  act({ do: "side", side: undefined });
                  change({
                    ...noFilters,
                    color: undefined,
                    collection: undefined,
                  });
                }}
              />
            </div>
          </>
        )}
        {listing && (
          <div
            className="hb-cards hb-sets"
            style={{ "--columns": columnsIn(width) } as CSSProperties}
          >
            {sets.map(({ name, themes }) => (
              <button
                key={name}
                type="button"
                className="hb-card"
                aria-label={`Open ${name}, ${themes.length} ${themes.length === 1 ? "theme" : "themes"}`}
                onClick={() => open("Collections", name)}
              >
                <span>
                  {themes.slice(0, 4).map((theme) => (
                    <Tile
                      key={theme.id}
                      wears={{ light: theme.id, dark: theme.id }}
                      mode={only(theme)}
                      height={46}
                    />
                  ))}
                </span>
                <b>{name}</b>
                <small>
                  {themes.length} {themes.length === 1 ? "theme" : "themes"}
                </small>
              </button>
            ))}
          </div>
        )}
        {shown
          .filter((section) => section.themes.length)
          .map((section) => (
            <section key={section.name}>
              <SectionName
                name={section.name}
                count={section.count}
                back={
                  library.collection ? () => open("Collections") : undefined
                }
              >
                {section.name === "Worn now" && section.count > WORN && (
                  <button
                    type="button"
                    className="hb-link"
                    onClick={() =>
                      act({
                        do: "library",
                        set: { allWorn: !library.allWorn },
                      })
                    }
                  >
                    {library.allWorn
                      ? "Show fewer"
                      : `Show all ${section.count}`}
                  </button>
                )}
              </SectionName>
              <Cards themes={section.themes} />
            </section>
          ))}
        <div style={{ height: 24 + covered }} />
      </Scroll>
    </>
  );
}

function SectionName({
  name,
  count,
  back,
  children,
}: {
  name: string;
  count: number;
  back?: () => void;
  children?: ReactNode;
}) {
  return (
    <h3 className="hb-section">
      {back && <IconButton of="left" name="All collections" onClick={back} />}
      {name}
      <small>{count}</small>
      {children}
    </h3>
  );
}

/** What the chosen group wears now. */
function Status({ piece }: { piece: Piece }) {
  const { hub } = useRoom();
  const pair = wears(hub, piece),
    one = isOne(piece);
  if (!pair)
    return (
      <p className="hb-status">
        <b>
          {title(piece)} {one ? "has its own theme" : "have their own themes"}
        </b>
      </p>
    );
  return (
    <p className="hb-status">
      <b className="hb-status-who">{title(piece)}</b>
      <span>
        {hub.waiting[piece.id]
          ? one
            ? "is trying"
            : "are trying"
          : one
            ? "wears"
            : "wear"}
      </span>
      <Icon of="sun" />
      {pair.light !== pair.dark && <b>{themeOf(pair.light).name}</b>}
      <Icon of="moon" />
      <b>{themeOf(pair.dark).name}</b>
    </p>
  );
}

function Whose({ now, room }: { now: Piece; room: number }) {
  const { hub, act } = useRoom();
  useMeasured();
  const fit = Math.trunc((room - 40) / 42);
  const how =
    "Then click a theme's name for both modes, or one half for just that mode.";
  // Under it, when there's no room beside it.
  const beside =
    widthOf(how, 13) <= room - widthOf("Who is it for?", 15, true) - 70;
  return (
    <div className="hb-whose">
      <div>
        <h3>Who is it for?</h3>
        {beside && <p>{how}</p>}
        <button
          type="button"
          className="hb-link"
          onClick={() => act({ do: "library", set: { setting: false } })}
        >
          Hide
        </button>
      </div>
      {!beside && <p>{how}</p>}
      <div role="radiogroup" aria-label="Who is it for?">
        {piecesInOrder(hub).map((piece) => {
          const pair = wears(hub, piece),
            group = isGroup(piece),
            more = piece.apps.length - fit;
          return (
            <button
              key={piece.id}
              type="button"
              role="radio"
              className="hb-who"
              aria-checked={piece === now}
              data-crowd={group || undefined}
              aria-label={`For ${title(piece)}`}
              title={piece.apps.map(nameOf).join(", ")}
              onClick={() => act({ do: "library", set: { whose: piece.id } })}
            >
              {group && <b className="hb-who-tab">{title(piece)}</b>}
              <span className="hb-who-body">
                {group ? (
                  <>
                    {piece.apps.slice(0, fit).map((app) => (
                      <span key={app}>
                        <Tile wears={pair} width={38} height={24} />
                        <span className="hb-face">
                          <Badge app={app} size={17} />
                        </span>
                      </span>
                    ))}
                    {more > 0 && <b>+{more}</b>}
                  </>
                ) : (
                  <span>
                    <Tile wears={pair} width="100%" height={24} />
                    <span>
                      <span className="hb-face">
                        <Badge app={piece.apps[0]} size={17} />
                      </span>
                      <b>{title(piece)}</b>
                    </span>
                  </span>
                )}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}

/** The themes most like one, with the same modes. */
export function Like({ theme }: { theme: Theme }) {
  const { hub, themes } = useRoom();
  const near = every(hub, themes)
    .filter((other) => other.id !== theme.id && only(other) === only(theme))
    .map((other) => ({ other, far: apart(theme, other) }))
    .toSorted((a, b) => a.far - b.far)
    .slice(0, 4)
    .map(({ other }) => other);
  return <Cards themes={near} />;
}

const CARD = { w: 210, h: 192, x: 14, y: 16 };
const columnsIn = (page: number) =>
  Math.max(1, Math.trunc((page - SIDE * 2 + CARD.x) / (CARD.w + CARD.x)));
/** A grid of themes. Only the ones in sight are drawn. */
function Cards({ themes }: { themes: Theme[] }) {
  const { width: page, height } = useRoom();
  const columns = columnsIn(page);
  const step = CARD.h + CARD.y,
    rows = Math.ceil(themes.length / columns);
  const grid = useRef<HTMLDivElement>(null);
  const [first, setFirst] = useState(0);
  useEffect(() => {
    const scroller = grid.current!.closest(".hb-scroll")!;
    const look = () => {
      const above =
        scroller.getBoundingClientRect().top -
        grid.current!.getBoundingClientRect().top;
      // One more row each way, for the keyboard to reach.
      setFirst(Math.floor(above / step) - 1);
    };
    look();
    scroller.addEventListener("scroll", look, { passive: true });
    return () => scroller.removeEventListener("scroll", look);
    // Every time, as whatever is above it can have changed.
  });
  const from = Math.max(0, first),
    to = first + Math.ceil(height / step) + 3;
  return (
    <div
      ref={grid}
      className="hb-cards"
      style={
        {
          height: Math.max(0, rows * step - CARD.y + 6),
          paddingTop: Math.min(from, rows) * step,
          "--columns": columns,
        } as CSSProperties
      }
    >
      {themes.slice(from * columns, Math.max(0, to) * columns).map((theme) => (
        <Card key={theme.id} theme={theme} />
      ))}
    </div>
  );
}

function Card({ theme }: { theme: Theme }) {
  const { hub, act } = useRoom();
  const copies = useCopies(theme);
  const { library } = hub,
    setting = library.setting && !library.open;
  const whose = setting ? whoseOf(hub) : undefined,
    pair = whose && wears(hub, whose);
  const on = modes.filter(
    (mode) => pair?.[mode] === theme.id && has(theme, mode),
  );
  const one = only(theme),
    previewing = hub.preview === theme.id;
  const open = () => act({ do: "library", set: { open: theme.id } });
  return (
    <article className="hb-card" data-theme-id={theme.id}>
      <div
        className="hb-card-picture"
        data-on={on.length === 2 ? "both" : on[0]}
        onClick={setting ? undefined : open}
      >
        {modes.map((mode) => {
          const half = <CardHalf theme={theme} mode={mode} />;
          return whose && has(theme, mode) ? (
            <button
              key={mode}
              type="button"
              aria-pressed={on.includes(mode)}
              aria-label={`${theme.name}, ${mode} mode only`}
              title={`Only for ${mode} mode`}
              onClick={() =>
                act({ do: "put on", id: whose.id, theme: theme.id, mode })
              }
            >
              {half}
            </button>
          ) : (
            <span key={mode}>{half}</span>
          );
        })}
      </div>
      <button
        type="button"
        className="hb-card-name"
        data-setting={setting || undefined}
        aria-pressed={
          setting ? on.length === (one ? 1 : modes.length) : undefined
        }
        aria-label={
          setting
            ? `${theme.name}, ${one ? "for the mode it has" : "light and dark mode"}`
            : `Open ${theme.name}, ${one ? `${one} mode only` : "light and dark mode"}`
        }
        onClick={() =>
          whose ? act({ do: "put on", id: whose.id, theme: theme.id }) : open()
        }
      >
        <b>{theme.name}</b>
        <small>{by(theme)}</small>
      </button>
      <Star theme={theme} className="hb-card-star" />
      <div className="hb-card-foot on-card">
        <IconButton {...copies.code} of="copy" />
        {copies.link && <IconButton {...copies.link} of="share" />}
        {setting && (
          <IconButton of="open" name={`Open ${theme.name}`} onClick={open} />
        )}
        <Key
          text={previewing ? "Stop" : "Preview"}
          name={`${previewing ? "Stop previewing" : "Preview"} ${theme.name}`}
          kind={previewing ? "on" : "plain"}
          onClick={() =>
            act({ do: "preview", theme: previewing ? undefined : theme.id })
          }
        />
      </div>
    </article>
  );
}

/** One mode of a theme, with the apps that wear it. */
function CardHalf({ theme, mode }: { theme: Theme; mode: Appearance }) {
  const { hub, width: page } = useRoom();
  if (!has(theme, mode))
    return (
      <span className="hb-card-half" data-none>
        No {mode}
        <br />
        version
      </span>
    );
  const c = colorsOf(theme, mode);
  const apps = wearing(hub, theme, mode).flatMap((piece) => piece.apps);
  const width = page - SIDE * 2,
    columns = columnsIn(page),
    half = ((width + CARD.x) / columns - CARD.x - 14) / 2;
  const fit = Math.min(4, Math.max(1, Math.trunc((half - 34) / 17)));
  const shown = Math.max(1, apps.length > fit ? fit - 1 : apps.length);
  return (
    <span
      className="hb-card-half"
      style={
        {
          "--at": c.background,
          "--one": c.foreground,
          "--two": c.muted,
          "--three": c.accent,
        } as CSSProperties
      }
    >
      <i />
      <i />
      <i />
      {apps.length > 0 && (
        <span className="hb-card-worn">
          <Icon of={mode === "light" ? "sun" : "moon"} />
          {apps.slice(0, shown).map((app) => (
            <span key={app}>
              <Badge app={app} size={16} />
            </span>
          ))}
          {apps.length > shown && <small>+{apps.length - shown}</small>}
        </span>
      )}
    </span>
  );
}
