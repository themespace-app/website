"use client";
import { slugify, type Theme } from "@core/theme";
import {
  ArrowLeft,
  Check,
  Download,
  File,
  FileDown,
  Puzzle,
} from "lucide-react";
import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import {
  bestWay,
  findApp,
  ways,
  waysFor,
  type App,
  type Way,
} from "@/lib/apps";
import { downloadBlob, zipFiles } from "@/lib/bundle";
import { packFor, type Stage } from "@/lib/guide";
import { pluginFiles } from "@/lib/plugin-pack";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { FileSetup, HubSteps, PluginSetup } from "./app-setup";
import { AppStage } from "./app-stage";
import { AppsFaq } from "./apps-faq";
import { FaqButton } from "./faq";
import { ThemePreview } from "./theme-preview";
import { Choice } from "./ui/choice";
import { useWayOrder } from "./use-way-order";
import { WayOrder } from "./way-order";

const heard = new Set<() => void>();
const listen = (tell: () => void) => {
  heard.add(tell);
  window.addEventListener("popstate", tell);
  return () => {
    heard.delete(tell);
    window.removeEventListener("popstate", tell);
  };
};
/**
 * The step someone is on and the apps they changed by hand: `at=kitty` and
 * `own=kitty.file`. In the address, so Back and a reload keep both.
 */
function useSteps() {
  const asked = new URLSearchParams(
    useSyncExternalStore(
      listen,
      () => location.search,
      () => "",
    ),
  );
  const write = (name: string, value: string, how: "push" | "replace") => {
    const url = new URL(location.href);
    if (value) url.searchParams.set(name, value);
    else url.searchParams.delete(name);
    // The commas between apps stay commas.
    const to = url.pathname + url.search.replaceAll("%2C", ",");
    window.history[`${how}State`]({}, "", to);
    heard.forEach((tell) => tell());
  };
  const own = Object.fromEntries(
    (asked.get("own") ?? "")
      .split(",")
      .filter(Boolean)
      .map((pair) => pair.split(".")),
  ) as Record<string, Way | undefined>;
  return {
    at: asked.get("at"),
    own,
    goTo: (at: string) => write("at", at, "push"),
    setOwn: (next: typeof own) =>
      write(
        "own",
        Object.entries(next)
          .map((pair) => pair.join("."))
          .join(),
        "replace",
      ),
  };
}

const choose = "choose";
const titles: Record<Way, string> = {
  hub: "Hub",
  plugin: "Plugins",
  file: "Theme files",
};
/** One app, all that start a stage, or the apps the hub does together. */
type Page = {
  key: string;
  name: string;
  way?: Way;
  apps: App[];
  /** The stage it starts, for all its apps. */
  all?: Stage;
};

/** One theme for several apps, a step at a time: the hub once, then app by app. */
export function GetSeveral({
  ids,
  theme,
  builtIn,
  first,
  ready,
  onBack,
  onDone,
  go,
}: {
  ids: string[];
  theme: Theme;
  builtIn: boolean;
  /** The way the list was showing. */
  first?: Way;
  ready: boolean;
  onBack: () => void;
  onDone: () => void;
  go: (view: View) => void;
}) {
  const apps = ids.map((id) => findApp(id)!);
  const offered = ways.filter(({ id }) =>
    apps.some((app) => waysFor(app, builtIn).some((way) => way.id === id)),
  );
  const { at, own, goTo, setOwn } = useSteps();
  const [kept, keep] = useWayOrder(),
    [front, setFront] = useState(first),
    [seen, setSeen] = useState<string>();
  const order = front ? [front, ...kept.filter((id) => id !== front)] : kept;
  const wayOf = (app: App) =>
    waysFor(app, builtIn).find(({ id }) => id === own[app.id])?.id ??
    bestWay(app, builtIn, order);
  const by = (way: Way) => apps.filter((app) => wayOf(app) === way);
  const stage = (way: Stage): Page[] => {
    const apps = by(way);
    return [
      // One app needs no page for all of them.
      ...(apps.length > 1
        ? [{ key: way, name: titles[way], way, apps, all: way }]
        : []),
      ...apps.map((app) => ({ key: app.id, name: app.name, way, apps: [app] })),
    ];
  };
  const inHub = by("hub");
  const pages: Page[] = [
    // Nothing to choose when every app has one way.
    ...(apps.some((app) => waysFor(app, builtIn).length > 1)
      ? [{ key: choose, name: "Choose", apps }]
      : []),
    ...(inHub.length
      ? [{ key: "hub", name: "Hub", way: "hub" as const, apps: inHub }]
      : []),
    ...stage("plugin"),
    ...stage("file"),
  ];
  // The questions are a step of their own in the address, and go back to this one.
  const [from, setFrom] = useState<string>();
  const asking = at === "faq";
  const here = Math.max(
    0,
    pages.findIndex(({ key }) => key === (asking ? from : at)),
  );
  const page = pages[here],
    after = pages[here + 1],
    beyond = pages.slice(here).find(({ way }) => way !== page.way),
    alike = pages.filter(({ way, all }) => way === page.way && !all),
    shown = page.apps.find(({ id }) => id === seen) ?? page.apps[0];
  // The apps whose files someone has, in a stage's ZIP.
  const [packed, setPacked] = useState<string[]>([]);
  const has = page.apps.every(({ id }) => packed.includes(`${page.way}.${id}`));
  // Back from a stage passes the apps that came in the one before's ZIP.
  const last = pages[here - 1],
    before =
      last &&
      last.way !== page.way &&
      packed.includes(`${last.way}.${last.key}`)
        ? pages.find(({ way }) => way === last.way)
        : last;
  const [getting, setGetting] = useState<"" | "now" | "failed">("");
  const pack = page.all && `${slugify(theme.name)}-${slugify(page.name)}`;
  async function download(way: Stage) {
    setGetting("now");
    try {
      const plugins = way === "plugin" ? await pluginFiles(page.apps) : [];
      downloadBlob(
        `${pack}.zip`,
        zipFiles(pack!, packFor(theme, way, page.apps, plugins)),
        "application/zip",
      );
      setPacked([...packed, ...page.apps.map(({ id }) => `${way}.${id}`)]);
      setGetting("");
    } catch {
      setGetting("failed");
    }
  }
  const steps = [
    ...(pages[0].key === choose ? [{ id: undefined, name: "Choose" }] : []),
    ...offered.map(({ id }) => ({ id, name: titles[id] })),
  ];
  const changed = apps.filter(({ id }) => own[id]).length;

  // A new step starts at its top, and is read out.
  const title = useRef<HTMLHeadingElement>(null),
    was = useRef(page.key);
  useEffect(() => {
    if (was.current === page.key) return;
    was.current = page.key;
    title.current?.focus({ preventScroll: true });
    title.current?.closest(".app-setup")?.scrollTo(0, 0);
    title.current?.closest(".theme-page")?.scrollTo(0, 0);
    window.scrollTo(0, 0);
  }, [page.key]);

  // The tab that's on is in view, however many there are.
  const tabs = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const on = tabs.current?.querySelector<HTMLElement>(
      '[aria-pressed="true"]',
    );
    if (on)
      tabs.current!.scrollLeft =
        on.offsetLeft -
        tabs.current!.offsetLeft -
        tabs.current!.clientWidth / 3;
  }, [page.key, asking]);

  if (asking)
    return (
      <div className="theme-page app-page">
        <AppsFaq
          from={page.apps}
          back={page.key === choose ? "Choose" : page.name}
          onBack={() => goTo(page.key)}
          go={go}
        />
        <div className="app-show">
          <AppStage id={shown.id} theme={theme} />
        </div>
      </div>
    );
  return (
    <div className="theme-page app-page">
      <section className="app-setup" aria-label={page.name}>
        <div className="app-top">
          <button className="app-back" onClick={onBack}>
            <ArrowLeft size={14} aria-hidden="true" />
            All apps
          </button>
          <FaqButton
            onFaq={() => {
              setFrom(page.key);
              goTo("faq");
            }}
          />
        </div>
        {steps.length > 1 && (
          <ol className="get-steps" aria-label="Steps">
            {steps.map(({ id, name }) => {
              const start = pages.findIndex(({ way }) => way === id);
              return (
                <li key={name}>
                  <button
                    disabled={start < 0}
                    aria-current={page.way === id ? "step" : undefined}
                    data-past={
                      (start >= 0 && start < here && page.way !== id) ||
                      undefined
                    }
                    onClick={() => goTo(pages[start].key)}
                  >
                    {name}
                  </button>
                </li>
              );
            })}
          </ol>
        )}
        {alike.length > 1 && (
          <div
            ref={tabs}
            className="explore-tabs get-inner"
            role="group"
            aria-label={page.way && titles[page.way]}
          >
            {pages
              .filter(({ way }) => way === page.way)
              .map(({ key, name, all }) => (
                <button
                  key={key}
                  aria-pressed={key === page.key}
                  onClick={() => goTo(key)}
                >
                  {all ? "All" : name}
                </button>
              ))}
          </div>
        )}
        <header>
          {page.key === choose ? (
            <span className="app-logo">
              <ThemePreview size="chip" theme={theme} />
            </span>
          ) : page.all ? (
            <span className="app-logo">
              {page.all === "plugin" ? (
                <Puzzle size={28} strokeWidth={1.5} />
              ) : (
                <FileDown size={28} strokeWidth={1.5} />
              )}
            </span>
          ) : (
            <AppLogo id={page.way === "hub" ? "websites" : page.key} />
          )}
          <div>
            <h1 ref={title} tabIndex={-1}>
              {page.key === choose
                ? `${theme.name} for ${apps.length} ${apps.length === 1 ? "app" : "apps"}`
                : page.all === "plugin"
                  ? `Plugins for ${page.apps.length} apps`
                  : page.all
                    ? `Theme files for ${page.apps.length} apps`
                    : page.name}
            </h1>
            <p>
              {page.key === choose
                ? "How do you want to add it?"
                : page.all
                  ? "Get them together, or go app by app"
                  : page.way === "hub"
                    ? `${theme.name} for ${inHub.length === 1 ? inHub[0].name : `${inHub.length} apps`}`
                    : page.way === "plugin"
                      ? "Plugin"
                      : "Theme file"}
            </p>
          </div>
        </header>
        {page.key === choose && (
          <>
            {offered.length > 1 && (
              <div className="get-prefer">
                Preference
                <WayOrder
                  order={order.filter((id) => offered.some((w) => w.id === id))}
                  onChange={(next) => {
                    // One that isn't offered here keeps its place.
                    const rest = [...next];
                    setFront(undefined);
                    keep(
                      order.map((id) =>
                        next.includes(id) ? rest.shift()! : id,
                      ),
                    );
                  }}
                />
                {changed > 0 && (
                  <button
                    className="text-button"
                    aria-label={`Reset ${changed} changed`}
                    onClick={() => setOwn({})}
                  >
                    Reset
                  </button>
                )}
              </div>
            )}
            <ul className="get-list">
              {apps.map((app) => {
                const can = waysFor(app, builtIn);
                return (
                  <li key={app.id}>
                    <button
                      aria-pressed={shown.id === app.id}
                      onClick={() => setSeen(app.id)}
                    >
                      <AppLogo id={app.id} />
                      <span>{app.name}</span>
                    </button>
                    {can.length > 1 ? (
                      <Choice
                        label={`How to add it to ${app.name}`}
                        value={wayOf(app)}
                        options={can.map(({ id, label }): [Way, string] => [
                          id,
                          label,
                        ])}
                        onChange={(next) => {
                          const others = { ...own };
                          delete others[app.id];
                          // Back on its preferred way, it isn't changed any more.
                          setOwn(
                            next === bestWay(app, builtIn, order)
                              ? others
                              : { ...others, [app.id]: next },
                          );
                          setSeen(app.id);
                        }}
                      />
                    ) : (
                      <small>{can[0].label}</small>
                    )}
                  </li>
                );
              })}
            </ul>
          </>
        )}
        {page.way === "hub" && (
          <HubSteps
            apps={inHub}
            seen={shown.id}
            onSee={setSeen}
            theme={theme}
            toImport={!builtIn}
          />
        )}
        {page.all && (
          <>
            <div className="app-files">
              <ul aria-label="Files">
                <li>
                  <File size={14} aria-hidden="true" />
                  {pack}.zip
                </li>
              </ul>
              <button
                className="primary-button"
                disabled={!ready || getting === "now"}
                onClick={() => void download(page.all!)}
              >
                {has ? <Check size={14} /> : <Download size={14} />}
                {getting === "now"
                  ? "Downloading"
                  : has
                    ? "Downloaded"
                    : "Download all"}
              </button>
            </div>
            <p
              className="get-said"
              role="status"
              data-bad={getting === "failed" || undefined}
            >
              {getting === "failed"
                ? "That didn\u2019t work. Try again, or go app by app."
                : "With a guide for every app."}
            </p>
            <ul className="get-list">
              {page.apps.map((app) => (
                <li key={app.id}>
                  <AppLogo id={app.id} />
                  <span>{app.name}</span>
                  <small>
                    {page.all === "file" ||
                    app.plugin!.steps.some(({ copy }) => copy)
                      ? "Files and steps"
                      : "Steps"}
                  </small>
                </li>
              ))}
            </ul>
          </>
        )}
        {page.way === "plugin" && !page.all && (
          <PluginSetup
            key={page.key}
            app={shown}
            packed={has}
            theme={theme}
            builtIn
          />
        )}
        {page.way === "file" && !page.all && (
          <FileSetup
            key={page.key}
            app={shown}
            packed={has}
            theme={theme}
            ready={ready}
          />
        )}
        <div className="get-nav">
          {before && (
            <button
              className="secondary-button"
              onClick={() => goTo(before.key)}
            >
              Back
            </button>
          )}
          {page.all && (
            <button
              className="secondary-button"
              onClick={() => goTo(after.key)}
            >
              App by app
            </button>
          )}
          {/* A page for a whole stage goes on to the next one. */}
          {((next) => (
            <button
              className={
                page.all && !has ? "secondary-button" : "primary-button"
              }
              onClick={() => (next ? goTo(next.key) : onDone())}
            >
              {next
                ? `Next: ${next.way && next.way !== page.way ? titles[next.way] : next.name}`
                : "Done"}
            </button>
          ))(page.all ? beyond : after)}
        </div>
      </section>
      <div className="app-show">
        <AppStage id={shown.id} theme={theme} />
      </div>
    </div>
  );
}
