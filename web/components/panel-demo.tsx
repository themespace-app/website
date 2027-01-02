"use client";
import { AppearancePanel, ThemeSpaceProvider } from "@core-js/index";
import { useEffect, useState, useSyncExternalStore } from "react";
import {
  pretend,
  pretendServer,
  signInAsked,
  type SignInAsked,
} from "@/lib/pretend-sign-in";

const storageKey = "themespace:panel-demo";

/** Developers says so on the frame, so changing it doesn't load the panel again. */
const frame = () =>
  typeof window === "undefined" ? null : window.frameElement;
/** Shows ThemeSpace's approval page in the browser beside the panel. */
const show = (detail: SignInAsked) =>
  frame()?.dispatchEvent(
    new CustomEvent(signInAsked, { detail, bubbles: true }),
  );
const watch = (onChange: () => void) => {
  const here = frame();
  if (!here) return () => {};
  const observer = new MutationObserver(onChange);
  observer.observe(here, { attributeFilter: ["data-online"] });
  return () => observer.disconnect();
};
/** The pretend sign-in lasts as long as the page. */
function usePretend(login: string) {
  useEffect(() => {
    localStorage.removeItem(login);
    return pretend(show);
  }, [login]);
}

/** The real panel, as an app's settings page would have it. */
export function PanelDemo() {
  usePretend(`${storageKey}:login`);
  const online = useSyncExternalStore(
    watch,
    () => frame()?.getAttribute("data-online") === "true",
    () => false,
  );
  return (
    <ThemeSpaceProvider storageKey={storageKey}>
      <main className="panel-demo">
        <h1>Appearance</h1>
        <AppearancePanel
          online={online}
          server={pretendServer}
          appName="Notebook"
        />
      </main>
    </ThemeSpaceProvider>
  );
}

const unpacked = async (address: string) => {
  const { ok, body } = await fetch(address);
  if (!ok || !body) throw new Error(`No ${address}`);
  return new Response(body.pipeThrough(new DecompressionStream("gzip")), {
    headers: { "Content-Type": "application/wasm" },
  });
};
/** The real egui or GPUI panel, built for a web page by `rust/web` in core. */
export function NativePanelDemo({ native }: { native: "egui" | "gpui" }) {
  // Where a panel in a web page keeps its sign-in.
  usePretend("themespace/app");
  const [state, setState] = useState<"loading" | "ready" | "failed">("loading");
  useEffect(() => {
    const folder = "/panels/";
    const start = async () => {
      const { default: run } = (await import(
        /* @vite-ignore */ /* webpackIgnore: true */ `${folder}${native}.js`
      )) as {
        default: (from: { module_or_path: Response }) => Promise<unknown>;
      };
      await run({
        module_or_path: await unpacked(`${folder}${native}.bin`),
      });
    };
    const failed = (error: unknown) => {
      console.error(error);
      setState("failed");
    };
    // One that can't draw finds out after it has started.
    const broke = ({ error }: ErrorEvent) =>
      error instanceof WebAssembly.RuntimeError && failed(error);
    window.addEventListener("error", broke);
    start().then(() => setState("ready"), failed);
    return () => window.removeEventListener("error", broke);
  }, [native]);
  return (
    <main className="native-demo">
      {native === "egui" && <canvas aria-label="The egui panel" />}
      {state !== "ready" && (
        <p role="status">
          {state === "loading"
            ? "Loading the panel…"
            : "This browser can't run the panel. It needs WebGL or WebGPU."}
        </p>
      )}
    </main>
  );
}
