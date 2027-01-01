"use client";
import type { Appearance, Theme } from "@core/theme";
import { presets } from "@core/theme";
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type KeyboardEvent,
} from "react";
import { outfit, wears, type Act, type Hub, type Page } from "@/lib/hub-demo";
import type { Community } from "@/lib/hub-shelf";
import {
  know,
  knowPublished,
  lookOf,
  nearest,
  themeOf,
} from "@/lib/hub-themes";
import type { PublishedTheme } from "@/lib/store";
import { Apps } from "./apps";
import { Board, type Drag, type Handles } from "./board";
import { Dock } from "./dock";
import { Past } from "./history";
import { Icon } from "./icons";
import { Looks } from "./looks";
import { RoomProvider, type Room } from "./parts";
import { ThemePage } from "./theme-page";
import { Themes } from "./themes";
import { Account, Settings } from "./you";

export { aim, type Drag, type Handles } from "./board";

const tabs = [
  ["board", "Board"],
  ["themes", "Themes"],
  ["apps", "Apps"],
  ["looks", "Looks"],
  ["history", "History"],
] as const;

/**
 * The hub's own window, drawn the way themespace-app/hub draws it. Every size
 * here is from its src/window; docs/guide.md says which version.
 */
export function HubWindow({
  hub,
  act,
  system,
  open,
  drag,
  ...board
}: {
  hub: Hub;
  act: (what: Act) => void;
  /** What the computer it's on prefers. */
  system: Appearance;
  open: (app: string) => void;
  drag?: Drag;
  handles: Handles;
  dragged: () => boolean;
  landedRef: { current?: { id: string; x: number; y: number } };
}) {
  const [root, setRoot] = useState<HTMLElement | null>(null);
  const [size, setSize] = useState({ width: 700, height: 544 });
  const [covered, setCovered] = useState(0);
  const [themes, setThemes] = useState<Theme[]>(presets);
  const dock = useRef<HTMLDivElement>(null);
  const loading = useRef(false);
  const { pair, mode: wanted, stuck } = outfit(hub);
  const asked = wanted === "system" ? system : wanted,
    theme = themeOf(pair[asked]),
    mode = nearest(theme, asked),
    look = lookOf(theme, asked);
  const { page, library, toast } = hub;
  // What had the keyboard can go away, like a name being typed or an app that
  // moves. The hub keeps it, so Ctrl+Z still works.
  const active = useRef(false);
  useEffect(() => {
    if (active.current && document.activeElement === document.body)
      root?.focus({ preventScroll: true });
  });

  useEffect(() => {
    if (!root) return;
    const watch = new ResizeObserver(() =>
      setSize({ width: root.clientWidth, height: root.clientHeight }),
    );
    watch.observe(root);
    return () => watch.disconnect();
  }, [root]);
  const waits = !!hub.preview || Object.keys(hub.waiting).length > 0;
  useEffect(() => {
    if (!waits) return;
    const watch = new ResizeObserver(() =>
      setCovered(dock.current ? dock.current.offsetHeight + 14 : 0),
    );
    watch.observe(dock.current!);
    return () => {
      watch.disconnect();
      setCovered(0);
    };
  }, [waits]);
  useEffect(() => {
    if (!toast) return;
    const end = setTimeout(() => act({ do: "quiet", id: toast.id }), 8000);
    return () => clearTimeout(end);
  }, [act, toast]);
  /** The other themes, once someone may look for them. */
  const load = useCallback(async () => {
    if (loading.current) return;
    loading.current = true;
    const all = (await import("../../../core/data/catalog.json"))
      .default as unknown as Theme[];
    know(all);
    setThemes([...presets, ...all]);
  }, []);
  const [community, setCommunity] = useState<Community>({
    themes: [],
    says: "Looking on ThemeSpace\u2026",
  });
  const looking = useRef(false);
  const ask = useCallback(async () => {
    if (looking.current) return;
    looking.current = true;
    try {
      const answer = await fetch("/api/themes");
      if (!answer.ok) throw new Error();
      const { themes } = (await answer.json()) as { themes: PublishedTheme[] };
      setCommunity({ themes: knowPublished(themes) });
    } catch {
      looking.current = false;
      setCommunity({
        themes: [],
        says: "Couldn't reach ThemeSpace. Check your connection and try again.",
        isStuck: true,
      });
    }
  }, []);
  const needs = page === "themes";
  useEffect(() => {
    if (needs) void load();
  }, [load, needs]);

  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Escape" && page === "themes" && library.open)
      return act({ do: "library", set: { open: undefined } });
    if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
    const key = e.key.toLowerCase();
    if (key === "z") {
      e.preventDefault();
      act({ do: e.shiftKey ? "redo" : "undo" });
    }
    if (page !== "board" || e.shiftKey || (key !== "c" && key !== "v")) return;
    const aimed =
      (e.target as HTMLElement).closest("[data-group]") ??
      root!.querySelector("[data-group]:hover");
    const id = aimed?.getAttribute("data-group");
    const piece = hub.pieces.find((piece) => piece.id === id);
    if (!piece || (key === "c" ? !wears(hub, piece) : !hub.copied)) return;
    e.preventDefault();
    act({ do: key === "c" ? "copy theme" : "paste", id: piece.id });
  };

  const { width, height } = size;
  const step = Math.min(58, (height - 24 - 162) / 5);
  const room: Room = {
    hub,
    act,
    mode,
    width: width - 84,
    height,
    covered,
    root,
    themes,
    open,
    load,
    community,
    ask,
  };
  const tab = (id: Page, name: string, style: CSSProperties) => (
    <button
      key={id}
      type="button"
      className="hb-tab"
      aria-current={page === id ? "page" : undefined}
      data-tab={id}
      style={style}
      onClick={() => act({ do: "page", page: id })}
    >
      <Icon of={id as "board"} />
      {name}
    </button>
  );
  const dockWidth = Math.min(620, width - 112);
  const dark = mode === "dark";
  return (
    <RoomProvider value={room}>
      <div
        ref={setRoot}
        className="hb"
        data-mode={mode}
        data-page={page}
        data-worn={theme.id}
        tabIndex={-1}
        style={
          Object.fromEntries(
            Object.entries(look).map(([name, color]) => [
              `--hb-${name}`,
              color,
            ]),
          ) as CSSProperties
        }
        onKeyDown={onKeyDown}
        onFocus={() => (active.current = true)}
        onBlur={(e) => {
          if (e.target.isConnected) active.current = false;
        }}
        onPointerEnter={() => void load()}
      >
        <nav className="hb-side" aria-label="The hub's pages">
          {tabs.map(([id, name], i) =>
            tab(id, name, { top: 12 + i * step, height: Math.min(54, step) }),
          )}
          <button
            type="button"
            className="hb-switch"
            role="switch"
            aria-checked={dark}
            aria-label="Dark hub"
            disabled={!!stuck}
            title={
              stuck
                ? `${theme.name} is ${mode} only`
                : `Make the hub ${dark ? "light" : "dark"}`
            }
            onClick={() => act({ do: "mode", mode: dark ? "light" : "dark" })}
          >
            <span>
              <Icon of={dark ? "moon" : "sun"} />
            </span>
          </button>
          {tab("settings", "Settings", { bottom: 64, height: 54 })}
          <button
            type="button"
            className="hb-you-tab"
            aria-current={page === "account" ? "page" : undefined}
            aria-label="Account"
            title="Your account. You aren't signed in"
            onClick={() => act({ do: "page", page: "account" })}
          >
            <span className="hb-portrait">
              <Icon of="person" />
            </span>
          </button>
        </nav>
        <div className="hb-main">
          {page === "board" && <Board drag={drag} {...board} />}
          {page === "themes" &&
            (library.open ? (
              <ThemePage key={library.open} id={library.open} />
            ) : (
              <Themes />
            ))}
          {page === "apps" && <Apps />}
          {page === "looks" && <Looks />}
          {page === "history" && <Past />}
          {page === "settings" && <Settings />}
          {page === "account" && <Account />}
        </div>
        {waits && (
          <div
            ref={dock}
            className={dockWidth < 250 ? "hb-dock hb-dock-tight" : "hb-dock"}
            style={{ width: dockWidth }}
          >
            <Dock width={dockWidth} />
          </div>
        )}
        <div
          className="hb-toast"
          role="status"
          style={{ bottom: 18 + covered, maxWidth: Math.min(width - 100, 550) }}
        >
          {toast && (
            <p key={toast.id}>
              {toast.text}
              {toast.undo && (
                <button type="button" onClick={() => act({ do: "undo" })}>
                  Undo
                </button>
              )}
            </p>
          )}
        </div>
      </div>
    </RoomProvider>
  );
}
