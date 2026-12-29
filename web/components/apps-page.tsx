"use client";
import {
  presets,
  type Appearance,
  type Resolved,
  type Theme,
} from "@core/theme";
import { ArrowLeft, ChevronLeft, ChevronRight, Search } from "lucide-react";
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
  hubApps,
  websites,
  type App,
} from "@/lib/apps";
import { looks } from "@/lib/explore";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { AppScene, hasScene } from "./app-scenes";
import { FileSetup, HubSetup, PluginSetup, SiteSetup } from "./app-setup";
import { IntegrationPreview } from "./integration-preview";
import { OverviewScene } from "./theme-scenes";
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
              <AppLogo id={websites} />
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
              <AppLogo id={app.id} />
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

const shown = ["studio", ...presets.map((preset) => preset.id)];

function AppPage({
  app,
  onSelect,
  theme: own,
  ready,
  companionConnected,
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
  const step = (by: number) =>
    onWear(shown.at((shown.indexOf(worn) + by) % shown.length)!);
  return (
    <div className="theme-page app-page">
      <section className="app-setup" aria-label={`Set up ${name}`}>
        <button className="app-back" onClick={() => onSelect()}>
          <ArrowLeft size={14} aria-hidden="true" />
          All apps
        </button>
        <header>
          <AppLogo id={id} />
          <div>
            <h1>{name}</h1>
            <p>{group}</p>
          </div>
        </header>
        {way && has.length > 1 && (
          <Choice
            label="Ways to set it up"
            value={way}
            options={has.map(({ id, label }) => [id, label])}
            onChange={setWay}
          />
        )}
        {!app && <SiteSetup connected={companionConnected} go={go} />}
        {way === "plugin" && <PluginSetup plugin={app!.plugin!} />}
        {way === "hub" && (
          <HubSetup
            app={app!}
            others={hubApps
              .filter((other) => other.plugin && other.id !== id)
              .slice(0, 3)}
            theme={theme}
            swatch={
              <i className="app-swatch" aria-hidden="true">
                {sides.map(({ mode, colors }) => (
                  <b key={mode} style={{ background: colors.background }}>
                    <b style={{ background: colors.accentFill }} />
                  </b>
                ))}
              </i>
            }
            go={go}
          />
        )}
        {way === "file" && <FileSetup app={app!} theme={theme} ready={ready} />}
      </section>
      <div className="app-show">
        <div className="app-wear">
          <button
            className="icon-button"
            aria-label="Previous theme"
            title="Previous theme"
            onClick={() => step(-1)}
          >
            <ChevronLeft size={16} />
          </button>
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
          <button
            className="icon-button"
            aria-label="Next theme"
            title="Next theme"
            onClick={() => step(1)}
          >
            <ChevronRight size={16} />
          </button>
        </div>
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
