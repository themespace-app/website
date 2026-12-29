"use client";
import { presets } from "@core/theme";
import { ArrowRight } from "lucide-react";
import { useSyncExternalStore, type ReactNode } from "react";
import { github, hubApps, hubReleased, type App } from "@/lib/apps";
import { siteAppearance } from "@/lib/preferences";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { HubDesktop } from "./hub-desktop";
import { HubDownload, useSystem, type System } from "./hub-download";
import { useSitePreferences } from "./site-preferences";
import { ThemePreview } from "./theme-preview";

const watchMode = (heard: () => void) => {
  const query = matchMedia("(prefers-color-scheme: dark)");
  query.addEventListener("change", heard);
  return () => query.removeEventListener("change", heard);
};
const systems: { id: System; logo: ReactNode }[] = [
  {
    id: "Linux",
    // eslint-disable-next-line @next/next/no-img-element
    logo: <img src="/logos/linux.webp" alt="" />,
  },
  {
    id: "macOS",
    logo: (
      <svg viewBox="0 0 24 24" fill="currentColor">
        <path d="M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701" />
      </svg>
    ),
  },
  {
    id: "Windows",
    logo: (
      <svg viewBox="0 0 24 24" fill="#0078d4">
        <path d="M2 2h9.5v9.5H2zM12.5 2H22v9.5h-9.5zM2 12.5h9.5V22H2zM12.5 12.5H22V22h-9.5z" />
      </svg>
    ),
  },
];
const nord = presets.find((theme) => theme.id === "nord")!;
const found = ["ghostty", "vscode", "obsidian"];

export function HubPage({ go }: { go: (view: View, id?: string) => void }) {
  const here = useSystem(),
    { settings } = useSitePreferences();
  const dark = useSyncExternalStore(
    watchMode,
    () => matchMedia("(prefers-color-scheme: dark)").matches,
    () => true,
  );
  const mode = siteAppearance(settings, dark ? "dark" : "light");
  const half = Math.ceil(hubApps.length / 2);
  return (
    <div className="hub-page">
      <div className="hub-top">
        <div>
          <h1>One theme for all your apps</h1>
          <p>
            The hub changes them together.{" "}
            <span>Try it: drag a window onto the hub.</span>
          </p>
        </div>
        <HubDownload system={here} named />
      </div>
      <HubDesktop siteMode={mode} />
      <section className="hub-reach" aria-labelledby="hub-apps">
        <div>
          <h2 id="hub-apps">Works with {hubApps.length} apps</h2>
          <button
            className="text-button"
            onClick={() => {
              go("apps");
              history.replaceState({}, "", "/apps?with=hub");
            }}
          >
            See them all
            <ArrowRight size={14} aria-hidden="true" />
          </button>
        </div>
        <Slide apps={hubApps.slice(0, half)} go={go} />
        <Slide apps={hubApps.slice(half)} go={go} back />
      </section>
      <section className="hub-get" aria-labelledby="hub-get">
        <h2 id="hub-get">Get the hub</h2>
        <ol>
          <li>
            <div className="hub-get-picture">
              {systems.map(({ id, logo }) => (
                <div key={id} data-here={id === here || undefined}>
                  <span aria-hidden="true">{logo}</span>
                  <strong>{id}</strong>
                  <HubDownload system={id} />
                </div>
              ))}
            </div>
            <h3>Install it</h3>
            <p>One small program, free and open source. No account.</p>
          </li>
          <li>
            <div className="hub-get-picture" aria-hidden="true">
              {found.map((id) => {
                const app = hubApps.find((other) => other.id === id)!;
                return (
                  <div key={id}>
                    <AppLogo id={id} />
                    <strong>{app.name}</strong>
                    <span className="hub-get-add">Add</span>
                  </div>
                );
              })}
            </div>
            <h3>Add your apps</h3>
            <p>It finds the ones you have. Nothing changes until you say so.</p>
          </li>
          <li>
            <div className="hub-get-picture hub-get-theme" aria-hidden="true">
              <ThemePreview size="card" theme={nord} />
            </div>
            <h3>Pick a theme</h3>
            <p>Every app in the group wears it, in light and dark.</p>
          </li>
        </ol>
        {!hubReleased && (
          <p className="hub-soon">
            Downloads are on their way. Until then, you can{" "}
            <a href={`${github}hub`} target="_blank" rel="noopener noreferrer">
              build it yourself
            </a>{" "}
            on Linux.
          </p>
        )}
      </section>
    </div>
  );
}

/** A row of apps that slides by, and stops for a mouse or the keyboard. */
function Slide({
  apps,
  go,
  back,
}: {
  apps: App[];
  go: (view: View, id?: string) => void;
  back?: boolean;
}) {
  const row = (copy: boolean) => (
    <ul aria-hidden={copy || undefined} inert={copy}>
      {apps.map((app) => (
        <li key={app.id}>
          <button onClick={() => go("apps", app.id)}>
            <AppLogo id={app.id} />
            {app.name}
          </button>
        </li>
      ))}
    </ul>
  );
  return (
    <div className="hub-slide" data-back={back}>
      <div>
        {row(false)}
        {row(true)}
      </div>
    </div>
  );
}
