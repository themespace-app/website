"use client";
import { presets, type Appearance } from "@core/theme";
import { Moon, Palette, Sun } from "lucide-react";
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent,
} from "react";
import { findApp, hubApps } from "@/lib/apps";
import {
  act as next,
  desktopApps,
  isGroup,
  nameOf,
  pieceOf,
  start,
  whoseOf,
  shownOn,
  type Act,
  type Page,
} from "@/lib/hub-demo";
import { nearest, only, themeOf } from "@/lib/hub-themes";
import { AppLogo } from "./app-logo";
import { HubScene } from "./hub-scenes";
import { SystemBar, Wallpaper, WindowKeys } from "./hub-system";
import { aim, HubWindow, type Drag, type Handles } from "./hub-window";
import { ThemePreview } from "./theme-preview";
import { sceneStyle } from "./theme-scenes";

/** What an app looks like while the hub gives it nothing. */
const own: Record<string, string> = {
  neovim: "github",
  obsidian: "vesper",
  ghostty: "one-dark",
  vesktop: "comfy",
  btop: "kanagawa",
};
const inside = [
  "tokyo-night",
  "catppuccin",
  "nord",
  "rose-pine",
  "dracula",
].map((id) => presets.find((theme) => theme.id === id)!);
/** What the hub does, each shown on the desktop above. */
const tour: { page: Page; inside?: string; name: string; says: string }[] = [
  {
    page: "board",
    name: "Group your apps",
    says: "Drag one onto another, and they share a theme.",
  },
  {
    page: "themes",
    name: "Try before you keep",
    says: "See it on the whole group first. Then accept it, or go back.",
  },
  {
    page: "board",
    inside: "neovim",
    name: "Pick inside an app",
    says: "Change it in Neovim, and the rest of its group follows.",
  },
  {
    page: "looks",
    name: "Switch looks",
    says: "Save a whole setup, and bring it back in one click.",
  },
  {
    page: "history",
    name: "Undo anything",
    says: "Go back to any step. Your settings files come back too.",
  },
  {
    page: "apps",
    name: `Add any of ${hubApps.length} apps`,
    says: "It finds the ones you have. You choose which to add.",
  },
];

/** A window that's being moved, and how far. */
type Moving = {
  app: string;
  x: number;
  y: number;
  /** Where it's held, so it shrinks toward the pointer. */
  held: string;
  over?: boolean;
};

/** A desktop with the hub on it, to try. Nothing here reaches a real app. */
export function HubDesktop({ siteMode }: { siteMode: Appearance }) {
  const [hub, setHub] = useState(start),
    [picker, setPicker] = useState<string>(),
    [chosen, setMode] = useState<Appearance>(),
    [front, setFront] = useState([...desktopApps.toReversed(), "hub"]),
    [spots, setSpots] = useState<Record<string, { x: number; y: number }>>({}),
    [moving, setMoving] = useState<Moving>(),
    [drag, setDrag] = useState<Drag>();
  const desk = useRef<HTMLDivElement>(null),
    itself = useRef<HTMLElement>(null),
    grip = useRef<{ x: number; y: number; more: [number, number] } | null>(
      null,
    ),
    dragged = useRef(false),
    landedRef = useRef<{ id: string; x: number; y: number }>(undefined);
  const mode = chosen ?? siteMode;
  const act = useCallback((what: Act) => {
    const when = Date.now();
    // Typing a name opens a phone's keyboard, which nobody asked for.
    const calm = what.do === "group" && matchMedia("(pointer: coarse)").matches;
    setHub((hub) => {
      const now = next(hub, what, when);
      return calm ? next(now, { do: "naming" }, when) : now;
    });
  }, []);
  const raise = (id: string) =>
    setFront((order) =>
      order.at(-1) === id
        ? order
        : [...order.filter((other) => other !== id), id],
    );
  const letGo = () => {
    grip.current = null;
    setMoving(undefined);
    setDrag(undefined);
  };

  /** Where the pointer is on the Board, if the Board is there. */
  const aimed = (e: PointerEvent, what: Omit<Drag, "x" | "y">) => {
    const field = itself.current!.querySelector("[data-field]");
    if (!field) return;
    const scroller = field.closest(".hb-scroll")!,
      room = scroller.getBoundingClientRect();
    // Near an edge, there's more that way.
    scroller.scrollTop +=
      (Math.max(0, e.clientY - room.bottom + 40) -
        Math.max(0, room.top + 40 - e.clientY)) *
      0.2;
    const { left, top } = field.getBoundingClientRect();
    return aim(hub, { ...what, x: e.clientX - left, y: e.clientY - top });
  };
  const join = (drag?: Drag) => {
    const onto = hub.pieces.find(({ id }) => id === drag?.onto);
    if (onto) act({ do: "group", app: drag!.app!, with: onto.apps[0] });
    return !!onto;
  };
  const far = (e: PointerEvent) =>
    dragged.current ||
    Math.hypot(e.clientX - grip.current!.x, e.clientY - grip.current!.y) >= 6;

  // These only run when something is moved, never while drawing.
  /* eslint-disable react-hooks/refs */
  /** For the windows on the desktop. */
  const windowHandles = (app: string) => ({
    onPointerDown: (e: PointerEvent<HTMLElement>) => {
      const at = e.target as HTMLElement;
      if (e.button || at.closest("[data-still]")) return;
      // On a narrow page the windows are in rows, and a finger scrolls.
      if (matchMedia("(max-width: 1000px)").matches) return;
      if (e.pointerType === "touch" && !at.closest("header")) return;
      const box = e.currentTarget.getBoundingClientRect();
      dragged.current = false;
      grip.current = {
        x: e.clientX,
        y: e.clientY,
        more: [e.clientX - box.left, e.clientY - box.top],
      };
      e.currentTarget.setPointerCapture(e.pointerId);
    },
    onPointerMove: (e: PointerEvent<HTMLElement>) => {
      if (!grip.current || !far(e)) return;
      dragged.current = true;
      const over =
        app !== "hub" &&
        !!document
          .elementFromPoint(e.clientX, e.clientY)
          ?.closest(".hub-win-hub") &&
        !!pieceOf(hub.pieces, app);
      if (over && hub.page !== "board") act({ do: "page", page: "board" });
      const { x, y, more } = grip.current;
      setMoving({
        app,
        x: e.clientX - x,
        y: e.clientY - y,
        held: `${more[0]}px ${more[1]}px`,
        over,
      });
      setDrag(over ? aimed(e, { app, window: true, grab: [0, 0] }) : undefined);
    },
    onPointerUp: (e: PointerEvent<HTMLElement>) => {
      const was = moving;
      letGo();
      if (!was) return;
      if (was.over) {
        if (join(drag)) {
          raise("hub");
          itself
            .current!.querySelector<HTMLElement>(".hb")!
            .focus({ preventScroll: true });
        }
        return;
      }
      // Somewhere else on the desktop: it stays there, within reach.
      const room = desk.current!.getBoundingClientRect(),
        win = e.currentTarget.closest(".hub-win")!.getBoundingClientRect(),
        spot = spots[app] ?? { x: 0, y: 0 };
      // What the system's bars take.
      const css = getComputedStyle(desk.current!),
        top = parseInt(css.getPropertyValue("--top")),
        bottom = parseInt(css.getPropertyValue("--bottom"));
      setSpots({
        ...spots,
        [app]: {
          x:
            spot.x +
            was.x +
            Math.min(0, room.right - win.right) +
            Math.max(0, room.left - win.left),
          y:
            spot.y +
            was.y +
            Math.min(0, room.bottom - bottom - win.bottom) +
            Math.max(0, room.top + top + 1 - win.top),
        },
      });
    },
    onPointerCancel: letGo,
  });
  /* eslint-enable react-hooks/refs */
  /** For what's on the hub's Board. */
  const handles: Handles = (what) => ({
    onPointerDown: (e) => {
      dragged.current = false;
      // A finger scrolls the Board. The menu groups things there.
      if (e.button || e.pointerType === "touch") return;
      const box = e.currentTarget.getBoundingClientRect();
      // An app on its own has a plate around it, with a row for a name.
      const crowd = e.currentTarget.closest("[data-crowd]");
      const [x, y] = what.app ? [crowd ? 11 : 0, 22] : [0, 0];
      grip.current = {
        x: e.clientX,
        y: e.clientY,
        more: [e.clientX - box.left + x, e.clientY - box.top + y],
      };
      e.currentTarget.setPointerCapture(e.pointerId);
    },
    onPointerMove: (e) => {
      if (!grip.current || !far(e)) return;
      dragged.current = true;
      setDrag(aimed(e, { ...what, grab: grip.current.more }));
    },
    onPointerUp: () => {
      const was = drag;
      letGo();
      if (!was || join(was)) return;
      const { app, group, slot, outside, x, y, grab } = was;
      landedRef.current = {
        id: (group ?? app)!,
        x: x - grab[0],
        y: y - grab[1],
      };
      const at: [number, number] | undefined = slot && [slot.x, slot.y];
      if (app && isGroup(pieceOf(hub.pieces, app)!)) {
        if (at || outside) act({ do: "out", app, at });
      } else if (at) act({ do: "move", id: (group ?? app)!, at });
    },
    onPointerCancel: letGo,
  });
  useEffect(() => {
    if (!moving && !drag && !picker) return;
    const stop = (e: globalThis.KeyboardEvent) => {
      if (e.key !== "Escape") return;
      letGo();
      setPicker(undefined);
    };
    addEventListener("keydown", stop);
    return () => removeEventListener("keydown", stop);
  }, [moving, drag, picker]);

  return (
    <div className="hub-demo">
      <div className="hub-desk" ref={desk} data-mode={mode}>
        <Wallpaper />
        <SystemBar
          open={["hub", ...desktopApps]}
          front={front.at(-1)!}
          raise={raise}
          mode={mode}
          flip={() => setMode(mode === "dark" ? "light" : "dark")}
        />
        {desktopApps.map((app) => {
          const pair = shownOn(hub, app),
            wanted = (pair && hub.modes[app]) ?? mode,
            theme = themeOf(pair?.[wanted] ?? own[app]),
            shows = nearest(theme, wanted),
            other = shows === "dark" ? "light" : "dark",
            // A theme with one mode has no other to show.
            stuck = pair && only(themeOf(pair[other])) === shows,
            move = moving?.app === app ? moving : undefined,
            spot = spots[app] ?? { x: 0, y: 0 };
          return (
            <section
              key={app}
              className="hub-win"
              data-app={app}
              data-front={front.at(-1) === app || undefined}
              data-theme-id={theme.id}
              data-shows={shows}
              data-moving={!!move || undefined}
              data-aiming={move?.over || undefined}
              aria-label={`${nameOf(app)}, in ${theme.name}`}
              style={
                {
                  ...sceneStyle(theme, shows),
                  zIndex: move ? 20 : front.indexOf(app) + 1,
                  "--x": `${spot.x + (move?.x ?? 0)}px`,
                  "--y": `${spot.y + (move?.y ?? 0)}px`,
                  transformOrigin: move?.held,
                  pointerEvents: move ? "none" : undefined,
                } as CSSProperties
              }
              onPointerDownCapture={() => raise(app)}
              {...windowHandles(app)}
            >
              <HubScene app={app} />
              <header>
                <AppLogo id={app} />
                <span>{nameOf(app)}</span>
                {pair && (
                  <button
                    data-still
                    disabled={stuck}
                    aria-label={`Make ${nameOf(app)} ${other}`}
                    title={
                      stuck
                        ? `${theme.name} is ${shows} only`
                        : `Make ${nameOf(app)} ${other}`
                    }
                    onClick={() =>
                      act({
                        do: "shows",
                        app,
                        mode: other === mode ? undefined : other,
                      })
                    }
                  >
                    {shows === "dark" ? <Moon size={14} /> : <Sun size={14} />}
                  </button>
                )}
                {findApp(app)!.plugin && pieceOf(hub.pieces, app) && (
                  <button
                    data-still
                    aria-label={`Pick a theme inside ${nameOf(app)}`}
                    title="Pick a theme"
                    aria-expanded={picker === app}
                    onClick={() => setPicker(picker === app ? undefined : app)}
                  >
                    <Palette size={14} />
                  </button>
                )}
                <WindowKeys />
              </header>
              {picker === app && (
                <div
                  className="hub-inside"
                  data-still
                  role="group"
                  aria-label={`Themes in ${nameOf(app)}`}
                >
                  {inside.map((choice) => (
                    <button
                      key={choice.id}
                      aria-pressed={theme.id === choice.id}
                      onClick={() =>
                        act({ do: "inside", app, theme: choice.id })
                      }
                    >
                      <ThemePreview size="chip" theme={choice} />
                      {choice.name}
                    </button>
                  ))}
                </div>
              )}
            </section>
          );
        })}
        <section
          ref={itself}
          className="hub-win hub-win-hub"
          aria-label="The hub"
          data-front={front.at(-1) === "hub" || undefined}
          data-moving={moving?.app === "hub" || undefined}
          style={
            {
              zIndex: front.indexOf("hub") + 1,
              "--x": `${(spots.hub?.x ?? 0) + (moving?.app === "hub" ? moving.x : 0)}px`,
              "--y": `${(spots.hub?.y ?? 0) + (moving?.app === "hub" ? moving.y : 0)}px`,
            } as CSSProperties
          }
          onPointerDownCapture={() => raise("hub")}
        >
          <header {...windowHandles("hub")}>
            <AppLogo id="websites" />
            <span>ThemeSpace hub</span>
            <WindowKeys />
          </header>
          <HubWindow
            hub={hub}
            act={act}
            system={mode}
            open={(app) => {
              raise(app);
              act({ do: "say", text: `Opening ${nameOf(app)}…` });
            }}
            drag={drag}
            handles={handles}
            dragged={() => dragged.current}
            landedRef={landedRef}
          />
        </section>
      </div>
      <div className="hub-tour" role="group" aria-label="What the hub does">
        {tour.map(({ page, inside, name, says }) => (
          <button
            key={name}
            aria-pressed={hub.page === page && picker === inside}
            onClick={() => {
              // Themes opens ready to put one on.
              if (page === "themes")
                act({ do: "set for", id: whoseOf(hub).id });
              else act({ do: "page", page });
              setPicker(inside);
              raise(inside ?? "hub");
              // The whole desktop: what changes is on both sides of it.
              desk.current?.scrollIntoView({ block: "nearest" });
            }}
          >
            <strong>{name}</strong>
            <span>{says}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
