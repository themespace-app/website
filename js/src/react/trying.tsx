import { useRef } from "react";
import { adopt, type Added } from "../core/settings";
import { useBeforePaint, useSession, useStore } from "./provider";

/** The app wears a theme that isn't kept yet. This keeps it, or goes back. */
export function TryBar({ trying }: { trying: Added }) {
  const store = useStore(),
    { say, tryOut } = useSession();
  const bar = useRef<HTMLDivElement>(null);
  useBeforePaint(
    () => store.wearInstead((settings, dark) => adopt(settings, trying, dark, store.catalog).settings),
    [store, trying],
  );
  useBeforePaint(() => () => store.wearInstead(undefined), [store]);
  // Over the app's own windows, and next for the keyboard.
  useBeforePaint(() => {
    const shown = bar.current!,
      before = document.activeElement as HTMLElement | null;
    shown.showPopover?.();
    shown.focus();
    return () => {
      const inside = shown.contains(document.activeElement);
      shown.hidePopover?.();
      if (inside) before?.focus();
    };
  }, [trying]);

  function keep() {
    const { settings, theme } = adopt(store.get(), trying, store.systemIsDark(), store.catalog);
    store.set(settings);
    tryOut(undefined);
    say({ text: `Now using ${theme.name}.` });
  }
  return (
    <div
      ref={bar}
      popover="manual"
      className="tsp-root tsp-trying"
      role="region"
      aria-label={`Trying ${trying.theme.name}`}
      tabIndex={-1}
    >
      <p>
        Trying <strong>{trying.theme.name}</strong>
      </p>
      <button type="button" className="tsp-button" onClick={() => tryOut(undefined)}>
        Go back
      </button>
      <button type="button" className="tsp-button tsp-primary" onClick={keep}>
        Keep
      </button>
    </div>
  );
}
