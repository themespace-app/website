import { useEffect, useRef, useState, type CSSProperties, type RefObject } from "react";
import { resolve } from "../../../web/lib/theme";
import { worn } from "../core/controls";
import type { Shade } from "../core/draft";
import { nearest } from "../core/settings";
import type { ThemeStore } from "../core/store";
import { Drawn, type Box, type Thing } from "./drawn";
import { useStore } from "./provider";

type Layer = RefObject<HTMLElement | null>;

/** What the page looks like now, in the colours it's wearing. */
function look(store: ThemeStore, layer: Layer) {
  const appearance = store.appearance(),
    theme = worn(store.worn(), appearance);
  return new Drawn(resolve(theme, nearest(theme, appearance)), layer.current);
}

/** Runs again whenever the page may look different, and no more than it can keep up with. */
function useWatching(layer: Layer, read: () => void, about: unknown) {
  const latest = useRef(read);
  latest.current = read;
  useEffect(() => {
    let waiting: number | undefined,
      cost = 0,
      here = true;
    const run = () => {
      if (!here) return;
      const start = performance.now();
      latest.current();
      cost = performance.now() - start;
      waiting = undefined;
    };
    const soon = () => {
      waiting ??= window.setTimeout(() => requestAnimationFrame(run), Math.min(500, cost * 4));
    };
    const changes = new MutationObserver((all) => {
      // Outlining something isn't a change to the page.
      if (all.some(({ target }) => !layer.current?.contains(target))) soon();
    });
    changes.observe(document.documentElement, {
      subtree: true,
      childList: true,
      attributes: true,
      characterData: true,
    });
    const events = ["scroll", "resize", "transitionend", "animationend", "input"];
    for (const event of events) window.addEventListener(event, soon, true);
    run();
    return () => {
      changes.disconnect();
      for (const event of events) window.removeEventListener(event, soon, true);
      here = false;
    };
  }, [layer, about]);
}

const place = ({ left, top, right, bottom }: Box): CSSProperties => ({
  left,
  top,
  width: right - left,
  height: bottom - top,
});

/** Outlines every place the app uses a colour. */
export function Uses({
  layer,
  shade,
  uses,
  onChange,
}: {
  layer: Layer;
  shade: Shade;
  uses?: Box[];
  onChange: (uses: Box[]) => void;
}) {
  const store = useStore();
  useWatching(
    layer,
    () => {
      const next = look(store, layer).uses(shade);
      if (JSON.stringify(next) !== JSON.stringify(uses)) onChange(next);
    },
    shade.name,
  );
  return (
    <div className="tsp-marks" aria-hidden>
      {uses?.map((box, i) => (
        <i key={i} style={place(box)} />
      ))}
    </div>
  );
}

/**
 * Over the app and under the editor: outlines what's under the pointer and names its
 * colour. What someone does here doesn't reach the app, apart from scrolling.
 */
export function Picker({
  layer,
  onPick,
  onStop,
}: {
  layer: Layer;
  onPick: (shade: Shade) => void;
  onStop: () => void;
}) {
  const store = useStore(),
    cover = useRef<HTMLDivElement>(null),
    at = useRef<{ x: number; y: number }>(null),
    [found, setFound] = useState<Thing & { x: number; y: number }>();
  const read = () => {
    const thing = at.current && look(store, layer).under(at.current.x, at.current.y);
    setFound(thing ? { ...thing, ...at.current! } : undefined);
    return thing;
  };
  useWatching(layer, read, undefined);

  const stop = useRef(onStop);
  stop.current = onStop;
  useEffect(() => {
    const escape = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      // The app's own window stays open.
      event.preventDefault();
      event.stopImmediatePropagation();
      stop.current();
    };
    // The page scrolls by itself, but a list on it doesn't know the wheel is over it.
    const scroll = (event: WheelEvent) => {
      const under = document
        .elementsFromPoint(event.clientX, event.clientY)
        .find((el) => !layer.current?.contains(el));
      const scale = event.deltaMode ? 16 : 1;
      for (let el = under; el && el !== document.body; el = el.parentElement ?? undefined) {
        const { overflowX, overflowY } = getComputedStyle(el),
          was = [el.scrollLeft, el.scrollTop];
        if (/auto|scroll/.test(overflowX)) el.scrollLeft += event.deltaX * scale;
        if (/auto|scroll/.test(overflowY)) el.scrollTop += event.deltaY * scale;
        if (el.scrollLeft === was[0] && el.scrollTop === was[1]) continue;
        event.preventDefault();
        return;
      }
    };
    const shown = cover.current!;
    window.addEventListener("keydown", escape, true);
    shown.addEventListener("wheel", scroll, { passive: false });
    return () => {
      window.removeEventListener("keydown", escape, true);
      shown.removeEventListener("wheel", scroll);
    };
  }, [layer]);

  let name: CSSProperties | undefined;
  if (found) {
    const { box, x, y } = found;
    // Something large is named at the pointer, where they're looking.
    if (box.bottom - box.top > 120) name = { left: x + 14, top: y + 18 };
    else if (box.top > 40) name = { left: box.left, bottom: innerHeight - box.top + 4 };
    else name = { left: box.left, top: box.bottom + 4 };
    name.left = Math.max(4, Math.min(Number(name.left), innerWidth - 170));
    if (name.top !== undefined) name.top = Math.min(Number(name.top), innerHeight - 40);
  }
  return (
    <div
      ref={cover}
      className="tsp-marks tsp-picking"
      onPointerMove={(event) => {
        at.current = { x: event.clientX, y: event.clientY };
        read();
      }}
      onPointerLeave={() => {
        at.current = null;
        setFound(undefined);
      }}
      onClick={(event) => {
        at.current = { x: event.clientX, y: event.clientY };
        // Something that isn't from the theme leaves them choosing.
        const thing = read();
        if (thing?.shade) onPick(thing.shade);
      }}
    >
      {found && (
        <>
          <i style={place(found.box)} />
          <span role="status" style={name}>
            {found.shade?.label ?? "Not from the theme"}
          </span>
        </>
      )}
    </div>
  );
}
