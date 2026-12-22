import { Fragment, useEffect, useId, useRef, type KeyboardEvent, type ReactNode } from "react";

export type MenuItem = {
  label: string;
  /** Without it, it's only words. */
  run?: () => void;
  danger?: boolean;
  disabled?: boolean;
  /** A line above it. */
  apart?: boolean;
};

/** A button with a menu. The browser's popover keeps it above everything and closes it. */
export function Menu({
  label,
  hint,
  className = "tsp-tool",
  items,
  children,
}: {
  label: string;
  hint: string;
  className?: string;
  items: MenuItem[];
  children: ReactNode;
}) {
  const id = useId(),
    button = useRef<HTMLButtonElement>(null),
    menu = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const [trigger, list] = [button.current!, menu.current!];
    // React 18 and 19 spell this attribute differently.
    trigger.setAttribute("popovertarget", id);
    const place = () => {
      const at = trigger.getBoundingClientRect(),
        page = document.documentElement.clientWidth,
        below = innerHeight - at.bottom > 240;
      Object.assign(list.style, {
        right: `${Math.max(8, Math.min(page - at.right, page - list.offsetWidth - 8))}px`,
        top: below ? `${at.bottom + 4}px` : "auto",
        bottom: below ? "auto" : `${innerHeight - at.top + 4}px`,
      });
    };
    const toggle = (event: Event) => {
      const open = (event as ToggleEvent).newState === "open";
      trigger.setAttribute("aria-expanded", String(open));
      for (const moved of ["scroll", "resize"])
        window[open ? "addEventListener" : "removeEventListener"](moved, place, true);
      // Its width isn't known until it's open, just before it's drawn.
      if (open) requestAnimationFrame(place);
    };
    const focus = (event: Event) => {
      if ((event as ToggleEvent).newState !== "open") return;
      list.querySelector<HTMLElement>("button:enabled")?.focus({ preventScroll: true });
    };
    list.addEventListener("beforetoggle", toggle);
    list.addEventListener("toggle", focus);
    return () => {
      list.removeEventListener("beforetoggle", toggle);
      list.removeEventListener("toggle", focus);
      for (const moved of ["scroll", "resize"]) window.removeEventListener(moved, place, true);
    };
  }, [id]);
  function move(event: KeyboardEvent) {
    const all = [...menu.current!.querySelectorAll<HTMLElement>("button:enabled")],
      now = all.indexOf(document.activeElement as HTMLElement);
    const next = {
      ArrowDown: (now + 1) % all.length,
      ArrowUp: (now - 1 + all.length) % all.length,
      Home: 0,
      End: all.length - 1,
    }[event.key];
    if (next === undefined) {
      if (event.key === "Tab") menu.current!.hidePopover();
      return;
    }
    event.preventDefault();
    all[next].focus();
  }
  return (
    <>
      <button
        ref={button}
        type="button"
        className={className}
        title={hint}
        aria-label={label}
        aria-haspopup="menu"
        aria-expanded="false"
      >
        {children}
      </button>
      <div ref={menu} id={id} popover="auto" role="menu" aria-label={label} className="tsp-menu" onKeyDown={move}>
        {items.map((item) => (
          <Fragment key={item.label}>
            {item.apart && <hr />}
            {item.run ? (
              <button
                type="button"
                role="menuitem"
                tabIndex={-1}
                disabled={item.disabled}
                className={item.danger ? "tsp-danger" : undefined}
                onClick={() => {
                  menu.current!.hidePopover();
                  item.run!();
                }}
              >
                {item.label}
              </button>
            ) : (
              <p>{item.label}</p>
            )}
          </Fragment>
        ))}
      </div>
    </>
  );
}
