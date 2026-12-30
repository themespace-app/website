"use client";
import { AppearancePanel, ThemeSpaceProvider } from "@core-js/index";
import { useSyncExternalStore } from "react";

/** Developers says so on the frame, so changing it doesn't load the panel again. */
const frame = () =>
  typeof window === "undefined" ? null : window.frameElement;
const watch = (onChange: () => void) => {
  const here = frame();
  if (!here) return () => {};
  const observer = new MutationObserver(onChange);
  observer.observe(here, { attributeFilter: ["data-online"] });
  return () => observer.disconnect();
};

/** The real panel, as an app's settings page would have it. */
export function PanelDemo() {
  const online = useSyncExternalStore(
    watch,
    () => frame()?.getAttribute("data-online") === "true",
    () => false,
  );
  return (
    <ThemeSpaceProvider storageKey="themespace:panel-demo">
      <main className="panel-demo">
        <h1>Appearance</h1>
        <AppearancePanel
          online={online}
          server={online ? location.origin : undefined}
        />
      </main>
    </ThemeSpaceProvider>
  );
}
