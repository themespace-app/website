"use client";
import { presets } from "@core/theme";
import { useRef, useState, type KeyboardEvent, type PointerEvent } from "react";
import { findApp } from "@/lib/apps";
import { AppLogo } from "./app-logo";
import { ThemeHalf, halfColors } from "./theme-half";

type Group = { id: number; apps: string[]; theme: string };
const themes = [
  "tokyo-night",
  "catppuccin",
  "nord",
  "rose-pine",
  "orchid",
  "dracula",
].map((id) => {
  const theme = presets.find((t) => t.id === id)!;
  return { id, name: theme.name, halves: halfColors(theme) };
});
const start: Group[] = [
  { id: 1, apps: ["neovim", "tmux"], theme: "tokyo-night" },
  { id: 2, apps: ["ghostty"], theme: "nord" },
  { id: 3, apps: ["obsidian"], theme: "rose-pine" },
  { id: 4, apps: ["vesktop"], theme: "orchid" },
];
const nameOf = (id: string) => findApp(id)!.name;
/** As the hub names a group nobody has named. */
const groupName = ({ apps }: Group) =>
  apps.length > 2
    ? `${apps.slice(0, 2).map(nameOf).join(", ")} and ${apps.length - 2} more`
    : apps.map(nameOf).join(" and ");

/** Takes an app out of its group and puts it in another, or one of its own. */
function move(groups: Group[], app: string, to?: number): Group[] {
  const from = groups.find((g) => g.apps.includes(app))!;
  if (from.id === to || (to === undefined && from.apps.length === 1))
    return groups;
  const rest = groups.map((g) => ({
    ...g,
    apps:
      g.id === to ? [...g.apps, app] : g.apps.filter((other) => other !== app),
  }));
  return [
    ...rest.filter((g) => g.apps.length),
    ...(to === undefined
      ? [
          {
            id: Math.max(...groups.map((g) => g.id)) + 1,
            apps: [app],
            theme: from.theme,
          },
        ]
      : []),
  ];
}

/** The hub's board, to try. Nothing here reaches an app. */
export function HubBoard() {
  const [groups, setGroups] = useState(start),
    [chosen, setChosen] = useState(1),
    [drag, setDrag] = useState<{
      app: string;
      x: number;
      y: number;
      over?: number;
    }>(),
    [said, say] = useState("");
  const from = useRef<{ x: number; y: number } | null>(null);
  const current = groups.find((g) => g.id === chosen) ?? groups[0];

  function drop(app: string, to?: number) {
    const next = move(groups, app, to);
    if (next === groups) return;
    const group = next.find((g) => g.apps.includes(app))!;
    setGroups(next);
    setChosen(group.id);
    say(
      group.apps.length > 1
        ? `${groupName(group)} share a theme now.`
        : `${nameOf(app)} has its own theme now.`,
    );
  }
  /** The group under the pointer, null off the board. */
  const under = (event: PointerEvent) => {
    const at = document.elementFromPoint(event.clientX, event.clientY);
    if (!at?.closest(".hub-board")) return null;
    const group = at.closest<HTMLElement>("[data-group]");
    return group ? Number(group.dataset.group) : undefined;
  };
  function onKey(event: KeyboardEvent, group: Group, app: string) {
    const by =
      event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    if (!by) return;
    event.preventDefault();
    drop(app, groups[groups.indexOf(group) + by]?.id);
  }
  return (
    <div className="hub-try">
      <div className="hub-board">
        {groups.map((group) => (
          <div
            key={group.id}
            data-group={group.id}
            className="hub-group"
            data-chosen={group === current || undefined}
            data-over={
              (drag?.over === group.id && !group.apps.includes(drag.app)) ||
              undefined
            }
          >
            {group.apps.length > 1 && (
              <span className="hub-group-name">{groupName(group)}</span>
            )}
            {group.apps.map((app) => (
              <button
                key={app}
                className="hub-pin"
                aria-pressed={group === current}
                aria-label={`${nameOf(app)}, ${themes.find((t) => t.id === group.theme)!.name}. Left and right arrows move it to another group.`}
                style={
                  drag?.app === app
                    ? {
                        transform: `translate(${drag.x}px, ${drag.y}px) scale(0.75)`,
                        pointerEvents: "none",
                        zIndex: 2,
                        opacity: 0.8,
                      }
                    : undefined
                }
                onClick={() => setChosen(group.id)}
                onKeyDown={(e) => onKey(e, group, app)}
                onPointerDown={(e) => {
                  if (e.button) return;
                  from.current = { x: e.clientX, y: e.clientY };
                  e.currentTarget.setPointerCapture(e.pointerId);
                }}
                onPointerMove={(e) => {
                  if (!from.current) return;
                  const x = e.clientX - from.current.x,
                    y = e.clientY - from.current.y;
                  if (!drag && Math.hypot(x, y) < 5) return;
                  setDrag({ app, x, y, over: under(e) ?? undefined });
                }}
                onPointerUp={(e) => {
                  from.current = null;
                  if (!drag) return;
                  const to = under(e);
                  setDrag(undefined);
                  if (to !== null) drop(app, to);
                }}
                onPointerCancel={() => {
                  from.current = null;
                  setDrag(undefined);
                }}
              >
                <ThemeHalf
                  halves={themes.find((t) => t.id === group.theme)!.halves}
                />
                <span>
                  <AppLogo id={app} name={nameOf(app)} />
                  {nameOf(app)}
                </span>
              </button>
            ))}
          </div>
        ))}
      </div>
      <div className="hub-themes">
        <span>Theme for {groupName(current)}</span>
        <div role="group" aria-label={`Theme for ${groupName(current)}`}>
          {themes.map((theme) => (
            <button
              key={theme.id}
              className="half-card"
              aria-pressed={current.theme === theme.id}
              onClick={() => {
                setGroups(
                  groups.map((g) =>
                    g === current ? { ...g, theme: theme.id } : g,
                  ),
                );
                say(`${groupName(current)} wear ${theme.name}.`);
              }}
            >
              <ThemeHalf halves={theme.halves} />
              <span>{theme.name}</span>
            </button>
          ))}
        </div>
      </div>
      <span className="sr-only" role="status">
        {said}
      </span>
    </div>
  );
}
