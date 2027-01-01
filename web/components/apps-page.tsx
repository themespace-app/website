"use client";
import { presets, type Theme } from "@core/theme";
import {
  ArrowLeft,
  Boxes,
  Check,
  FileDown,
  ListChecks,
  Puzzle,
  Search,
} from "lucide-react";
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
  type RefObject,
} from "react";
import {
  apps,
  bestWay,
  browsers,
  findApp,
  projects,
  ways,
  webProjects,
  websites,
  type App,
  type Way,
} from "@/lib/apps";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { GetSeveral } from "./get-several";
import { AppStage } from "./app-stage";
import { AppsFaq } from "./apps-faq";
import { FaqButton } from "./faq";
import { FileSetup, HubSteps, PluginSetup, SiteSetup } from "./app-setup";
import { ThemePreview } from "./theme-preview";
import { ThemeStrip } from "./theme-strip";
import { Choice } from "./ui/choice";
import { useWayOrder } from "./use-way-order";

/** What each way is for. */
const about: Record<
  Way,
  { Icon: typeof Puzzle; says: (app: string) => string }
> = {
  hub: { Icon: Boxes, says: () => "Change all your apps at once" },
  plugin: { Icon: Puzzle, says: (app) => `Change themes inside ${app}` },
  file: { Icon: FileDown, says: () => "Add one theme by hand" },
};
/** Any website is always first; the rest are easiest to find by name. */
const byName = apps.toSorted((x, y) => x.name.localeCompare(y.name, "en"));
const kinds = [...new Set(apps.map((app) => app.group))];
const anySite = { id: websites, name: "Any website", group: browsers };

/** The theme someone came to get, rather than one to look at. */
export type Given = {
  /** What its page and the plugins call it. */
  name: string;
  /** Plugins and the hub have it already. */
  builtIn: boolean;
  onBack: () => void;
  backTo: string;
  /** Only when the browser extension is there. */
  onCompanion?: () => void;
};

type Props = {
  /** The app in the address, "faq" for the questions, or none for the list. */
  selected?: string;
  onSelect: (id?: string) => void;
  /** The one in the Studio, or the one that's `given`. */
  theme: Theme;
  given?: Given;
  /** Several apps someone checked, to go through. */
  picked?: string[];
  onSeveral?: (ids: string[]) => void;
  ready: boolean;
  companionConnected: boolean;
  go: (view: View) => void;
};
export function AppsPage(props: Props) {
  const { selected, onSelect, given, theme, ready, picked, onSeveral, go } =
    props;
  const [query, setQuery] = useState(""),
    [kind, setKind] = useState("All"),
    [way, setWay] = useState<Way | "all">("all"),
    // Kept while someone looks from app to app.
    [worn, setWorn] = useState("studio");
  const [several, setSeveral] = useState(picked);
  const top = useRef(0);
  // The hub's page asks for its own apps with /apps?with=hub.
  useEffect(() => {
    const asked = new URLSearchParams(location.search).get("with");
    // eslint-disable-next-line react-hooks/set-state-in-effect
    if (ways.some(({ id }) => id === asked)) setWay(asked as Way);
  }, []);
  // The app the questions go back to, and the way that was on there.
  const [asked, setAsked] = useState<{ id: string; way?: Way }>();
  if (selected === "faq") {
    const app = findApp(asked?.id);
    return (
      <div className="theme-page app-page">
        <AppsFaq
          from={app ? [app] : asked ? websites : []}
          back={app?.name ?? (asked ? anySite.name : "All apps")}
          onBack={() => onSelect(asked?.id)}
          go={go}
        />
        <div className="app-show">
          <AppStage
            id={asked?.id ?? websites}
            theme={presets.find(({ id }) => id === worn) ?? theme}
          />
        </div>
      </div>
    );
  }
  if (selected)
    return (
      <AppPage
        key={selected}
        {...props}
        app={findApp(selected)}
        first={
          asked?.id === selected ? asked.way : way === "all" ? undefined : way
        }
        onFaq={(way) => {
          setAsked({ id: selected, way });
          onSelect("faq");
        }}
        worn={worn}
        onWear={setWorn}
      />
    );
  if (given && picked?.length)
    return (
      <GetSeveral
        key={picked.join()}
        ids={picked}
        theme={theme}
        builtIn={given.builtIn}
        first={way === "all" ? undefined : way}
        ready={ready}
        onBack={() => onSelect()}
        onDone={given.onBack}
        go={go}
      />
    );
  const wanted = query.trim().toLowerCase(),
    fits = (app: { name: string; group: string }) =>
      (kind === "All" || app.group === kind) &&
      `${app.name} ${app.group}`.toLowerCase().includes(wanted);
  const only = kind === webProjects ? "file" : way;
  const list = !given
    ? byName
    : kind === webProjects
      ? projects
      : // They aren't apps, so only a search brings them up among those.
        wanted
        ? [...byName, ...projects]
        : byName;
  const found = list.filter(
    (app) =>
      fits(app) &&
      (only === "all" || ways.find((w) => w.id === only)!.has(app)),
  );
  const site =
    only === "all" &&
    !several &&
    (fits(anySite) ||
      (kind === "All" && "extension companion".includes(wanted)));
  const count = found.length + (site ? 1 : 0);
  const all =
    found.length > 0 && found.every(({ id }) => several?.includes(id));
  const toggle = (id: string) =>
    setSeveral((ids = []) =>
      ids.includes(id) ? ids.filter((other) => other !== id) : [...ids, id],
    );
  return (
    <List topRef={top}>
      {!given && <h1 className="sr-only">Apps</h1>}
      <div className="explore-head">
        {given && (
          <header className="theme-head get-head">
            <button
              className="icon-button"
              aria-label={`Back to ${given.backTo}`}
              title={`Back to ${given.backTo}`}
              onClick={given.onBack}
            >
              <ArrowLeft size={16} />
            </button>
            <ThemePreview size="chip" theme={theme} />
            <div>
              <h1>Get {given.name} for your apps</h1>
              <p>
                {several
                  ? "Check the apps you want it in"
                  : "Pick an app to see how"}
              </p>
            </div>
          </header>
        )}
        <div className="explore-bar apps-bar">
          <div className="explore-tabs" role="group" aria-label="Kinds of apps">
            {["All", ...kinds, ...(given ? [webProjects] : [])].map((name) => (
              <button
                key={name}
                aria-pressed={kind === name}
                onClick={() => setKind(name)}
              >
                {name}
              </button>
            ))}
          </div>
          <FaqButton
            onFaq={() => {
              setAsked(undefined);
              onSelect("faq");
            }}
          />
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
          {several ? (
            <div className="get-several">
              <button
                className="text-button"
                onClick={() =>
                  setSeveral(
                    all
                      ? several.filter((id) => !found.some((a) => a.id === id))
                      : [...new Set([...several, ...found.map((a) => a.id)])],
                  )
                }
              >
                {all ? "Select none" : `Select all ${found.length}`}
              </button>
              <button
                className="secondary-button"
                onClick={() => setSeveral(undefined)}
              >
                Cancel
              </button>
              <button
                className="primary-button"
                disabled={!several.length}
                onClick={() => onSeveral!(several)}
              >
                Continue{several.length ? ` with ${several.length}` : ""}
              </button>
            </div>
          ) : (
            <>
              {/* Files are all there is for web projects. */}
              <span className="explore-sort" hidden={kind === webProjects}>
                Works with
                <Choice
                  label="Show apps with"
                  value={way}
                  options={[
                    ["all", "Any"],
                    ...ways.map(({ id, label }): [Way, string] => [id, label]),
                  ]}
                  onChange={(next) => {
                    setWay(next);
                    setAsked(undefined);
                  }}
                />
              </span>
              {given && (
                <button
                  className="secondary-button"
                  onClick={() => setSeveral([])}
                >
                  <ListChecks size={14} />
                  Select several
                </button>
              )}
            </>
          )}
        </div>
      </div>
      <p className="explore-said explore-count" role="status">
        {count}{" "}
        {kind === webProjects ? "formats" : count === 1 ? "app" : "apps"}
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
              aria-pressed={several && several.includes(app.id)}
              onClick={() => (several ? toggle(app.id) : onSelect(app.id))}
            >
              <AppLogo id={app.id} />
              <strong>{app.name}</strong>
              <small>
                {ways
                  .filter((w) => w.has(app))
                  .map((w) => w.label)
                  .join(" · ")}
              </small>
              {several && (
                <i aria-hidden="true">
                  {several.includes(app.id) && <Check size={12} />}
                </i>
              )}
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
  given,
  ready,
  companionConnected,
  go,
  first,
  onFaq,
  worn,
  onWear,
}: Props & {
  onFaq: (way?: Way) => void;
  /** The way the list was showing, which it opens on. */
  first?: Way;
  /** None for any website. */
  app?: App;
  worn: string;
  onWear: (id: string) => void;
}) {
  const { id, name, group } = app ?? anySite;
  const theme = presets.find((preset) => preset.id === worn) ?? own;
  const has = app ? ways.filter((w) => w.has(app)) : [];
  const builtIn = worn !== "studio" || (given?.builtIn ?? false);
  const [order] = useWayOrder();
  const [way, setWay] = useState<Way | undefined>(
    has.some(({ id }) => id === first)
      ? first
      : given && app
        ? bestWay(app, builtIn, order)
        : has[0]?.id,
  );
  return (
    <div className="theme-page app-page">
      <section className="app-setup" aria-label={`Set up ${name}`}>
        <div className="app-top">
          <button className="app-back" onClick={() => onSelect()}>
            <ArrowLeft size={14} aria-hidden="true" />
            All apps
          </button>
          <FaqButton onFaq={() => onFaq(way)} />
        </div>
        <header>
          <AppLogo id={id} />
          <div>
            <h1>{name}</h1>
            <p>{group}</p>
          </div>
        </header>
        {!app && (
          <SiteSetup
            connected={companionConnected}
            go={go}
            give={
              given?.onCompanion && worn === "studio"
                ? { name: given.name, run: given.onCompanion }
                : undefined
            }
          />
        )}
        {has.length > 0 && (
          <div className="app-ways" role="group" aria-label="Ways to set it up">
            {has.map(({ id, label }) => {
              const { Icon, says } = about[id];
              return (
                <button
                  key={id}
                  aria-pressed={way === id}
                  disabled={has.length === 1}
                  onClick={() => setWay(id)}
                >
                  <Icon size={18} strokeWidth={1.6} aria-hidden="true" />
                  <strong>{label}</strong>
                  <small>{says(name)}</small>
                  <i aria-hidden="true" />
                </button>
              );
            })}
          </div>
        )}
        {way === "plugin" && (
          <PluginSetup
            app={app!}
            theme={given && theme}
            builtIn={builtIn}
            instead={app!.hub ? "Hub" : "Theme file"}
            onInstead={() => setWay(app!.hub ? "hub" : "file")}
          />
        )}
        {way === "hub" && (
          <HubSteps
            apps={[app!]}
            theme={theme}
            toImport={!!given && !builtIn}
          />
        )}
        {way === "file" && <FileSetup app={app!} theme={theme} ready={ready} />}
      </section>
      <div className="app-show">
        <AppStage id={id} theme={theme} />
        <ThemeStrip
          own={own}
          name={given?.name ?? "Your Studio"}
          worn={worn}
          onWear={onWear}
        />
      </div>
    </div>
  );
}
