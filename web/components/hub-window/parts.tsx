"use client";
import type { Appearance, Theme } from "@core/theme";
import {
  createContext,
  useContext,
  useEffect,
  useLayoutEffect,
  useRef,
  type ButtonHTMLAttributes,
  type CSSProperties,
  type KeyboardEvent as ReactKeyboardEvent,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";
import type { Act, Hub, Pair } from "@/lib/hub-demo";
import { colorsOf, themeOf } from "@/lib/hub-themes";
import type { Community } from "@/lib/hub-shelf";
import { logos } from "@/lib/logos";
import { Icon, type IconName } from "./icons";

/** What every part of the hub's window needs. */
export type Room = {
  hub: Hub;
  act: (what: Act) => void;
  /** What the hub is in now. */
  mode: Appearance;
  /** The page's size, beside the sidebar. */
  width: number;
  height: number;
  /** How much of the page's foot the dock covers. */
  covered: number;
  /** The hub's window, which menus stay inside. */
  root: HTMLElement | null;
  /** Every theme there is, once they're here. */
  themes: Theme[];
  /** Opens an app: here that's its window on the desktop. */
  open: (app: string) => void;
  /** Gets the rest of the themes. */
  load: () => Promise<void>;
  /** What people published, once its tab asked for it. */
  community: Community;
  /** Asks for it, also again. */
  ask: () => void;
};
const RoomContext = createContext<Room | null>(null);
export const RoomProvider = RoomContext.Provider;
export const useRoom = () => useContext(RoomContext)!;

type Press = ButtonHTMLAttributes<HTMLButtonElement>;

export function Key({
  text,
  name,
  kind = "plain",
  children,
  ...rest
}: Press & {
  text: string;
  /** Says what it does when the text alone doesn't. */
  name?: string;
  kind?: "plain" | "accent" | "on" | "faint";
}) {
  return (
    <button
      type="button"
      className="hb-key"
      data-kind={kind}
      disabled={kind === "faint"}
      aria-label={name && name !== text ? name : undefined}
      {...rest}
    >
      <span>
        <span>{text}</span>
        {children}
      </span>
    </button>
  );
}

export function IconButton({
  of,
  name,
  ...rest
}: Press & { of: IconName; name: string }) {
  return (
    <button
      type="button"
      className="hb-icon-button"
      aria-label={name}
      title={name}
      {...rest}
    >
      <Icon of={of} />
    </button>
  );
}

/** One of a few to choose from. */
export function Segment<T extends string>({
  options,
  now,
  pick,
  style,
}: {
  options: readonly T[];
  now: T;
  pick: (option: T) => void;
  style?: CSSProperties;
}) {
  return (
    <div className="hb-segment" style={style}>
      {options.map((option) => (
        <button
          key={option}
          type="button"
          aria-pressed={option === now}
          onClick={() => pick(option)}
        >
          {option}
        </button>
      ))}
    </div>
  );
}

function bars(theme: Theme, mode: Appearance) {
  const c = colorsOf(theme, mode);
  return {
    "--at": c.background,
    "--one": c.foreground,
    "--two": c.muted,
    "--three": c.accent,
  } as CSSProperties;
}
/** One theme in one mode, as bars. */
export function Half({ theme, mode }: { theme: Theme; mode: Appearance }) {
  return (
    <span className="hb-half" style={bars(theme, mode)}>
      <i />
      <i />
      <i />
    </span>
  );
}
/** What an app looks like in light, on the left, and in dark. */
export function Tile({
  wears,
  mode,
  height,
  width,
  style,
  children,
}: {
  /** Without one it has its own theme, and nobody knows that. */
  wears?: Pair;
  /** Only this half. */
  mode?: Appearance;
  height: number;
  width?: number | string;
  style?: CSSProperties;
  children?: ReactNode;
}) {
  const much = Math.min(1, height / 74);
  return (
    <span
      className="hb-tile"
      data-bare={!wears || undefined}
      aria-hidden="true"
      style={
        {
          "--bar": `${Math.max(2.5, 5 * much)}px`,
          "--big": `${Math.max(2.5, 13 * much)}px`,
          "--round": height < 44.4 ? "6px" : undefined,
          height,
          width,
          ...style,
        } as CSSProperties
      }
    >
      {!wears ? (
        <span className="hb-half">
          <i />
          <i />
          <i />
        </span>
      ) : mode ? (
        <Half theme={themeOf(wears[mode])} mode={mode} />
      ) : (
        <>
          <Half theme={themeOf(wears.light)} mode="light" />
          <Half theme={themeOf(wears.dark)} mode="dark" />
        </>
      )}
      {children}
    </span>
  );
}

/** An app's own logo. */
export function Badge({ app, size }: { app: string; size: number }) {
  const { name, dark } = logos[app === "hub" ? "websites" : app];
  return (
    // eslint-disable-next-line @next/next/no-img-element
    <img
      className="hb-badge"
      src={`/logos/${name}`}
      alt=""
      width={size}
      height={size}
      draggable={false}
      data-dark={dark || undefined}
    />
  );
}

/** What scrolls. Its edges fade where there's more that way. */
export function Scroll({
  className,
  children,
}: {
  className?: string;
  children: ReactNode;
}) {
  const room = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const it = room.current!;
    const look = () => {
      const { scrollTop, clientHeight, scrollHeight } = it;
      const around = it.parentElement!.dataset;
      around.above = `${scrollTop > 1}`;
      around.below = `${scrollTop + clientHeight < scrollHeight - 1}`;
    };
    const watch = new ResizeObserver(look);
    watch.observe(it);
    for (const child of it.children) watch.observe(child);
    look();
    it.addEventListener("scroll", look, { passive: true });
    return () => {
      watch.disconnect();
      it.removeEventListener("scroll", look);
    };
  });
  return (
    <div className="hb-scroller">
      <div className={`hb-scroll ${className ?? ""}`} ref={room}>
        {children}
      </div>
    </div>
  );
}

/** Something beside what was clicked. It stays inside the hub's window. */
export function Popup({
  by,
  close,
  label,
  className,
  role = "menu",
  foot = 0,
  children,
}: {
  by: HTMLElement;
  close: () => void;
  label: string;
  className?: string;
  role?: string;
  /** What to leave in sight under it. */
  foot?: number;
  children: ReactNode;
}) {
  const { root } = useRoom();
  const popup = useRef<HTMLDivElement>(null);
  // Beside it, so it stays in sight, and it grows when a line opens.
  useLayoutEffect(() => {
    const it = popup.current!;
    const place = () => {
      const room = root!.getBoundingClientRect(),
        from = by.getBoundingClientRect();
      const [w, h] = [it.offsetWidth, it.offsetHeight];
      const right = from.right - room.left + 6,
        left = from.left - room.left - 6 - w;
      const x =
        right + w <= room.width ? right : left >= 0 ? left : room.width - w;
      const y = Math.min(from.top - room.top, room.height - h - foot);
      it.style.translate = `${Math.max(0, x)}px ${Math.max(0, y)}px`;
    };
    place();
    const watch = new ResizeObserver(place);
    watch.observe(it);
    it.querySelector<HTMLElement>("button:not(:disabled)")?.focus({
      preventScroll: true,
    });
    return () => {
      watch.disconnect();
      if (it.contains(document.activeElement))
        (by.isConnected ? by : root!).focus({ preventScroll: true });
    };
  }, [by, root, foot]);
  useEffect(() => {
    const outside = (e: Event) => {
      const at = e.target as Node;
      if (!popup.current?.contains(at) && !by.contains(at)) close();
    };
    addEventListener("pointerdown", outside, true);
    return () => removeEventListener("pointerdown", outside, true);
  }, [by, close]);
  const onKeyDown = (e: ReactKeyboardEvent) => {
    e.stopPropagation();
    if (e.key === "Escape" || e.key === "Tab") {
      e.preventDefault();
      close();
      by.focus({ preventScroll: true });
      return;
    }
    const by_ = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (!by_) return;
    e.preventDefault();
    const all = [
      ...popup.current!.querySelectorAll<HTMLElement>("button:not(:disabled)"),
    ];
    const now = all.indexOf(document.activeElement as HTMLElement);
    all.at((now + by_) % all.length)?.focus();
  };
  return createPortal(
    <div
      ref={popup}
      className={`hb-popup ${className ?? ""}`}
      role={role}
      aria-label={label}
      onKeyDown={onKeyDown}
      // What's under it isn't clicked too: React sends these up to its parent.
      onClick={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
      onContextMenu={(e) => {
        e.preventDefault();
        e.stopPropagation();
      }}
    >
      {children}
    </div>,
    root!,
  );
}

/** A line in a menu. */
export function Row({
  sign,
  text,
  end,
  can = true,
  children,
  ...rest
}: Omit<Press, "disabled"> & {
  sign?: IconName;
  text: string;
  end?: ReactNode;
  can?: boolean;
}) {
  return (
    <button
      type="button"
      role="menuitem"
      className="hb-row"
      disabled={!can}
      {...rest}
    >
      {sign && <Icon of={sign} />}
      {children}
      <span>{text}</span>
      {end && <small>{end}</small>}
    </button>
  );
}
