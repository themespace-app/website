"use client";
import { transformPalette } from "@core/color-tools";
import { applyPalettes, randomPalettes } from "@core/palette-tools";
import { presets, type Appearance, type Theme } from "@core/theme";
import { ArrowRight, Shuffle } from "lucide-react";
import { useState, useSyncExternalStore, type CSSProperties } from "react";
import { apps, findApp, stores } from "@/lib/apps";
import { frameworks } from "@/lib/frameworks";
import { desktopApps, nameOf } from "@/lib/hub-demo";
import { nearest, ownLook } from "@/lib/hub-themes";
import { siteAppearance } from "@/lib/preferences";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { AppRows } from "./app-rows";
import { HubScene } from "./hub-scenes";
import { SystemBar, Wallpaper, WindowKeys } from "./hub-system";
import { useSitePreferences } from "./site-preferences";
import { ThemePreview, ThemeTile } from "./theme-preview";
import { sceneStyle } from "./theme-scenes";
import { ThemeStage } from "./theme-stage";

type Go = (view: View, id?: string) => void;
const starter = (id: string) => presets.find((theme) => theme.id === id)!;
/** The site's own look first, then themes people know by name. */
const choices = [
  { id: "default", name: "ThemeSpace", theme: ownLook },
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
    const theme = starter(id);
    return { id, name: theme.name, theme };
  }),
];

const watchMode = (heard: () => void) => {
  const query = matchMedia("(prefers-color-scheme: dark)");
  query.addEventListener("change", heard);
  return () => query.removeEventListener("change", heard);
};

export function HomePage({
  count,
  go,
  onMake,
}: {
  count: number;
  go: Go;
  /** Opens a theme made here in Studio. */
  onMake: (theme: Theme) => void;
}) {
  const { settings, update } = useSitePreferences();
  const dark = useSyncExternalStore(
    watchMode,
    () => matchMedia("(prefers-color-scheme: dark)").matches,
    () => true,
  );
  const mode = siteAppearance(settings, dark ? "dark" : "light");
  const worn = choices.find(({ id }) => id === settings.themeId) ?? choices[0];
  return (
    <div className="hub-page home">
      <div className="hub-top">
        <div>
          <h1>Pick a theme once. Every app wears it.</h1>
          <p>
            {count} free themes. Try one here, then let the hub, a small free
            program, put it on your own apps.
          </p>
        </div>
        <div className="home-actions">
          <button className="secondary-button" onClick={() => go("hub")}>
            Get the hub
          </button>
          <button className="primary-button" onClick={() => go("explore")}>
            Explore themes
          </button>
        </div>
      </div>
      <div className="home-try">
        <div className="home-themes" role="group" aria-label="Try a theme">
          {choices.map((choice) => (
            <ThemeTile
              key={choice.id}
              theme={choice.theme}
              name={choice.name}
              on={worn === choice}
              onClick={() => update({ themeId: choice.id })}
            />
          ))}
        </div>
        <Desk theme={worn.theme} siteMode={mode} />
      </div>
      <AppRows
        // The Apps page counts any website as one too.
        name={`Themes for ${apps.length + 1} apps`}
        apps={apps}
        onAll={() => go("apps")}
        go={go}
      />
      <Make onMake={onMake} siteMode={mode} />
      <section className="hub-get" aria-labelledby="home-more">
        <h2 id="home-more">Three ways to use it</h2>
        <ol>
          <li>
            <div className="hub-get-picture" aria-hidden="true">
              <div className="home-group">
                {["neovim", "ghostty", "obsidian"].map((id) => (
                  <div key={id}>
                    <ThemePreview size="tile" theme={worn.theme} />
                    <span>
                      <AppLogo id={id} />
                      {findApp(id)!.name}
                    </span>
                  </div>
                ))}
              </div>
            </div>
            <h3>All your apps at once</h3>
            <p>Group them in the hub, and they change together.</p>
            <More name="See the hub" onClick={() => go("hub")} />
          </li>
          <li>
            <div className="hub-get-picture">
              {(
                [
                  ["chromium", "Chrome", stores.chrome],
                  ["firefox", "Firefox", stores.firefox],
                ] as const
              ).map(([id, name, address]) => (
                <div key={id}>
                  <AppLogo id={id} />
                  <strong>{name}</strong>
                  <a
                    className="secondary-button"
                    href={address}
                    target="_blank"
                    rel="noopener noreferrer"
                    aria-label={`Install the extension in ${name}`}
                  >
                    Install
                  </a>
                </div>
              ))}
            </div>
            <h3>Any website</h3>
            <p>The browser extension puts your theme on the sites you visit.</p>
            <More name="How it works" onClick={() => go("apps", "websites")} />
          </li>
          <li>
            <div className="hub-get-picture">
              {frameworks.slice(0, 3).map(({ id, name }) => (
                <div key={id}>
                  <AppLogo id={id} />
                  <strong>{name}</strong>
                  <button
                    className="secondary-button"
                    aria-label={`Set up ${name}`}
                    onClick={() => go("developers", id)}
                  >
                    Set up
                  </button>
                </div>
              ))}
            </div>
            <h3>The app you&rsquo;re making</h3>
            <p>For developers: a theme picker for your settings page.</p>
            <More
              name={`See all ${frameworks.length} frameworks`}
              onClick={() => go("developers")}
            />
          </li>
        </ol>
      </section>
    </div>
  );
}

function More({ name, onClick }: { name: string; onClick: () => void }) {
  return (
    <button className="text-button" onClick={onClick}>
      {name}
      <ArrowRight size={14} aria-hidden="true" />
    </button>
  );
}

/** The hub page's desktop with only the apps on it, all in one theme. */
function Desk({ theme, siteMode }: { theme: Theme; siteMode: Appearance }) {
  const [chosen, setMode] = useState<Appearance>(),
    [order, setOrder] = useState([
      "btop",
      "vesktop",
      "obsidian",
      "neovim",
      "ghostty",
    ]);
  const mode = chosen ?? siteMode;
  const raise = (id: string) =>
    setOrder((order) => [...order.filter((other) => other !== id), id]);
  return (
    <div className="hub-desk home-desk" data-mode={mode}>
      <Wallpaper />
      <SystemBar
        open={desktopApps}
        front={order.at(-1)!}
        raise={raise}
        mode={mode}
        flip={() => setMode(mode === "dark" ? "light" : "dark")}
      />
      {desktopApps.map((app) => (
        <section
          key={app}
          className="hub-win"
          data-app={app}
          data-front={order.at(-1) === app || undefined}
          aria-label={`${nameOf(app)}, in ${theme.name}`}
          style={
            {
              ...sceneStyle(theme, nearest(theme, mode)),
              zIndex: order.indexOf(app) + 1,
            } as CSSProperties
          }
          onPointerDown={() => raise(app)}
        >
          <HubScene app={app} />
          <header>
            <AppLogo id={app} />
            <span>{nameOf(app)}</span>
            <WindowKeys />
          </header>
        </section>
      ))}
    </div>
  );
}

const mine: Theme = { ...starter("comfy"), name: "Your theme" };
/** Themes Studio makes from one color, around the wheel. */
const colors = [
  ["Blue", 0.62],
  ["Violet", 0.72],
  ["Pink", 0.9],
  ["Red", 0.99],
  ["Orange", 0.07],
  ["Teal", 0.5],
].map(([name, hue]) => {
  // Studio's Random, with the dice held still.
  const rolls = [hue as number, 0.6, 0, 0.5];
  let at = 0;
  const theme = applyPalettes(
    mine,
    randomPalettes(() => rolls[Math.min(at++, 3)]),
    "both",
  );
  return { name: name as string, theme };
});
const both = (theme: Theme, kind: Parameters<typeof transformPalette>[2]) =>
  transformPalette(transformPalette(theme, "light", kind), "dark", kind);

/** A little of Studio, with its own preview. */
function Make({
  onMake,
  siteMode,
}: {
  onMake: (theme: Theme) => void;
  siteMode: Appearance;
}) {
  const [theme, setTheme] = useState(colors[1].theme);
  return (
    <section
      className="home-make"
      data-mode={siteMode}
      aria-labelledby="home-make"
    >
      <div>
        <h2 id="home-make">Make your own</h2>
        <More name="Keep going in Studio" onClick={() => onMake(theme)} />
      </div>
      <div className="home-tools">
        <div role="group" aria-label="Start from a color">
          {colors.map((color) => (
            <button
              key={color.name}
              className="home-color"
              title={color.name}
              aria-label={color.name}
              aria-pressed={theme === color.theme}
              style={{ background: color.theme.modes.dark!.accent }}
              onClick={() => setTheme(color.theme)}
            />
          ))}
        </div>
        <div>
          <button
            className="secondary-button"
            onClick={() =>
              setTheme(applyPalettes(mine, randomPalettes(), "both"))
            }
          >
            <Shuffle size={14} aria-hidden="true" />
            Random
          </button>
          {(
            [
              ["warmer", "Warmer"],
              ["cooler", "Cooler"],
              ["vivid", "More vivid"],
              ["muted", "Softer"],
            ] as const
          ).map(([kind, name]) => (
            <button
              key={kind}
              className="secondary-button"
              onClick={() => setTheme(both(theme, kind))}
            >
              {name}
            </button>
          ))}
        </div>
      </div>
      <ThemeStage theme={theme} shown="overview" />
    </section>
  );
}
