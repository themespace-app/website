"use client";
import { presets } from "@core/theme";
import { apps, pluginApps, stores } from "@/lib/apps";
import { siteHalves } from "@/lib/preferences";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { HubBoard } from "./hub-board";
import { useSitePreferences } from "./site-preferences";
import { ThemeHalf, halfColors } from "./theme-half";

type Go = (view: View, id?: string) => void;
/** The site's own look first, then themes people know by name. */
const choices = [
  { id: "default", name: "ThemeSpace", halves: siteHalves },
  ...[
    "tokyo-night",
    "dracula",
    "catppuccin",
    "nord",
    "rose-pine",
    "orchid",
    "afterglow",
    "tideline",
    "comfy",
    "synthwave-84",
  ].map((id) => {
    const theme = presets.find((t) => t.id === id)!;
    return { id, name: theme.name, halves: halfColors(theme) };
  }),
];

export function HomePage({ count, go }: { count: number; go: Go }) {
  const { settings, update } = useSitePreferences();
  return (
    <div className="home">
      <section className="home-hero" aria-labelledby="home-title">
        <div className="home-top">
          <h1 id="home-title">Pick a theme once. Every app wears it.</h1>
          <div className="home-actions">
            <button className="primary-button" onClick={() => go("explore")}>
              Explore {count} themes
            </button>
            <button className="secondary-button" onClick={() => go("studio")}>
              Make your own
            </button>
          </div>
        </div>
        <div className="home-themes" role="group" aria-label="Try a theme">
          {choices.map((choice) => (
            <button
              key={choice.id}
              className="half-card"
              aria-pressed={settings.themeId === choice.id}
              onClick={() => update({ themeId: choice.id })}
            >
              <ThemeHalf halves={choice.halves} />
              <span>{choice.name}</span>
            </button>
          ))}
        </div>
        <Desk />
      </section>
      <section className="home-part">
        <div>
          <h2>Inside the apps you use</h2>
          <p>
            {pluginApps.length} apps have a ThemeSpace plugin. The themes come
            with it, and it works offline.
          </p>
          <button className="secondary-button" onClick={() => go("apps")}>
            See all {apps.length} apps
          </button>
        </div>
        <div className="logo-links">
          {pluginApps.map((app) => (
            <button
              key={app.id}
              onClick={() => go("apps", app.id)}
              aria-label={`ThemeSpace for ${app.name}`}
            >
              <AppLogo id={app.id} name={app.name} />
              <span>{app.name}</span>
            </button>
          ))}
        </div>
      </section>
      <section className="home-part">
        <div>
          <h2>All of them at once</h2>
          <p>
            In the hub, drop one app on another and they share a theme. Try it
            here.
          </p>
          <button className="secondary-button" onClick={() => go("hub")}>
            See the hub
          </button>
        </div>
        <HubBoard />
      </section>
      <section className="home-part">
        <div>
          <h2>On any website</h2>
          <p>The browser extension puts your theme on the sites you visit.</p>
          <div className="home-actions">
            <a
              className="secondary-button"
              href={stores.chrome}
              target="_blank"
              rel="noopener noreferrer"
            >
              Chrome
            </a>
            <a
              className="secondary-button"
              href={stores.firefox}
              target="_blank"
              rel="noopener noreferrer"
            >
              Firefox
            </a>
          </div>
        </div>
        <Website />
      </section>
      <section className="home-part">
        <div>
          <h2>In the app you&apos;re making</h2>
          <p>
            A theme picker for your settings page, for React, egui and GPUI.
          </p>
          <button className="secondary-button" onClick={() => go("developers")}>
            See the panels
          </button>
        </div>
        <pre className="home-code">
          <i>{"// In your settings page"}</i>
          {"\n<"}
          <b>AppearancePanel</b>
          {" />"}
        </pre>
      </section>
    </div>
  );
}

/** Four apps in the site's theme. */
function Desk() {
  return (
    <div className="desk" aria-hidden="true">
      <div className="desk-window desk-editor">
        <header>Neovim</header>
        <pre>
          <b>import</b>
          {" { rooms } "}
          <b>from</b> <u>&quot;./home&quot;</u>
          {";\n\n"}
          <i>{"// Which one feels like yours?"}</i>
          {"\n"}
          <b>export function</b> <em>settle</em>
          {"(name: "}
          <s>string</s>
          {") {\n  "}
          <b>const</b>
          {" found = rooms\n    ."}
          <em>filter</em>
          {"((r) => r.light >= "}
          <q>0.75</q>
          {")\n    ."}
          <em>sort</em>
          {"((a, b) => b.light - a.light);\n\n  "}
          <b>if</b>
          {" (!found.length) {\n    "}
          <b>throw new</b> <s>Error</s>(<u>&quot;No room left&quot;</u>
          {");\n  }\n  "}
          <b>return</b>
          {" { ...found["}
          <q>0</q>
          {"], owner: name };\n}"}
        </pre>
      </div>
      <div className="desk-window">
        <header>Ghostty</header>
        <pre>
          <em>~/home</em> <b>main</b>
          {" $ git status -s\n"}
          <u>A</u>
          {"  rooms.ts\n"}
          <q>M</q>
          {"  settle.ts\n"}
          <em>~/home</em> <b>main</b>
          {" $ "}
          <span className="desk-cursor" />
        </pre>
      </div>
      <div className="desk-window desk-notes">
        <header>Obsidian</header>
        <div>
          <strong>Moving in</strong>
          <span>Paint the hallway</span>
          <span>
            Call about the <a>Lease</a>
          </span>
          <a>#home</a>
        </div>
      </div>
      <div className="desk-window desk-music">
        <header>Spotify</header>
        <div>
          <i className="desk-cover" />
          <span>
            <strong>Late Checkout</strong>
            <small>The Spare Keys</small>
          </span>
          <small>1:24</small>
          <i className="desk-progress" />
          <small>3:41</small>
        </div>
      </div>
    </div>
  );
}

function Website() {
  return (
    <div className="desk-window desk-site" aria-hidden="true">
      <header>news.example</header>
      <div>
        <strong>The quiet return of the paper map</strong>
        <span>
          Why hikers are folding again, and what a phone still can&apos;t show
          you.
        </span>
        <a>Read the story</a>
      </div>
    </div>
  );
}
