"use client";
import { useEffect, useRef, useState } from "react";
import type { Theme } from "@core/theme";
import { colors } from "@/lib/explore";
import {
  starName,
  tabs,
  widened,
  type Filters,
  type Tab,
} from "@/lib/hub-shelf";
import { Icon } from "./icons";
import { useMeasured, widthOf } from "./measure";
import { IconButton, Segment, useRoom } from "./parts";

const sides = [undefined, "light", "dark"] as const;
const names = { light: "Light", dark: "Dark" };
const signs = { light: "sun", dark: "moon" } as const;

/** The person's own, which are the first row where they don't all fit in one. */
const OWN = 4;
/** The tabs, with light or dark at their end. Two rows where they don't fit. */
export function Tabs({
  filters,
  room,
  open,
}: {
  filters: Filters;
  /** How wide they may be. Without it, they stay in one row. */
  room?: number;
  open: (tab: Tab) => void;
}) {
  useMeasured();
  const { ask } = useRoom(),
    isOnline = filters.tab === "Community";
  useEffect(() => {
    if (isOnline) ask();
  }, [isOnline, ask]);
  const wide = tabs.reduce(
    (sum, name) => sum + widthOf(name, 13.5, true) + 22,
    52,
  );
  const split = room !== undefined && wide > room;
  return (
    <div className="hb-tabs" data-split={split || undefined}>
      <Segment
        options={split ? tabs.slice(0, OWN) : tabs}
        now={filters.tab}
        pick={open}
      />
      <SideChoice />
      {split && (
        <Segment options={tabs.slice(OWN)} now={filters.tab} pick={open} />
      )}
    </div>
  );
}

/** Which side the lists look at. */
function SideChoice() {
  const { hub, act } = useRoom();
  const [open, setOpen] = useState(false);
  const at = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (!open) return;
    const outside = (e: Event) => {
      if (!at.current?.contains(e.target as Node)) setOpen(false);
    };
    addEventListener("pointerdown", outside, true);
    return () => removeEventListener("pointerdown", outside, true);
  }, [open]);
  const { side } = hub;
  return (
    <span
      ref={at}
      className="hb-side-choice"
      onKeyDown={(e) => {
        if (e.key !== "Escape" || !open) return;
        e.stopPropagation();
        setOpen(false);
        at.current!.querySelector("button")!.focus();
      }}
    >
      <button
        type="button"
        aria-expanded={open}
        aria-label={`Show: ${side ? names[side] : "All"}`}
        onClick={() => setOpen(!open)}
      >
        <Icon of={side ? signs[side] : "half"} />
        <Icon of="small down" />
      </button>
      {open && (
        <span>
          {sides.map((one) => {
            const name = one ? names[one] : "All";
            return (
              <button
                key={name}
                type="button"
                aria-label={`Show ${name}`}
                aria-pressed={one === side}
                onClick={() => {
                  setOpen(false);
                  act({ do: "side", side: one });
                }}
              >
                <Icon of={one ? signs[one] : "half"} />
                <span>{name}</span>
                {one === side && <Icon of="check" />}
              </button>
            );
          })}
        </span>
      )}
    </span>
  );
}

/** A row of colors to choose from. */
export function Dots({
  filters,
  change,
}: {
  filters: Filters;
  change: (filters: Filters) => void;
}) {
  return (
    <div className="hb-dots" data-chosen={!!filters.color || undefined}>
      {colors.map(({ id, label, swatch }) => (
        <button
          key={id}
          type="button"
          aria-label={label}
          title={label}
          aria-pressed={filters.color === id}
          onClick={() =>
            change(
              widened({
                ...filters,
                color: filters.color === id ? undefined : id,
              }),
            )
          }
        >
          <i style={{ background: swatch }} />
        </button>
      ))}
    </div>
  );
}

/** What another tab, or the way back to it, changes. */
export const opened = (
  filters: Filters,
  tab: Tab,
  favorites: string[],
  collection?: string,
): Filters => ({ ...filters, tab, collection, starred: favorites });

export function Star({
  theme,
  className,
}: {
  theme: Theme;
  className?: string;
}) {
  const { hub, act } = useRoom();
  const on = hub.favorites.includes(theme.id);
  return (
    <IconButton
      of={on ? "starred" : "star"}
      name={starName(theme, on)}
      className={`hb-icon-button hb-star ${className ?? ""}`}
      data-on={on || undefined}
      onClick={(e) => {
        e.stopPropagation();
        act({ do: "star", theme: theme.id });
      }}
    />
  );
}
