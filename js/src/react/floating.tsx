import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent, type PointerEvent } from "react";
import type { Shade } from "../core/draft";
import { roles } from "../core/draft";
import { circle } from "../core/preview";
import { Tool } from "./cards";
import type { Box } from "./drawn";
import { Colors, Details, Sample, SaveLine, titleOf, useSaving, useWearing } from "./editor";
import { Close, Create, Down, Expand, Inspect, Open, Shrink } from "./icons";
import { Picker, Uses } from "./inspector";
import { useBeforePaint, useSession, type Editing } from "./provider";

/** How much of the app's window the editor takes. */
type View = "corner" | "minimized" | "full";
/** Between the editor and the edges of the window, and across the circle. */
const margin = 16,
  across = 56;
const settling = "cubic-bezier(0.215, 0.61, 0.355, 1)";
const isStill = () => matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Making a theme over every page, while the app wears it. */
export function FloatingEditor({ editing }: { editing: Editing }) {
  useWearing(editing);
  const { say, stop, change } = useSession(),
    save = useSaving(editing);
  const [view, setView] = useState<View>("corner"),
    [moved, setMoved] = useState({ x: 0, y: 0 }),
    [picking, setPicking] = useState(false),
    [selected, setSelected] = useState<Shade>(),
    /** None until they've been looked for. */
    [uses, setUses] = useState<Box[]>();
  const layer = useRef<HTMLDivElement>(null),
    frame = useRef<HTMLFormElement>(null),
    pill = useRef<HTMLDivElement>(null),
    grabbed = useRef<{ x: number; y: number }>(null),
    before = useRef({ view, tall: across }),
    reveal = useRef<string>(null);

  // Over the app's own windows and menus, whatever its page does with layers.
  useBeforePaint(() => {
    const shown = layer.current!;
    shown.showPopover?.();
    frame.current!.querySelector<HTMLElement>("h3")!.focus();
    return () => shown.hidePopover?.();
  }, []);

  /** Keeps it where it was dragged, and in the window. */
  const within = ({ x, y }: { x: number; y: number }) => {
    const { offsetWidth, offsetHeight } = frame.current!;
    const room = (window: number, drawn: number) => Math.max(0, window - drawn - margin * 2);
    return {
      x: Math.min(0, Math.max(x, -room(innerWidth, offsetWidth))),
      y: Math.min(0, Math.max(y, -room(innerHeight, offsetHeight))),
    };
  };
  useEffect(() => {
    if (view !== "corner") return;
    const keep = () =>
      setMoved((old) => {
        const next = within(old);
        return next.x === old.x && next.y === old.y ? old : next;
      });
    const size = new ResizeObserver(keep);
    size.observe(frame.current!);
    window.addEventListener("resize", keep);
    return () => {
      size.disconnect();
      window.removeEventListener("resize", keep);
    };
  }, [view]);

  function go(next: View) {
    before.current = { view, tall: pill.current?.offsetHeight ?? across };
    setView(next);
    // The page covers what it outlined.
    if (next === "full") inspect(false);
  }
  // The whole editor, seen through an opening that grows from the circle or shrinks to it.
  useBeforePaint(() => {
    const { view: from, tall } = before.current,
      shown = frame.current!;
    if (from === view) return;
    // React 18 can't write this attribute.
    shown.toggleAttribute("inert", view === "minimized");
    const target = view === "minimized" ? pill.current : shown;
    target?.querySelector<HTMLElement>("[data-tsp-start]")?.focus();
    if (from === "full" || view === "full" || isStill()) return;
    const { offsetWidth: wide, offsetHeight: high } = shown;
    const small = {
      clipPath: `inset(${high - tall}px 0 0 ${wide - across}px round ${across / 2}px)`,
      transform: `translate(${-moved.x}px, ${-moved.y}px)`,
      visibility: "visible",
    };
    const radius = getComputedStyle(shown).borderRadius;
    const big = { clipPath: `inset(0 round ${radius})`, transform: "none", visibility: "visible" };
    const timing = { duration: 220, easing: settling };
    const grows = view === "corner";
    shown.animate(grows ? [small, big] : [big, small], timing);
    for (const part of shown.children) {
      const face = part.matches(".tsp-face");
      const ends = [{ opacity: face ? 1 : 0 }, { opacity: face ? 0 : 1 }];
      part.animate(grows ? ends : ends.reverse(), timing);
    }
    pill.current?.animate([{ opacity: 0 }, { opacity: 0 }], timing);
  }, [view]);

  function inspect(on: boolean) {
    setPicking(on);
    setSelected(undefined);
    setUses(undefined);
    // There has to be some app to point at.
    if (on && view === "full") go("corner");
  }
  function pick(shade: Shade) {
    reveal.current = shade.name;
    setPicking(false);
    setSelected(shade);
    setUses(undefined);
    if (roles.every((role) => role.key !== shade.name)) change(() => ({ advanced: true }));
    if (view !== "corner") go("corner");
  }
  useBeforePaint(() => {
    if (!reveal.current) return;
    const row = frame.current!.querySelector(`[data-shade="${reveal.current}"]`),
      list = row?.closest(".tsp-editing");
    reveal.current = null;
    if (!row || !list) return;
    const [line, shown] = [row.getBoundingClientRect(), list.getBoundingClientRect()];
    list.scrollTop += (line.top + line.bottom - shown.top - shown.bottom) / 2;
  });

  function close() {
    say(undefined);
    stop();
  }
  function drag(event: PointerEvent<HTMLElement>) {
    if (view !== "corner") return;
    if (event.type === "pointerdown") {
      if (event.button || (event.target as Element).closest("button")) return;
      event.currentTarget.setPointerCapture(event.pointerId);
      grabbed.current = { x: event.clientX - moved.x, y: event.clientY - moved.y };
    } else if (event.type !== "pointermove" || !event.buttons) {
      // Letting go outside the window isn't always reported.
      if (event.currentTarget.hasPointerCapture(event.pointerId))
        event.currentTarget.releasePointerCapture(event.pointerId);
      grabbed.current = null;
    } else if (grabbed.current)
      setMoved(
        within({ x: event.clientX - grabbed.current.x, y: event.clientY - grabbed.current.y }),
      );
  }
  /** While it covers the app, the keyboard stays in it. */
  function around(event: KeyboardEvent) {
    if (view !== "full" || event.key !== "Tab") return;
    const all = [...frame.current!.querySelectorAll<HTMLElement>("button, input")].filter(
      (el) => el.tabIndex >= 0 && !el.hidden,
    );
    const [out, back] = event.shiftKey ? [all[0], all.at(-1)!] : [all.at(-1)!, all[0]];
    const inside = all.includes(document.activeElement as HTMLElement);
    if (document.activeElement !== out && inside) return;
    event.preventDefault();
    back.focus();
  }

  const title = titleOf(editing),
    full = view === "full";
  // While it's being used, the inspector needs the room.
  const about = picking
    ? "Click something to find its color"
    : selected &&
      selected.label + (uses ? ` · ${uses.length === 1 ? "1 use" : `${uses.length} uses`}` : "");
  const face = (
    <>
      <i style={circle(editing.draft.theme, editing.appearance)} />
      <span>
        <Create />
      </span>
    </>
  );
  return (
    <div ref={layer} popover="manual" className="tsp-root tsp-over">
      {picking && <Picker layer={layer} onPick={pick} onStop={() => inspect(false)} />}
      {selected && !full && <Uses layer={layer} shade={selected} uses={uses} onChange={setUses} />}
      {view === "minimized" && (
        <Pill
          pill={pill}
          picking={picking}
          face={face}
          onOpen={() => go("corner")}
          onInspect={() => inspect(!picking)}
          onExpand={() => go("full")}
          onClose={close}
        />
      )}
      <form
        ref={frame}
        role="dialog"
        aria-label={title}
        aria-modal={full || undefined}
        className="tsp-frame"
        data-view={view}
        style={full ? undefined : { right: margin - moved.x, bottom: margin - moved.y }}
        onSubmit={save}
        onKeyDown={around}
      >
        <header
          className="tsp-row tsp-bar"
          onPointerDown={drag}
          onPointerMove={drag}
          onPointerUp={drag}
          onPointerCancel={drag}
        >
          <h3 tabIndex={-1} data-tsp-start hidden={!!about}>
            {title}
          </h3>
          <p role="status">{about}</p>
          <button
            type="button"
            className="tsp-tool tsp-named"
            aria-pressed={picking}
            aria-label={picking ? "Stop inspecting" : "Inspect"}
            title={picking ? "Go back to using the app" : "Pick a color from the app"}
            onClick={() => inspect(!picking)}
          >
            <Inspect />
            {picking ? "Stop" : "Inspect"}
          </button>
          <Tool hint="Minimize" onClick={() => go("minimized")}>
            <Down />
          </Tool>
          {full ? (
            <Tool hint="Back to the corner" onClick={() => go("corner")}>
              <Shrink />
            </Tool>
          ) : (
            <Tool hint="Expand" onClick={() => go("full")}>
              <Expand />
            </Tool>
          )}
          <Tool hint="Close" onClick={close}>
            <Close />
          </Tool>
        </header>
        <div className="tsp-editing">
          <div className="tsp-about">
            <Details editing={editing} />
            {full && <Sample />}
          </div>
          <Colors
            editing={editing}
            finding={
              full
                ? undefined
                : {
                    selected,
                    onSelect(shade) {
                      setPicking(false);
                      setUses(undefined);
                      setSelected(selected?.name === shade.name ? undefined : shade);
                    },
                  }
            }
          />
        </div>
        <footer>
          <SaveLine editing={editing} />
        </footer>
        <div className="tsp-face" aria-hidden>
          {face}
        </div>
      </form>
    </div>
  );
}

/**
 * The editor as a circle that opens it again. It stretches under the pointer, or for the
 * keyboard, to show the other buttons.
 */
function Pill({
  pill,
  picking,
  face,
  onOpen,
  onInspect,
  onExpand,
  onClose,
}: {
  pill: React.RefObject<HTMLDivElement | null>;
  picking: boolean;
  face: React.ReactNode;
  onOpen: () => void;
  onInspect: () => void;
  onExpand: () => void;
  onClose: () => void;
}) {
  const [hovered, setHovered] = useState(false),
    /** A tap stretched it, and it stays so until one lands elsewhere. */
    [tapped, setTapped] = useState(false),
    [focused, setFocused] = useState(false),
    [pointed, setPointed] = useState<string>();
  const finger = useRef(false);
  const open = hovered || tapped || focused || picking;
  useEffect(() => {
    const away = (event: Event) => {
      if (pill.current!.parentElement!.contains(event.target as Node)) return;
      setTapped(false);
      setHovered(false);
    };
    window.addEventListener("pointerdown", away, true);
    return () => window.removeEventListener("pointerdown", away, true);
  }, [pill]);
  // From the brush up.
  const spots = [
    { key: "open", name: "Open", Icon: Open, run: onOpen },
    {
      key: "inspect",
      name: picking ? "Stop inspecting" : "Inspect",
      Icon: Inspect,
      run: onInspect,
      on: picking,
    },
    { key: "expand", name: "Expand", Icon: Expand, run: onExpand },
    { key: "close", name: "Close", Icon: Close, run: onClose },
  ];
  return (
    <div className="tsp-minimized" data-open={open || undefined}>
      <div
        ref={pill}
        className="tsp-pill"
        style={{ "--tsp-spots": spots.length } as CSSProperties}
        onPointerEnter={(event) => setHovered(event.pointerType === "mouse")}
        onPointerLeave={(event) => event.pointerType === "mouse" && setHovered(false)}
        onPointerDown={(event) => (finger.current = event.pointerType !== "mouse")}
        onFocus={(event) => setFocused(event.target.matches(":focus-visible"))}
        onBlur={(event) =>
          !event.currentTarget.contains(event.relatedTarget) && setFocused(false)
        }
      >
        {/* The brush comes first for the keyboard, and stays under the pointer. */}
        <button
          type="button"
          className="tsp-brush"
          aria-label="Open theme editor"
          data-tsp-start
          onClick={(event) => {
            // A press of a key has no clicks to count.
            const tap = finger.current && event.detail > 0;
            if (tap && !open) setTapped(true);
            else onOpen();
          }}
        >
          {face}
        </button>
        {spots.map(({ key, name, Icon, run, on }) => (
          <button
            key={key}
            type="button"
            className="tsp-spot"
            aria-label={name}
            aria-pressed={key === "inspect" ? !!on : undefined}
            onPointerEnter={() => setPointed(key)}
            onPointerLeave={() => setPointed((now) => (now === key ? undefined : now))}
            onClick={run}
          >
            <Icon />
          </button>
        ))}
      </div>
      {/* Outside the pill, which hides what doesn't fit in it. Without a pointer to ask
          with, every button is named. */}
      {open &&
        spots.map(
          ({ key, name, run }, at) =>
            (tapped || focused || pointed === key) && (
              // A finger may land on the name instead.
              <span
                key={key}
                className="tsp-tag"
                style={{ "--tsp-at": at } as CSSProperties}
                aria-hidden
                onClick={run}
              >
                {name}
              </span>
            ),
        )}
    </div>
  );
}
