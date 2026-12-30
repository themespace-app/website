"use client";
import {
  add,
  AppearancePanel,
  ThemeSpaceProvider,
  useThemeSpace,
} from "@core-js/index";
import { useEffect, useRef, useSyncExternalStore } from "react";
import {
  approvedFor,
  askedTheme,
  pretend,
  pretendServer,
  signInAsked,
  type SignInAsked,
  type ThemeAsked,
} from "@/lib/pretend-sign-in";

const storageKey = "themespace:panel-demo";
// The pretend sign-in lasts as long as the page.
if (typeof window !== "undefined")
  localStorage.removeItem(`${storageKey}:login`);

/** Developers says so on the frame, so changing it doesn't load the panel again. */
const frame = () =>
  typeof window === "undefined" ? null : window.frameElement;
/** Shows a page of ThemeSpace's in the browser beside the panel, or closes it. */
const show = (detail?: SignInAsked | ThemeAsked) =>
  frame()?.dispatchEvent(new CustomEvent(signInAsked, { detail }));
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

function Panel({ mode, picked }: { mode: string; picked: boolean }) {
  const server = useRef<ReturnType<typeof pretend>>(null),
    signsIn = mode === "desktop",
    { settings, setSettings } = useThemeSpace(),
    take = useRef(() => {});
  useEffect(() => {
    take.current = () =>
      setSettings(add(settings, { ...askedTheme, private: true }).settings);
  });
  useEffect(() => {
    const stop = new AbortController();
    if (signsIn)
      server.current = pretend(
        show,
        // Whose account it is, once the browser is out of the way.
        () =>
          setTimeout(() => {
            if (!document.querySelector("dialog[open], :popover-open"))
              void press(["Account"], stop.signal);
          }, approvedFor + 200),
      );
    // Someone who picks a mode sees what their account does in it.
    if (picked && signsIn)
      void press(["Account", "Sign in to ThemeSpace"], stop.signal);
    if (picked && mode === "online")
      show({ ...askedTheme, give: () => take.current() });
    return () => {
      stop.abort();
      show();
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
