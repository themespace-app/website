"use client";
import { getTarget } from "@core/targets";
import {
  presets,
  type Appearance,
  type Resolved,
  type Theme,
} from "@core/theme";
import { ArrowLeft, Download, ExternalLink, Search } from "lucide-react";
import {
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
  type RefObject,
} from "react";
import {
  apps,
  browsers,
  findApp,
  github,
  stores,
  websites,
  type App,
} from "@/lib/apps";
import { looks } from "@/lib/explore";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { AppScene, hasScene } from "./app-scenes";
import { CopyCode } from "./copy-code";
import { IntegrationPreview } from "./integration-preview";
import { ComponentsScene, OverviewScene } from "./theme-scenes";
import { Choice } from "./ui/choice";
import { ThemedSelect } from "./ui/select";

type Way = "plugin" | "hub" | "file";
const ways: { id: Way; label: string; has: (a: App) => boolean }[] = [
  { id: "plugin", label: "Plugin", has: (a) => !!a.plugin },
  { id: "hub", label: "Hub", has: (a) => a.hub },
  { id: "file", label: "Theme file", has: (a) => !!a.file },
];
/** Any website is always first; the rest are easiest to find by name. */
const byName = apps.toSorted((x, y) => x.name.localeCompare(y.name, "en"));
const kinds = [...new Set(apps.map((app) => app.group))];
const anySite = { id: websites, name: "Any website", group: browsers };

type Props = {
  /** The app in the address, or none for the list. */
  selected?: string;
  onSelect: (id?: string) => void;
  /** The theme in the Studio. */
  theme: Theme;
  ready: boolean;
  companionConnected: boolean;
  onDownload: (target: string, theme: Theme) => void;
  go: (view: View) => void;
};
export function AppsPage(props: Props) {
  const { selected, onSelect } = props;
  const [query, setQuery] = useState(""),
    [kind, setKind] = useState("All"),
    [way, setWay] = useState<Way | "all">("all"),
    // Kept while someone looks from app to app.
    [worn, setWorn] = useState("studio");
  const top = useRef(0);
  if (selected)
    return (
      <AppPage
        key={selected}
        {...props}
        app={findApp(selected)}
        worn={worn}
        onWear={setWorn}
      />
    );
  const wanted = query.trim().toLowerCase(),
    fits = (app: { name: string; group: string }) =>
      (kind === "All" || app.group === kind) &&
      `${app.name} ${app.group}`.toLowerCase().includes(wanted);
  const found = byName.filter(
    (app) =>
      fits(app) && (way === "all" || ways.find((w) => w.id === way)!.has(app)),
  );
  const site =
    way === "all" &&
    (fits(anySite) ||
      (kind === "All" && "extension companion".includes(wanted)));
  const count = found.length + (site ? 1 : 0);
  return (
    <List topRef={top}>
      <h1 className="sr-only">Apps</h1>
      <div className="explore-head">
        <div className="explore-tabs" role="group" aria-label="Kinds of apps">
          {["All", ...kinds].map((name) => (
            <button
              key={name}
              aria-pressed={kind === name}
              onClick={() => setKind(name)}
            >
              {name}
            </button>
          ))}
        </div>
        <div className="explore-find">
          <label className="explore-search">
            <Search size={14} aria-hidden="true" />
            <input
              aria-label="Find an app"
              placeholder="Find an app"
              value={query}
              onChange={(e) => {
                setQuery(e.target.value);
                setKind("All");
              }}
            />
          </label>
          <span className="explore-sort">
            Works with
            <Choice
              label="Show apps with"
              value={way}
              options={[
                ["all", "Any"],
                ...ways.map(({ id, label }): [Way, string] => [id, label]),
              ]}
              onChange={setWay}
            />
          </span>
        </div>
      </div>
      <p className="explore-said explore-count" role="status">
        {count} {count === 1 ? "app" : "apps"}
      </p>
      {count ? (
        <div className="apps-grid">
          {site && (
            <button className="app-card" onClick={() => onSelect(websites)}>
              <AppLogo id={websites} name={anySite.name} />
              <strong>{anySite.name}</strong>
              <small>Browser extension</small>
            </button>
          )}
          {found.map((app) => (
            <button
              key={app.id}
              className="app-card"
              onClick={() => onSelect(app.id)}
            >
              <AppLogo id={app.id} name={app.name} />
              <strong>{app.name}</strong>
              <small>
                {ways
                  .filter((w) => w.has(app))
                  .map((w) => w.label)
                  .join(" · ")}
              </small>
            </button>
          ))}
        </div>
      ) : (
        <div className="explore-none">
          <p>No app here by that name.</p>
          <button
            className="text-button"
            onClick={() => {
              setQuery("");
              setKind("All");
              setWay("all");
            }}
          >
            Show all apps
          </button>
        </div>
      )}
    </List>
  );
}

/** Scrolls, and is where it was after someone looked at an app. */
function List({
  topRef,
  children,
}: {
  topRef: RefObject<number>;
  children: ReactNode;
}) {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    box.current!.scrollTop = topRef.current;
  }, [topRef]);
  return (
    <div
      className="explore"
      ref={box}
      onScroll={(e) => {
        topRef.current = e.currentTarget.scrollTop;
      }}
    >
      {children}
    </div>
  );
}

function AppPage({
  app,
  onSelect,
  theme: own,
  ready,
  companionConnected,
  onDownload,
  go,
  worn,
  onWear,
}: Props & {
  /** None for any website. */
  app?: App;
  worn: string;
  onWear: (id: string) => void;
}) {
  const { id, name, group } = app ?? anySite;
  const theme = presets.find((preset) => preset.id === worn) ?? own;
  const has = app ? ways.filter((w) => w.has(app)) : [];
  const [way, setWay] = useState(has[0]?.id);
  const sides = looks(theme).toSorted((x) => (x.mode === "light" ? -1 : 1));
  const target = app?.file ? getTarget(app.file) : undefined;
  return (
    <div className="theme-page app-page">
      <header className="theme-head">
        <button
          className="icon-button"
          aria-label="All apps"
          title="All apps"
          onClick={() => onSelect()}
        >
          <ArrowLeft size={16} />
        </button>
        <AppLogo id={id} name={name} />
        <div>
          <h1>{name}</h1>
          <p>{group}</p>
        </div>
        <span className="explore-sort">
          Theme
          <ThemedSelect
            label="Theme to show"
            value={worn}
            onValueChange={onWear}
            options={[
              { value: "studio", label: `${own.name}, in your Studio` },
              ...presets.map((preset) => ({
                value: preset.id,
                label: preset.name,
              })),
            ]}
          />
        </span>
      </header>
      <div className="app-body">
        <section className="app-setup" aria-label="Set it up">
          {way && has.length > 1 ? (
            <Choice
              label="Ways to set it up"
              value={way}
              options={has.map(({ id, label }) => [id, label])}
              onChange={setWay}
            />
          ) : (
            <h2>{has[0]?.label ?? "Browser extension"}</h2>
          )}
          {!app && <Companion connected={companionConnected} go={go} />}
          {way === "plugin" && app?.plugin && (
            <>
              <p>Pick a theme without leaving {name}.</p>
              <ol>
                {app.plugin.steps.map((step) => (
                  <li key={step.code}>
                    <p>{step.text ?? "In a terminal"}</p>
                    <CopyCode
                      code={step.code}
                      label={step.text ?? "the command"}
                    />
                  </li>
                ))}
                <li>
                  <p>{app.plugin.open}</p>
                </li>
              </ol>
              {app.plugin.note && <small>{app.plugin.note}</small>}
              <a
                className="text-button"
                href={github + app.plugin.repo}
                target="_blank"
                rel="noopener noreferrer"
              >
                GitHub <ExternalLink size={13} />
              </a>
            </>
          )}
          {way === "hub" && (
            <>
              <p>
                Change {name} together with your other apps
                {app?.plugin ? ". It adds the plugin for you." : "."}
              </p>
              <button className="primary-button" onClick={() => go("hub")}>
                See the hub
              </button>
            </>
          )}
          {way === "file" && target && (
            <>
              <p>
                {target.category === "Web frameworks"
                  ? `${theme.name} for your own project.`
                  : `${theme.name} as a file you add to ${name} yourself.`}
              </p>
              <button
                className="primary-button"
                disabled={!ready}
                onClick={() => onDownload(target.id, theme)}
              >
                <Download size={14} />
                Download
              </button>
              {target.limitation && <small>{target.limitation}</small>}
              <a
                className="text-button"
                href={target.docs}
                target="_blank"
                rel="noopener noreferrer"
              >
                {name} guide <ExternalLink size={13} />
              </a>
            </>
          )}
        </section>
        <div className="theme-stage">
          {sides.map(({ mode, colors }) => (
            <section
              key={mode}
              aria-label={mode === "light" ? "Light" : "Dark"}
              data-mode={mode}
              style={{ background: colors.background }}
            >
              <div className="theme-room">
                <div className="theme-fit">
                  <Look id={id} theme={theme} mode={mode} colors={colors} />
                </div>
              </div>
            </section>
          ))}
        </div>
      </div>
    </div>
  );
}

/** Apps that look like another one, which has a preview. */
const alike: Record<string, string> = {
  vscodium: "vscode",
  cursor: "vscode",
  vesktop: "vencord",
};
function Look(props: {
  id: string;
  theme: Theme;
  mode: Appearance;
  colors: Resolved;
}) {
  const { id, theme, mode } = props,
    app = findApp(id);
  if (!app) return <OverviewScene {...props} />;
  if (app.group === "Web projects") return <ComponentsScene {...props} />;
  if (hasScene(id)) return <AppScene {...props} />;
  return (
    <IntegrationPreview
      target={alike[id] ?? id}
      name={alike[id] && app.name}
      theme={theme}
      mode={mode}
    />
  );
}

function Companion({
  connected,
  go,
}: {
  connected: boolean;
  go: (view: View) => void;
}) {
  return (
    <>
      <p>
        ThemeSpace Companion puts your theme on the sites you visit. Give a site
        its own theme, or take one from its colors.
      </p>
      <a
        className="primary-button"
        href={stores.chrome}
        target="_blank"
        rel="noopener noreferrer"
      >
        Chrome Web Store
      </a>
      <a
        className="secondary-button"
        href={stores.firefox}
        target="_blank"
        rel="noopener noreferrer"
      >
        Firefox Add-ons
      </a>
      {connected && (
        <p>
          It&apos;s connected: sites you visit follow your Studio as you edit.{" "}
          <button className="text-button" onClick={() => go("studio")}>
            Open the Studio
          </button>
        </p>
      )}
      <details>
        <summary>Install it from a file</summary>
        <p>
          <a
            href="/downloads/themespace-companion-chrome.zip"
            download="themespace-companion-chrome.zip"
          >
            Chromium ZIP
          </a>
          : unzip it, open <code>chrome://extensions</code>, turn on Developer
          mode and choose Load unpacked.
        </p>
        <p>
          <a
            href="/downloads/themespace-companion-firefox.zip"
            download="themespace-companion-firefox.zip"
          >
            Firefox ZIP
          </a>
          : unzip it, open <code>about:debugging#/runtime/this-firefox</code>,
          choose Load Temporary Add-on and pick <code>manifest.json</code>. Then
          press Enable ThemeSpace sync in the popup.
        </p>
      </details>
    </>
  );
}
