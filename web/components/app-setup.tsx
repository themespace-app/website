"use client";
import { generateTarget } from "@core/exporters";
import { getTarget } from "@core/targets";
import { slugify, type Theme } from "@core/theme";
import { Check, ChevronDown, Download, ExternalLink, File } from "lucide-react";
import { useState, type ReactNode } from "react";
import { github, hubReleased, stores, type App } from "@/lib/apps";
import { downloadBlob, zipFiles } from "@/lib/bundle";
import { copyStep, marked, where } from "@/lib/guide";
import { useSystem } from "@/lib/system";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { CopyCode } from "./copy-code";
import { HubDownload } from "./hub-download";
import { ThemePreview } from "./theme-preview";

/** Draws `code` and [Key] as those. */
function Rich({ text }: { text: string }) {
  return text
    .split(/(`[^`]+`|\[[^\]]+\])/)
    .map((part, i) =>
      part[0] === "`" ? (
        <code key={i}>{part.slice(1, -1)}</code>
      ) : part[0] === "[" ? (
        <kbd key={i}>{part.slice(1, -1)}</kbd>
      ) : (
        part
      ),
    );
}
/** What a page ends with, at the foot of its column. */
export function Facts({ children }: { children: ReactNode }) {
  return <dl className="app-facts app-foot">{children}</dl>;
}
export function Fact({
  name,
  children,
}: {
  name: string;
  children: ReactNode;
}) {
  return (
    <div>
      <dt>{name}</dt>
      <dd>{children}</dd>
    </div>
  );
}
/** Questions that open in place, one at a time. */
export function More({ children }: { children: ReactNode }) {
  return <div className="app-more">{children}</div>;
}
export function Ask({ name, children }: { name: string; children: ReactNode }) {
  return (
    <details name="app-more">
      <summary>
        {name}
        <ChevronDown size={16} aria-hidden="true" />
      </summary>
      <div>{children}</div>
    </details>
  );
}
export function Out({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a className="out" href={href} target="_blank" rel="noopener noreferrer">
      {children}
      <ExternalLink size={12} aria-hidden="true" />
    </a>
  );
}

/** The step that picks a theme, with what it looks like at its end. */
function PickTheme({ theme, each }: { theme: Theme; each?: boolean }) {
  return (
    <p className="app-line">
      Pick a theme{each && " for each"}
      <span>
        {theme.name}
        <ThemePreview size="chip" theme={theme} />
      </span>
    </p>
  );
}

export function PluginSetup({
  app,
  packed,
  theme,
  builtIn,
  instead,
  onInstead,
}: {
  app: App;
  /** It was downloaded with others, in a ZIP. */
  packed?: boolean;
  /** The one someone came to get. */
  theme?: Theme;
  /** Plugins are offline: they have the themes that come with them. */
  builtIn: boolean;
  /** The way that does have it. */
  instead?: string;
  onInstead?: () => void;
}) {
  const plugin = app.plugin!;
  return (
    <>
      {theme && !builtIn && (
        <p>
          {theme.name} isn&apos;t in this plugin. To get it, use the{" "}
          <button className="text-button" onClick={onInstead}>
            {instead}
          </button>
          .
        </p>
      )}
      <ol className="app-steps">
        {plugin.steps.map(({ text = "Terminal", code, copy }) =>
          packed && copy ? (
            <li key={code}>
              <p>
                <Rich
                  text={copyStep(app, copy).replace(/^C/, "From the ZIP, c")}
                />
              </p>
            </li>
          ) : (
            <li key={code}>
              <p>{where(text)}</p>
              <CopyCode code={code} label={text} />
            </li>
          ),
        )}
        <li>
          <p>
            <Rich text={plugin.open} />
          </p>
        </li>
        {theme && (
          <li>
            {builtIn ? (
              <PickTheme theme={theme} />
            ) : (
              <p>Pick any of its themes</p>
            )}
          </li>
        )}
      </ol>
      {plugin.note && (
        <More>
          <Ask name="Good to know">{plugin.note}</Ask>
        </More>
      )}
      <Facts>
        {plugin.needs && <Fact name="Works with">{plugin.needs}</Fact>}
        <Fact name="Source">
          <Out href={github + plugin.repo}>{plugin.repo}</Out>
        </Fact>
      </Facts>
    </>
  );
}

/** What to do with the hub, step by step: once, however many apps it's for. */
export function HubSteps({
  apps,
  seen,
  onSee,
  theme,
  toImport,
  go,
}: {
  apps: App[];
  /** The one in the preview, when there are several. */
  seen?: string;
  onSee?: (id: string) => void;
  theme: Theme;
  /** The hub doesn't come with it. */
  toImport: boolean;
  go: (view: View) => void;
}) {
  const here = useSystem(),
    several = apps.length > 1;
  return (
    <>
      <ol className="app-steps">
        <li>
          <p>Get the hub</p>
          <div className="app-hub">
            <AppLogo id="websites" />
            <span>ThemeSpace for {here}</span>
            <HubDownload system={here} />
          </div>
        </li>
        <li>
          {several ? (
            <>
              <p>Click Add apps and add these</p>
              <div className="get-chips" role="group" aria-label="Preview">
                {apps.map(({ id, name }) => (
                  <button
                    key={id}
                    aria-pressed={seen === id}
                    onClick={() => onSee?.(id)}
                  >
                    <AppLogo id={id} />
                    {name}
                  </button>
                ))}
              </div>
            </>
          ) : (
            <p className="app-line">
              Add {apps[0].name}
              <AppLogo id={apps[0].id} />
            </p>
          )}
        </li>
        {toImport && (
          <li>
            <p>
              Import {theme.name} <small>Under Account in the hub</small>
            </p>
            <div className="app-files">
              <ul aria-label="Files">
                <li>
                  <File size={14} aria-hidden="true" />
                  {slugify(theme.name)}.json
                </li>
              </ul>
              <button
                className="primary-button"
                onClick={() =>
                  downloadBlob(
                    `${slugify(theme.name)}.json`,
                    JSON.stringify(theme, null, 2),
                    "application/json",
                  )
                }
              >
                <Download size={14} />
                Download
              </button>
            </div>
          </li>
        )}
        <li>
          <PickTheme theme={theme} each={several} />
        </li>
        <li>
          <p>
            {several ? "Sync them" : "Sync it with another app"}{" "}
            <small>Optional</small>
          </p>
        </li>
      </ol>
      <More>
        <Ask name="How does syncing work?">
          Drop one app on another in the hub to make a group. Pick its light and
          dark theme, and every app in it changes.{" "}
          <button className="text-button" onClick={() => go("hub")}>
            Try it
          </button>
        </Ask>
        <Ask name="Can I undo it?">
          Yes, every change. Your settings files come back as they were.
        </Ask>
      </More>
      <Facts>
        <Fact name="Works with">
          {hubReleased ? "Linux, macOS and Windows" : "Linux"}
        </Fact>
        <Fact name="Source">
          <Out href={`${github}hub`}>hub</Out>
        </Fact>
      </Facts>
    </>
  );
}

export function FileSetup({
  app,
  packed,
  theme,
  ready,
}: {
  app: App;
  /** They were downloaded with others, in a ZIP. */
  packed?: boolean;
  theme: Theme;
  ready: boolean;
}) {
  const target = getTarget(app.file!)!;
  const [saved, setSaved] = useState("");
  const all = generateTarget(theme, target.id),
    files = all.filter((file) => file.path !== "README.md"),
    // One file needs no ZIP.
    only = files.length === 1 ? files[0] : undefined,
    pack = `${slugify(theme.name)}-${target.id}`;
  const done = saved === theme.name;
  return (
    <>
      <ol className="app-steps">
        <li>
          <p>
            {packed
              ? `Find ${files.length === 1 ? "this file" : "these files"} in the ZIP`
              : files.length === 1
                ? "Download the file"
                : `Download the ${files.length} files`}
          </p>
          <div className="app-files">
            <ul aria-label="Files">
              {files.map(({ path }) => (
                <li key={path}>
                  <File size={14} aria-hidden="true" />
                  {packed ? `${target.id}/${path}` : path}
                </li>
              ))}
            </ul>
            {!packed && (
              <button
                className="primary-button"
                disabled={!ready}
                onClick={() => {
                  if (only) downloadBlob(only.path, only.content);
                  else
                    downloadBlob(
                      `${pack}.zip`,
                      zipFiles(pack, all),
                      "application/zip",
                    );
                  setSaved(theme.name);
                }}
              >
                {done ? <Check size={14} /> : <Download size={14} />}
                {done ? "Downloaded" : `Download ${theme.name}`}
              </button>
            )}
          </div>
        </li>
        <li>
          <p>
            <Rich text={marked(target.install)} />
          </p>
        </li>
      </ol>
      {target.limitation && (
        <More>
          <Ask name="Good to know">{target.limitation}</Ask>
        </More>
      )}
      <Facts>
        <Fact name="Guide">
          <Out href={target.docs}>
            {new URL(target.docs).hostname.replace(/^www\./, "")}
          </Out>
        </Fact>
      </Facts>
    </>
  );
}

export function SiteSetup({
  connected,
  go,
  give,
}: {
  connected: boolean;
  /** Keeps the theme someone came for in the extension. */
  give?: { name: string; run: () => void };
  go: (view: View) => void;
}) {
  return (
    <>
      <p>
        ThemeSpace Companion puts your theme on the sites you visit. Give a site
        its own theme, or take one from its colors.
      </p>
      <div className="app-stores">
        <a href={stores.chrome} target="_blank" rel="noopener noreferrer">
          <AppLogo id="chromium" />
          Chrome Web Store
          <ExternalLink size={14} aria-hidden="true" />
        </a>
        <a href={stores.firefox} target="_blank" rel="noopener noreferrer">
          <AppLogo id="firefox" />
          Firefox Add-ons
          <ExternalLink size={14} aria-hidden="true" />
        </a>
      </div>
      {give && (
        <p>
          It&apos;s connected.{" "}
          <button className="text-button" onClick={give.run}>
            Save {give.name} to it
          </button>
        </p>
      )}
      {connected && !give && (
        <p>
          It&apos;s connected: sites you visit follow your Studio as you edit.{" "}
          <button className="text-button" onClick={() => go("studio")}>
            Open the Studio
          </button>
        </p>
      )}
      <More>
        <Ask name="Install it from a file">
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
        </Ask>
      </More>
      <Facts>
        <Fact name="Source">
          <Out href={`${github}browser-extension`}>browser-extension</Out>
        </Fact>
      </Facts>
    </>
  );
}
