"use client";
import { AppearancePanel, ThemeSpaceProvider } from "@core-js/index";
import { useEffect, useRef, useSyncExternalStore } from "react";
import {
  approvedFor,
  pretend,
  pretendServer,
  signInAsked,
} from "@/lib/pretend-sign-in";

const storageKey = "themespace:panel-demo";
// The pretend sign-in lasts as long as the page.
if (typeof window !== "undefined")
  localStorage.removeItem(`${storageKey}:login`);

/** Developers says so on the frame, so changing it doesn't load the panel again. */
const frame = () =>
  typeof window === "undefined" ? null : window.frameElement;
const watch = (onChange: () => void) => {
  const here = frame();
  if (!here) return () => {};
  const observer = new MutationObserver(onChange);
  observer.observe(here, { attributeFilter: ["data-mode"] });
  return () => observer.disconnect();
};

/** Presses buttons one after another, each as soon as it's there. */
async function press(names: string[], stop: AbortSignal) {
  for (const name of names)
    for (let tries = 0; tries < 60 && !stop.aborted; tries++) {
      const button = [...document.querySelectorAll("button")].find((b) =>
        (b.ariaLabel ?? b.textContent).trim().startsWith(name),
      );
      button?.click();
      if (button) break;
      await new Promise((next) => setTimeout(next, 50));
    }
}
/** What to open when someone picks a mode, so they see what it adds. */
const adds: Record<string, string[]> = {
  online: ["Add theme", "Collections"],
  desktop: ["Account", "Sign in to ThemeSpace"],
};

function Panel({ mode, picked }: { mode: string; picked: boolean }) {
  const server = useRef<ReturnType<typeof pretend>>(null),
    signsIn = mode === "desktop";
  useEffect(() => {
    const stop = new AbortController();
    if (signsIn)
      server.current = pretend(
        (detail) =>
          frame()?.dispatchEvent(new CustomEvent(signInAsked, { detail })),
        // Whose account it is, once the browser is out of the way.
        () =>
          setTimeout(() => {
            if (!document.querySelector("dialog[open], :popover-open"))
              void press(["Account"], stop.signal);
          }, approvedFor + 200),
      );
    if (picked) void press(adds[mode] ?? [], stop.signal);
    return () => {
      stop.abort();
      server.current?.stop();
      server.current = null;
    };
  }, [mode, picked, signsIn]);
  return signsIn ? (
    <AppearancePanel
      online
      server={pretendServer}
      signIn="code"
      appName="Notebook"
      openPage={(address) => server.current?.openPage(address)}
    />
  ) : (
    <AppearancePanel
      online={mode === "online"}
      server={mode === "online" ? location.origin : undefined}
    />
  );
}

/** The real panel, as an app's settings page would have it. */
export function PanelDemo() {
  // The mode, and how many times one was picked.
  const [mode, picked] = useSyncExternalStore(
    watch,
    () => frame()?.getAttribute("data-mode") ?? "offline 0",
    () => "offline 0",
  ).split(" ");
  return (
    <ThemeSpaceProvider storageKey={storageKey}>
      <main className="panel-demo">
        <h1>Appearance</h1>
        {/* A new one each time, so what the last mode had open is closed. */}
        <Panel key={mode + picked} mode={mode} picked={picked !== "0"} />
      </main>
    </ThemeSpaceProvider>
  );
}
