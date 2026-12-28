"use client";
import { getTarget } from "@core/targets";
import type { Theme } from "@core/theme";
import {
  ArrowLeft,
  Download,
  ExternalLink,
  LayoutGrid,
  Plug,
  Search,
} from "lucide-react";
import { useEffect, useRef, useState } from "react";
import {
  apps,
  findApp,
  github,
  hubApps,
  pluginApps,
  stores,
  websites,
  type App,
} from "@/lib/apps";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { CopyCode } from "./copy-code";

const ways = [
  { id: "plugin", label: "Plugin", icon: Plug, has: (a: App) => !!a.plugin },
  { id: "hub", label: "Hub", icon: LayoutGrid, has: (a: App) => a.hub },
  {
    id: "file",
    label: "Theme file",
    icon: Download,
    has: (a: App) => !!a.file,
  },
];

type Props = {
  /** The app in the address, or none yet. */
  selected?: string;
  onSelect: (id?: string) => void;
  theme: Theme;
  ready: boolean;
  companionConnected: boolean;
  onPreview: (target: string) => void;
  onDownload: (target: string) => void;
  go: (view: View) => void;
};
export function AppsPage(props: Props) {
  const { selected, onSelect } = props;
  const [query, setQuery] = useState(""),
    [way, setWay] = useState("all");
  // An address that names an app shows where it is in the list.
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => {
    list.current
      ?.querySelector("[aria-current]")
      ?.scrollIntoView({ block: "nearest" });
  }, []);
  const wanted = query.trim().toLowerCase(),
    named = (name: string) => name.toLowerCase().includes(wanted),
    found = apps.filter(
      (app) =>
        named(`${app.name} ${app.group}`) &&
        (way === "all" || ways.find((w) => w.id === way)!.has(app)),
    ),
    groups = [...new Set(found.map((app) => app.group))],
    showSites =
      way === "all" && named("any website browser extension companion");
  // On a wide screen something is always open beside the list.
  const open = selected === websites ? undefined : findApp(selected);
  return (
    <div className="apps" data-open={!!selected || undefined}>
      <div className="apps-list">
        <div className="apps-tools">
          <h1>Apps</h1>
          <div className="search-field">
            <Search size={16} />
            <input
              aria-label="Find an app"
              placeholder="Find an app"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
            />
          </div>
          <div className="segments" role="group" aria-label="Show apps with">
            {[
              { id: "all", label: "All", count: apps.length + 1 },
              { id: "plugin", label: "Plugin", count: pluginApps.length },
              { id: "hub", label: "Hub", count: hubApps.length },
              {
                id: "file",
                label: "Theme file",
                count: apps.filter((a) => a.file).length,
              },
            ].map((f) => (
              <button
                key={f.id}
                aria-pressed={way === f.id}
                onClick={() => setWay(f.id)}
              >
                {f.label} <small>{f.count}</small>
              </button>
            ))}
          </div>
        </div>
        <div className="apps-scroll" ref={list}>
          {showSites && (
            <button
              className="app-row"
              aria-current={selected === websites || undefined}
              onClick={() => onSelect(websites)}
            >
              <AppLogo id={websites} name="Any website" />
              <span>Any website</span>
              <small>Browser extension</small>
            </button>
          )}
          {groups.map((group) => (
            <section key={group} aria-label={group}>
              <h2>{group}</h2>
              {found
                .filter((app) => app.group === group)
                .map((app) => (
                  <button
                    key={app.id}
                    className="app-row"
                    aria-current={
                      (open ?? (selected ? undefined : apps[0]))?.id ===
                        app.id || undefined
                    }
                    onClick={() => onSelect(app.id)}
                  >
                    <AppLogo id={app.id} name={app.name} />
                    <span>{app.name}</span>
                    {ways.map((w) => (
                      <i key={w.id}>
                        {w.has(app) && (
                          <>
                            <w.icon size={15} strokeWidth={1.5} aria-hidden />
                            <span className="sr-only">{w.label}</span>
                          </>
                        )}
                      </i>
                    ))}
                  </button>
                ))}
            </section>
          ))}
          {!found.length && !showSites && (
            <div className="apps-none">
              <p>No app here by that name.</p>
              <button
                className="secondary-button"
                onClick={() => {
                  setQuery("");
                  setWay("all");
                }}
              >
                Show all apps
              </button>
            </div>
          )}
        </div>
      </div>
      <div className="apps-detail" key={selected}>
        <button className="apps-back" onClick={() => onSelect()}>
          <ArrowLeft size={16} /> All apps
        </button>
        {selected === websites ? (
          <Websites connected={props.companionConnected} go={props.go} />
        ) : (
          <Detail {...props} app={open ?? apps[0]} />
        )}
      </div>
    </div>
  );
}

function Detail({
  app,
  theme,
  ready,
  onPreview,
  onDownload,
  go,
}: Props & { app: App }) {
  const target = app.file ? getTarget(app.file) : undefined;
  return (
    <>
      <div className="app-title">
        <AppLogo id={app.id} name={app.name} />
        <h2>{app.name}</h2>
      </div>
      {app.plugin && (
        <section className="app-way">
          <h3>
            <Plug size={16} strokeWidth={1.5} /> Plugin
          </h3>
          <p>
            Pick a theme without leaving {app.name}. {app.plugin.open}
          </p>
          {app.plugin.steps.map((step) => (
            <div key={step.code}>
              {step.text && <small>{step.text}</small>}
              <CopyCode code={step.code} label={step.text ?? "the command"} />
            </div>
          ))}
          {app.plugin.note && <p>{app.plugin.note}</p>}
          <a
            className="secondary-button"
            href={github + app.plugin.repo}
            target="_blank"
            rel="noopener noreferrer"
          >
            GitHub <ExternalLink size={14} />
          </a>
        </section>
      )}
      {app.hub && (
        <section className="app-way">
          <h3>
            <LayoutGrid size={16} strokeWidth={1.5} /> Hub
          </h3>
          <p>
            Change {app.name} together with your other apps
            {app.plugin ? ". It adds the plugin for you." : "."}
          </p>
          <button className="secondary-button" onClick={() => go("hub")}>
            See the hub
          </button>
        </section>
      )}
      {target && (
        <section className="app-way">
          <h3>
            <Download size={16} strokeWidth={1.5} /> Theme file
          </h3>
          <p>
            {target.category === "Web frameworks"
              ? `${theme.name}, from your Studio, for your own project.`
              : `${theme.name}, from your Studio, to install in ${app.name} yourself.`}
          </p>
          {target.limitation && <p>{target.limitation}</p>}
          <div className="home-actions">
            <button
              className="secondary-button"
              disabled={!ready}
              onClick={() => onDownload(target.id)}
            >
              Download
            </button>
            <button
              className="secondary-button"
              onClick={() => onPreview(target.id)}
            >
              Preview
            </button>
            <a
              className="text-button"
              href={target.docs}
              target="_blank"
              rel="noopener noreferrer"
            >
              {app.name}&apos;s own guide <ExternalLink size={14} />
            </a>
          </div>
        </section>
      )}
    </>
  );
}

function Websites({
  connected,
  go,
}: {
  connected: boolean;
  go: (view: View) => void;
}) {
  return (
    <>
      <div className="app-title">
        <AppLogo id={websites} name="Any website" />
        <h2>Any website</h2>
      </div>
      <section className="app-way">
        <h3>ThemeSpace Companion</h3>
        <p>
          A browser extension that puts your theme on the sites you visit. Give
          a site its own theme, or take one from its colors.
        </p>
        <div className="home-actions">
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
        </div>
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
            choose Load Temporary Add-on and pick <code>manifest.json</code>.
            Then press Enable ThemeSpace sync in the popup.
          </p>
        </details>
      </section>
    </>
  );
}
