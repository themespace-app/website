"use client";
import { slugify, type Theme } from "@core/theme";
import { ArrowLeft, Download } from "lucide-react";
import { useState } from "react";
import { bestWay, findApp, ways, waysFor, type Way } from "@/lib/apps";
import { downloadBlob, zipFiles } from "@/lib/bundle";
import { packFor } from "@/lib/guide";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { FileSetup, HubSteps, PluginSetup } from "./app-setup";
import { ThemePreview } from "./theme-preview";
import { Choice } from "./ui/choice";
import { useWayOrder } from "./use-way-order";
import { WayOrder } from "./way-order";

/** One theme for several apps: how to add it to each, and one download. */
export function GetSeveral({
  ids,
  theme,
  builtIn,
  first,
  ready,
  onBack,
  go,
}: {
  ids: string[];
  theme: Theme;
  builtIn: boolean;
  /** The way the list was showing. */
  first?: Way;
  ready: boolean;
  onBack: () => void;
  go: (view: View) => void;
}) {
  const apps = ids.map((id) => findApp(id)!);
  const offered = ways.filter(({ id }) =>
    apps.some((app) => waysFor(app, builtIn).some((way) => way.id === id)),
  );
  const [kept, keep] = useWayOrder(),
    [front, setFront] = useState(first),
    // The ones changed by themselves
    [own, setOwn] = useState<Record<string, Way>>({});
  const order = front ? [front, ...kept.filter((id) => id !== front)] : kept;
  const changed = Object.keys(own).length;
  const picks = apps.map((app) => ({
    app,
    way: own[app.id] ?? bestWay(app, builtIn, order),
  }));
  const files = picks.filter(({ way }) => way === "file").length;
  const name = slugify(theme.name);
  return (
    <div className="explore">
      <div className="explore-head">
        <header className="theme-head">
          <button
            className="icon-button"
            aria-label="Back to the apps"
            title="Back to the apps"
            onClick={onBack}
          >
            <ArrowLeft size={16} />
          </button>
          <ThemePreview size="chip" theme={theme} />
          <div>
            <h1>
              {theme.name} for {apps.length}{" "}
              {apps.length === 1 ? "app" : "apps"}
            </h1>
            <p>
              {!files
                ? "One ZIP with a guide"
                : files === apps.length
                  ? "One ZIP with a guide and the theme files"
                  : `One ZIP with a guide, and theme files for ${files} of them`}
            </p>
          </div>
        </header>
        <div className="explore-find get-prefer">
          {offered.length > 1 && (
            <>
              <span>Preference</span>
              <WayOrder
                order={order.filter((id) => offered.some((w) => w.id === id))}
                onChange={(next) => {
                  // One that isn't offered here keeps its place.
                  const rest = [...next];
                  setFront(undefined);
                  keep(
                    order.map((id) => (next.includes(id) ? rest.shift()! : id)),
                  );
                }}
              />
              {changed ? (
                <small>
                  {changed} changed by hand
                  <button className="text-button" onClick={() => setOwn({})}>
                    Reset
                  </button>
                </small>
              ) : (
                <small>Or choose for each app</small>
              )}
            </>
          )}
          <button
            className="primary-button"
            disabled={!ready}
            onClick={() =>
              downloadBlob(
                `${name}.zip`,
                zipFiles(name, packFor(theme, picks, builtIn)),
                "application/zip",
              )
            }
          >
            <Download size={14} />
            Download ZIP
          </button>
        </div>
      </div>
      <div className="get-apps">
        {picks.map(({ app, way }) => {
          const can = waysFor(app, builtIn);
          return (
            <section
              key={app.id}
              className="get-app app-setup"
              aria-label={app.name}
            >
              <header>
                <AppLogo id={app.id} />
                <h2>{app.name}</h2>
                {can.length > 1 ? (
                  <Choice
                    label={`How to add it to ${app.name}`}
                    value={way}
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
                          : { ...own, [app.id]: next },
                      );
                    }}
                  />
                ) : (
                  <small>{can[0].label}</small>
                )}
              </header>
              {way === "plugin" && (
                <PluginSetup plugin={app.plugin!} theme={theme} builtIn brief />
              )}
              {way === "hub" && (
                <HubSteps
                  app={app}
                  theme={theme}
                  toImport={!builtIn}
                  go={go}
                  brief
                />
              )}
              {way === "file" && (
                <FileSetup app={app} theme={theme} ready={ready} brief />
              )}
            </section>
          );
        })}
      </div>
    </div>
  );
}
