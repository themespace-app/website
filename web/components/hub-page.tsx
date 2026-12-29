"use client";
import { presets } from "@core/theme";
import { ArrowRight, Check } from "lucide-react";
import { useSyncExternalStore, type ReactNode } from "react";
import { github, hubApps, hubReleased, type App } from "@/lib/apps";
import { siteAppearance } from "@/lib/preferences";
import { useSystem, type System } from "@/lib/system";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { HubDesktop } from "./hub-desktop";
import { HubDownload } from "./hub-download";
import { useSitePreferences } from "./site-preferences";
import { Apple, Windows } from "./system-marks";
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
    logo: <img src="/linux.webp" alt="" />,
  },
  {
    id: "macOS",
    logo: <Apple />,
  },
  {
    id: "Windows",
    logo: <Windows />,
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
                    <Check size={18} />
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
