"use client";
import * as Popover from "@radix-ui/react-popover";
import { ChevronDown, GripVertical } from "lucide-react";
import { useState } from "react";
import { ways, type Way } from "@/lib/apps";

const nameOf = (id: Way) => ways.find((way) => way.id === id)!.label;
/** A row's height, which the style sheet has too. */
const row = 40;
const moved = (order: Way[], from: number, to: number) => {
  const next = order.toSpliced(from, 1);
  return next.toSpliced(to, 0, order[from]);
};

/** Which way to use first, second and third: dragged, or moved with the arrow keys. */
export function WayOrder({
  order,
  onChange,
}: {
  order: Way[];
  onChange: (order: Way[]) => void;
}) {
  const [drag, setDrag] = useState<{ id: Way; from: number; by: number }>();
  const [said, setSaid] = useState("");
  const last = order.length - 1;
  const inside = (place: number) => Math.min(last, Math.max(0, place));
  const over = drag && inside(drag.from + Math.round(drag.by / row));
  // Where each would be if it was let go now.
  const shown = drag ? moved(order, drag.from, over!) : order;
  const move = (from: number, to: number) => {
    if (from === to) return;
    onChange(moved(order, from, to));
    setSaid(`${nameOf(order[from])} is number ${to + 1}`);
  };
  return (
    <Popover.Root onOpenChange={() => setDrag(undefined)}>
      <Popover.Trigger
        className="app-select-trigger"
        aria-label={`Preference: ${order.map(nameOf).join(", then ")}`}
      >
        <span>{order.map(nameOf).join(" › ")}</span>
        <ChevronDown size={14} aria-hidden="true" />
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          className="app-select-content way-order"
          align="start"
          sideOffset={6}
          collisionPadding={12}
          aria-label="Preference"
        >
          <p>Drag your favorite to the top</p>
          <ol style={{ height: order.length * row }}>
            {/* Always in the same order here, so they slide instead of jump. */}
            {ways
              .filter(({ id }) => order.includes(id))
              .map(({ id, label }) => {
                const at = order.indexOf(id),
                  place = shown.indexOf(id),
                  held = drag?.id === id;
                return (
                  <li
                    key={id}
                    data-held={held || undefined}
                    style={{
                      transform: `translateY(${
                        held
                          ? Math.min(
                              last * row,
                              Math.max(0, at * row + drag.by),
                            )
                          : place * row
                      }px)`,
                    }}
                  >
                    <button
                      aria-label={`${label}, number ${at + 1} of ${order.length}. Move it with the up and down arrow keys.`}
                      onKeyDown={(e) => {
                        const by = { ArrowUp: -1, ArrowDown: 1 }[e.key];
                        if (!by) return;
                        e.preventDefault();
                        move(at, inside(at + by));
                      }}
                      onPointerDown={(e) => {
                        if (e.button) return;
                        e.currentTarget.setPointerCapture(e.pointerId);
                        const start = e.clientY;
                        setDrag({ id, from: at, by: 0 });
                        e.currentTarget.onpointermove = (m) =>
                          setDrag({ id, from: at, by: m.clientY - start });
                      }}
                      onPointerUp={(e) => {
                        e.currentTarget.onpointermove = null;
                        if (drag) move(drag.from, over!);
                        setDrag(undefined);
                      }}
                      onPointerCancel={(e) => {
                        e.currentTarget.onpointermove = null;
                        setDrag(undefined);
                      }}
                    >
                      <i>{place + 1}</i>
                      {label}
                      <GripVertical size={16} aria-hidden="true" />
                    </button>
                  </li>
                );
              })}
          </ol>
          <span className="sr-only" role="status">
            {said}
          </span>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
