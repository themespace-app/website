"use client";
import { presets, type Appearance } from "@core/theme";
import {
  Check,
  Circle,
  History,
  Layers3,
  LayoutDashboard,
  LayoutGrid,
  Link2,
  Moon,
  Palette,
  Redo2,
  Sun,
  SwatchBook,
  Undo2,
  Unlink2,
  X,
} from "lucide-react";
import {
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type KeyboardEvent,
  type PointerEvent,
} from "react";
import { findApp, hubApps } from "@/lib/apps";
import {
  accept,
  board,
  goTo,
  groupOf,
  groupTheme,
  lookIsOn,
  looks,
  move,
  pick,
  putOn,
  reject,
  start,
  wear,
  worn,
  type Demo,
  type Group,
  type Kind,
} from "@/lib/hub-demo";
import { AppLogo } from "./app-logo";
import { HubScene } from "./hub-scenes";
import { ThemePreview, ThemeTile } from "./theme-preview";
import { sceneStyle } from "./theme-scenes";

const windows = ["vesktop", "btop", "neovim", "ghostty", "obsidian"];
const themeOf = (id: string) => presets.find((theme) => theme.id === id)!;
const choices = [
  "tokyo-night",
  "catppuccin",
  "nord",
  "rose-pine",
  "orchid",
  "dracula",
  "comfy",
  "synthwave-84",
  "kanagawa",
].map(themeOf);
const nameOf = (id: string) => findApp(id)!.name;
/** As the hub names a group nobody has named. */
const names = (apps: string[]) =>
  apps.length > 2
    ? `${apps.slice(0, 2).map(nameOf).join(", ")} and ${apps.length - 2} more`
    : apps.map(nameOf).join(" and ");

type Tab = "board" | "themes" | "apps" | "looks" | "history";
const tabs = [
  { id: "board", label: "Board", Icon: LayoutDashboard },
  { id: "themes", label: "Themes", Icon: SwatchBook },
  { id: "apps", label: "Apps", Icon: LayoutGrid },
  { id: "looks", label: "Looks", Icon: Layers3 },
  { id: "history", label: "History", Icon: History },
] as const;
const kinds: Record<Kind, typeof Check> = {
  start: Circle,
  theme: Palette,
  together: Link2,
  apart: Unlink2,
  look: Layers3,
};
/** What the hub does, each shown on the desktop above. */
const tour: { tab: Tab; inside?: string; name: string; says: string }[] = [
  {
    tab: "board",
    name: "Group your apps",
    says: "Put them together, and they share one theme.",
  },
  {
    tab: "themes",
    name: "Try before you keep",
    says: "Your real apps show it at once. Accept it, or put it back.",
  },
  {
    tab: "board",
    inside: "neovim",
    name: "Pick inside an app",
    says: "Change it in Neovim, and the rest of its group follows.",
  },
  {
    tab: "looks",
    name: "Switch looks",
    says: "Save a whole setup, and bring it back in one click.",
  },
  {
    tab: "history",
    name: "Undo anything",
    says: "Go back to any step. Your settings files come back too.",
  },
  {
    tab: "apps",
    name: `Add any of ${hubApps.length} apps`,
    says: "It finds the ones you have. You choose which to add.",
  },
];

type Drag = {
  app: string;
  /** A window on the desktop, or a piece on the hub's Board. */
  from: "window" | "piece";
  x: number;
  y: number;
  /** The group under it, 0 for a new one, null off the hub. */
  over?: number | null;
  /** Where it's held, so it shrinks toward the pointer. */
  held: string;
};

/** A desktop with the hub on it, to try. Nothing here reaches a real app. */
export function HubDesktop({ siteMode }: { siteMode: Appearance }) {
  const [demo, setDemo] = useState(start),
    [tab, setTab] = useState<Tab>("board"),
    [chosen, setChosen] = useState(1),
    [picker, setPicker] = useState<string>(),
    [own, setMode] = useState<Appearance>(),
    [front, setFront] = useState([...windows, "hub"]),
    [spots, setSpots] = useState<Record<string, { x: number; y: number }>>({}),
    [drag, setDrag] = useState<Drag>(),
    [said, say] = useState("");
  const desk = useRef<HTMLDivElement>(null),
    hub = useRef<HTMLElement>(null),
    grip = useRef<{ x: number; y: number; held: string } | null>(null),
    dragged = useRef(false),
    held = useRef<string>(undefined);
  const mode = own ?? siteMode;
  const { groups, away } = board(demo),
    current = groups.find((group) => group.id === chosen) ?? groups[0];
  const waiting = groups.filter((group) => demo.waiting[group.id]);
  const change = (next: Demo, text: string) => {
    held.current = (document.activeElement as HTMLElement).dataset.piece ?? "";
    setDemo(next);
    say(text);
  };
  const raise = (id: string) =>
    setFront((order) =>
      order.at(-1) === id
        ? order
        : [...order.filter((other) => other !== id), id],
    );
  const join = (app: string, to?: number) => {
    const next = move(demo, app, to, names);
    if (next === demo) return;
    const group = groupOf(next, app)!;
    setChosen(group.id);
    raise("hub");
    change(
      next,
      group.apps.length > 1
        ? `${names(group.apps)} share a theme now.`
        : `${nameOf(app)} is on its own now.`,
    );
  };

  /** The group under the pointer, undefined on the rest of the hub, null off it. */
  const under = (event: PointerEvent) => {
    const at = document.elementFromPoint(event.clientX, event.clientY);
    if (!at?.closest(".hub-win-hub")) return null;
    const group = at.closest<HTMLElement>("[data-group]");
    return group ? Number(group.dataset.group) : undefined;
  };
  const handles = (app: string, from: Drag["from"]) => ({
    onPointerDown: (e: PointerEvent<HTMLElement>) => {
      dragged.current = false;
      const at = e.target as HTMLElement;
      if (e.button || at.closest("[data-still]")) return;
      if (from === "window") {
        // On a narrow page the windows are in rows, and a finger scrolls.
        if (matchMedia("(max-width: 1000px)").matches) return;
        if (e.pointerType === "touch" && !at.closest("header")) return;
      }
      const box = e.currentTarget.getBoundingClientRect();
      // Both only run when something is moved, never while drawing.
      // eslint-disable-next-line react-hooks/refs
      grip.current = {
        x: e.clientX,
        y: e.clientY,
        held: `${e.clientX - box.left}px ${e.clientY - box.top}px`,
      };
      e.currentTarget.setPointerCapture(e.pointerId);
    },
    onPointerMove: (e: PointerEvent<HTMLElement>) => {
      if (!grip.current) return;
      const x = e.clientX - grip.current.x,
        y = e.clientY - grip.current.y;
      if (!drag && Math.hypot(x, y) < 5) return;
      dragged.current = true;
      const over = app === "hub" ? null : under(e);
      if (from === "window" && over !== null && tab !== "board")
        setTab("board");
      setDrag({ app, from, x, y, over, held: grip.current.held });
    },
    onPointerUp: (e: PointerEvent<HTMLElement>) => {
      grip.current = null;
      if (!drag) return;
      const over = app === "hub" ? null : under(e);
      setDrag(undefined);
      if (from === "piece") {
        // eslint-disable-next-line react-hooks/refs
        if (over !== null) join(app, over);
        return;
      }
      if (over !== null && !groupOf(demo, app)) {
        join(app, over ?? current?.id);
        return;
      }
      if (over !== null) return;
      // Somewhere else on the desktop: it stays there, within reach.
      const room = desk.current!.getBoundingClientRect(),
        win = e.currentTarget.closest(".hub-win")!.getBoundingClientRect(),
        was = spots[app] ?? { x: 0, y: 0 };
      setSpots({
        ...spots,
        [app]: {
          x:
            was.x +
            drag.x +
            Math.min(0, room.right - win.right) +
            Math.max(0, room.left - win.left),
          y:
            was.y +
            drag.y +
            Math.min(0, room.bottom - win.bottom) +
            Math.max(0, room.top + 33 - win.top),
        },
      });
    },
    onPointerCancel: () => {
      grip.current = null;
      setDrag(undefined);
    },
  });
  // A button that's gone after a change leaves the keyboard nowhere.
  useEffect(() => {
    if (held.current === undefined || document.activeElement !== document.body)
      return;
    hub.current
      ?.querySelector<HTMLElement>(
        held.current ? `[data-piece="${held.current}"]` : "nav [aria-current]",
      )
      ?.focus({ preventScroll: true });
  }, [demo]);
  useEffect(() => {
    if (!drag && !picker) return;
    const stop = (e: globalThis.KeyboardEvent) => {
      if (e.key !== "Escape") return;
      grip.current = null;
      setDrag(undefined);
      setPicker(undefined);
    };
    addEventListener("keydown", stop);
    return () => removeEventListener("keydown", stop);
  }, [drag, picker]);

  const aimed =
    drag &&
    (drag.over === undefined && drag.from === "window"
      ? current?.id
      : drag.over);
  const onKey = (e: KeyboardEvent, group: Group, app: string) => {
    const by = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!by) return;
    e.preventDefault();
    join(app, groups[groups.indexOf(group) + by]?.id);
  };
  const tabBody = {
    board: () => (
      <>
        <div className="hub-pieces">
          {groups.map((group) => (
            <div
              key={group.id}
              data-group={group.id}
              className="hub-piece-group"
              data-over={
                (drag &&
                  aimed === group.id &&
                  !group.apps.includes(drag.app)) ||
                undefined
              }
            >
              {group.apps.length > 1 && <span>{names(group.apps)}</span>}
              <div>
                {group.apps.map((app) => (
                  <button
                    key={app}
                    className="hub-piece"
                    data-piece={app}
                    aria-label={`${nameOf(app)}, ${themeOf(groupTheme(demo, group)).name}. Opens its themes. Left and right arrows move it to another group.`}
                    style={
                      drag?.app === app && drag.from === "piece"
                        ? {
                            transform: `translate(${drag.x}px, ${drag.y}px)`,
                            pointerEvents: "none",
                            zIndex: 2,
                            opacity: 0.8,
                          }
                        : undefined
                    }
                    onClick={() => {
                      if (dragged.current) return;
                      setChosen(group.id);
                      setTab("themes");
                    }}
                    onKeyDown={(e) => onKey(e, group, app)}
                    {...handles(app, "piece")}
                  >
                    <ThemePreview
                      size="tile"
                      theme={themeOf(groupTheme(demo, group))}
                    />
                    <span>
                      <AppLogo id={app} />
                      {nameOf(app)}
                    </span>
                  </button>
                ))}
              </div>
            </div>
          ))}
          <div
            className="hub-new"
            data-group={0}
            data-over={(drag && aimed === 0) || undefined}
          >
            <span>New group</span>
            <button className="secondary-button" onClick={() => setTab("apps")}>
              Add an app
            </button>
          </div>
        </div>
        {Object.keys(away).length > 0 && (
          <p className="hub-hint">Drag a window here</p>
        )}
      </>
    ),
    themes: () => (
      <>
        <div className="hub-for" role="group" aria-label="Set for">
          {groups.map((group) => (
            <button
              key={group.id}
              aria-pressed={group === current}
              onClick={() => setChosen(group.id)}
              aria-label={names(group.apps)}
              title={names(group.apps)}
            >
              {group.apps.map((app) => (
                <AppLogo key={app} id={app} />
              ))}
            </button>
          ))}
        </div>
        <div className="hub-choices">
          {choices.map((theme) => (
            <ThemeTile
              key={theme.id}
              theme={theme}
              name={theme.name}
              on={groupTheme(demo, current) === theme.id}
              onClick={() =>
                change(
                  pick(demo, current, theme.id),
                  `${names(current.apps)}: trying ${theme.name}.`,
                )
              }
            />
          ))}
        </div>
      </>
    ),
    apps: () => (
      <ul className="hub-list">
        {windows.toSorted().map((app) => (
          <li key={app}>
            <AppLogo id={app} />
            <span>{nameOf(app)}</span>
            {app in away ? (
              <button
                className="primary-button"
                aria-label={`Add ${nameOf(app)}`}
                onClick={() => join(app, current?.id)}
              >
                Add
              </button>
            ) : (
              <small>
                <Check size={14} aria-hidden="true" />
                Added
              </small>
            )}
          </li>
        ))}
      </ul>
    ),
    looks: () => (
      <ul className="hub-list hub-looks">
        {looks.map((look) => (
          <li key={look.name}>
            <span>{look.name}</span>
            {look.sets.map((set) => (
              <ThemePreview
                key={set.theme}
                size="chip"
                theme={themeOf(set.theme)}
              />
            ))}
            {lookIsOn(demo, look) ? (
              <small>On now</small>
            ) : (
              <button
                className="secondary-button"
                aria-label={`Put on ${look.name}`}
                onClick={() => change(putOn(demo, look), `${look.name} is on.`)}
              >
                Put on
              </button>
            )}
          </li>
        ))}
      </ul>
    ),
    history: () => (
      <ol className="hub-steps">
        {demo.steps
          .map((step, i) => ({ step, i }))
          .toReversed()
          .map(({ step, i }) => {
            const Icon = kinds[step.kind];
            return (
              <li
                key={i}
                data-now={i === demo.at || undefined}
                data-undone={i > demo.at || undefined}
              >
                <Icon size={15} data-kind={step.kind} aria-hidden="true" />
                {step.kind !== "look" &&
                  step.apps.map((app) => <AppLogo key={app} id={app} />)}
                {step.theme ? (
                  <>
                    <ThemePreview size="chip" theme={themeOf(step.theme)} />
                    <span>{themeOf(step.theme).name}</span>
                  </>
                ) : (
                  <span>
                    {step.apps.length === 1 ? `${nameOf(step.apps[0])} ` : ""}
                    {step.text}
                  </span>
                )}
                {i === demo.at ? (
                  <small>Now</small>
                ) : (
                  <button
                    className="icon-button"
                    aria-label={
                      i > demo.at ? "Redo to here" : "Go back to here"
                    }
                    title={i > demo.at ? "Redo to here" : "Go back to here"}
                    onClick={() =>
                      change(goTo(demo, i), i > demo.at ? "Redone." : "Undone.")
                    }
                  >
                    {i > demo.at ? <Redo2 size={15} /> : <Undo2 size={15} />}
                  </button>
                )}
              </li>
            );
          })}
      </ol>
    ),
  }[tab];

  return (
    <div className="hub-demo">
      <div className="hub-desk" ref={desk} data-mode={mode}>
        <Hills />
        <div className="hub-desk-bar">
          <span>Saturday 20:14</span>
          <button
            className="icon-button"
            aria-label={`Switch the desktop to ${mode === "dark" ? "light" : "dark"}`}
            title={`Switch the desktop to ${mode === "dark" ? "light" : "dark"}`}
            onClick={() => setMode(mode === "dark" ? "light" : "dark")}
          >
            {mode === "dark" ? <Moon size={15} /> : <Sun size={15} />}
          </button>
        </div>
        {windows.map((app) => {
          const theme = themeOf(worn(demo, app)),
            group = groupOf(demo, app),
            moving = drag?.app === app && drag.from === "window",
            spot = spots[app] ?? { x: 0, y: 0 },
            aiming = moving && drag.over !== null && !group;
          return (
            <section
              key={app}
              className="hub-win"
              data-app={app}
              data-theme-id={theme.id}
              data-moving={moving || undefined}
              data-aiming={aiming || undefined}
              aria-label={`${nameOf(app)}, in ${theme.name}`}
              style={
                {
                  ...sceneStyle(theme, mode),
                  zIndex: moving ? 20 : front.indexOf(app) + 1,
                  "--x": `${spot.x + (moving ? drag.x : 0)}px`,
                  "--y": `${spot.y + (moving ? drag.y : 0)}px`,
                  transformOrigin: moving ? drag.held : undefined,
                  pointerEvents: moving ? "none" : undefined,
                } as CSSProperties
              }
              onPointerDownCapture={() => raise(app)}
              {...handles(app, "window")}
            >
              <HubScene app={app} />
              <header>
                <AppLogo id={app} />
                <span>{nameOf(app)}</span>
                {findApp(app)!.plugin && group && (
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
              </header>
              {picker === app && group && (
                <div
                  className="hub-inside"
                  data-still
                  role="group"
                  aria-label={`Themes in ${nameOf(app)}`}
                >
                  {choices.slice(0, 5).map((choice) => (
                    <button
                      key={choice.id}
                      aria-pressed={theme.id === choice.id}
                      onClick={() =>
                        change(
                          wear(demo, group, choice.id),
                          `${names(group.apps)} wear ${choice.name}.`,
                        )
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
          ref={hub}
          className="hub-win hub-win-hub"
          aria-label="The hub"
          data-over={
            (drag?.from === "window" && drag.over !== null) || undefined
          }
          data-moving={drag?.app === "hub" || undefined}
          style={
            {
              zIndex: front.indexOf("hub") + 1,
              "--x": `${(spots.hub?.x ?? 0) + (drag?.app === "hub" ? drag.x : 0)}px`,
              "--y": `${(spots.hub?.y ?? 0) + (drag?.app === "hub" ? drag.y : 0)}px`,
            } as CSSProperties
          }
          onPointerDownCapture={() => raise("hub")}
        >
          <header {...handles("hub", "window")}>
            <AppLogo id="websites" />
            <span>ThemeSpace</span>
          </header>
          <div className="hub-body">
            <nav aria-label="The hub's tabs">
              {tabs.map(({ id, label, Icon }) => (
                <button
                  key={id}
                  aria-current={tab === id || undefined}
                  onClick={() => setTab(id)}
                >
                  <Icon size={17} aria-hidden="true" />
                  {label}
                </button>
              ))}
            </nav>
            <div className="hub-tab" data-tab={tab}>
              <h2>{tabs.find(({ id }) => id === tab)!.label}</h2>
              {tabBody()}
            </div>
          </div>
          {waiting.length > 0 && (
            <div className="hub-waiting">
              {waiting.map((group) => (
                <span key={group.id}>
                  {group.apps.map((app) => (
                    <AppLogo key={app} id={app} />
                  ))}
                  <ThemePreview
                    size="chip"
                    theme={themeOf(demo.waiting[group.id])}
                  />
                </span>
              ))}
              <button
                className="secondary-button"
                onClick={() => change(reject(demo), "Put back.")}
              >
                <X size={14} aria-hidden="true" />
                Reject
              </button>
              <button
                className="primary-button"
                onClick={() => change(accept(demo), "Saved.")}
              >
                <Check size={14} aria-hidden="true" />
                Accept
              </button>
            </div>
          )}
        </section>
      </div>
      <div className="hub-tour" role="group" aria-label="What the hub does">
        {tour.map(({ tab: to, inside, name, says }) => (
          <button
            key={name}
            aria-pressed={tab === to && picker === inside}
            onClick={() => {
              setTab(to);
              setPicker(inside);
              if (inside) raise(inside);
              else raise("hub");
              // The whole desktop: what changes is on both sides of it.
              desk.current?.scrollIntoView({ block: "nearest" });
            }}
          >
            <strong>{name}</strong>
            <span>{says}</span>
          </button>
        ))}
      </div>
      <span className="sr-only" role="status">
        {said}
      </span>
    </div>
  );
}

/** The desktop's own picture: hills at dusk, or in the morning. */
function Hills() {
  return (
    <svg
      className="hub-hills"
      viewBox="0 0 1200 660"
      preserveAspectRatio="xMidYMax slice"
      aria-hidden="true"
    >
      <circle cx="250" cy="250" r="62" />
      <path d="M0 400C160 330 300 350 460 400S800 330 960 360s180 50 240 30v270H0Z" />
      <path d="M0 480c140-50 260-20 400 10s300-70 460-50 240 60 340 30v190H0Z" />
      <path d="M0 570c200-60 340-20 520 0s360-60 680-20v110H0Z" />
    </svg>
  );
}
