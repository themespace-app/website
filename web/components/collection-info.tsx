"use client";
import * as Popover from "@radix-ui/react-popover";
import { Info } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { creditsOf, type Item } from "@/lib/explore";
import { Out } from "./app-setup";

/** Who made a collection and under which license, on hover, a tap or a key. */
export function CollectionInfo({
  name,
  items,
}: {
  name: string;
  items: Item[];
}) {
  const [open, setOpen] = useState(false),
    timer = useRef<ReturnType<typeof setTimeout>>(undefined),
    // A click keeps it open when the pointer leaves.
    kept = useRef(false);
  useEffect(() => () => clearTimeout(timer.current), []);
  const over = {
    onPointerEnter: (e: React.PointerEvent) => {
      if (e.pointerType !== "mouse") return;
      clearTimeout(timer.current);
      if (!open) kept.current = false;
      setOpen(true);
    },
    onPointerLeave: (e: React.PointerEvent) => {
      if (e.pointerType !== "mouse" || kept.current) return;
      timer.current = setTimeout(() => setOpen(false), 200);
    },
  };
  const { by, license, licenseUrl, source, url, note, part } = creditsOf(
    name,
    items,
  );
  return (
    <Popover.Root
      open={open}
      onOpenChange={(next) => {
        if (next) kept.current = true;
        setOpen(next);
      }}
    >
      <Popover.Trigger asChild>
        <button
          className="explore-info"
          aria-label={`Credits and license of ${name}`}
          {...over}
          onClick={(e) => {
            if (!open || kept.current) return;
            e.preventDefault();
            kept.current = true;
          }}
        >
          <Info size={15} aria-hidden="true" />
        </button>
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          className="collection-info"
          align="start"
          sideOffset={6}
          collisionPadding={12}
          aria-label={`Credits of ${name}`}
          onOpenAutoFocus={(e) => {
            if (!kept.current) e.preventDefault();
          }}
          onCloseAutoFocus={(e) => {
            if (!kept.current) e.preventDefault();
          }}
          {...over}
        >
          <strong>{name}</strong>
          {note && <p>{note}</p>}
          <dl>
            {by && (
              <div>
                <dt>Made by</dt>
                <dd>{by}</dd>
              </div>
            )}
            {license && (
              <div>
                <dt>License</dt>
                <dd>
                  {licenseUrl ? (
                    <Out href={licenseUrl}>{license}</Out>
                  ) : (
                    license
                  )}
                </dd>
              </div>
            )}
            {source && url && (
              <div>
                <dt>From</dt>
                <dd>
                  <Out href={url}>{source}</Out>
                  {part}
                </dd>
              </div>
            )}
          </dl>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
