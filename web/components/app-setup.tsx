"use client";
import { showCode } from "@core/codes";
import { generateTarget } from "@core/exporters";
import { installSteps } from "@core/install";
import { getTarget } from "@core/targets";
import { slugify, type Theme } from "@core/theme";
import { Check, Download, ExternalLink, File } from "lucide-react";
import { useState, type ReactNode } from "react";
import { github, hubReleased, stores, type App, type Found } from "@/lib/apps";
import { downloadBlob, zipFiles } from "@/lib/bundle";
import { copyStep, where } from "@/lib/guide";
import { useSystem } from "@/lib/system";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { CopyCode } from "./copy-code";
import { HubDownload } from "./hub-download";
import { ThemePreview } from "./theme-preview";

/** Draws `code`, **a menu** and [Key] as those. */
function Rich({ text }: { text: string }) {
  return text
    .split(/(`[^`]+`|\*\*[^*]+\*\*|\[[^\]]+\])/)
    .map((part, i) =>
      part[0] === "`" ? (
        <code key={i}>{part.slice(1, -1)}</code>
      ) : part.startsWith("**") ? (
        <b key={i}>{part.slice(2, -2)}</b>
      ) : part[0] === "[" ? (
        <kbd key={i}>{part.slice(1, -1)}</kbd>
      ) : (
        part
      ),
    );
}
/** Files to get, and under them what gets them. */
export function Files({
  names,
  children,
}: {
  names: string[];
  children?: ReactNode;
}) {
  return (
    <div className="app-files">
      <ul aria-label="Files">
        {names.map((name) => (
          <li key={name}>
            <File size={14} aria-hidden="true" />
            {name}
          </li>
        ))}
      </ul>
      {children}
    </div>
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
export function Out({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a className="out" href={href} target="_blank" rel="noopener noreferrer">
      {children}
      <ExternalLink size={12} aria-hidden="true" />
    </a>
  );
}

/** The step that picks a theme, with what it looks like at its end. */
function PickTheme({ theme }: { theme: Theme }) {
  return (
    <p className="app-line">
      Pick a theme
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
  found: { builtIn, code },
  instead,
  onInstead,
}: {
  app: App;
  /** It was downloaded with others, in a ZIP. */
  packed?: boolean;
  /** The one someone came to get. */
  theme?: Theme;
  found: Found;
  /** The way that does have it. */
  instead?: string;
  onInstead?: () => void;
}) {
  const plugin = app.plugin!,
    online = !builtIn && code && plugin.online;
  return (
    <>
      {theme && !builtIn && !online && (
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
        {plugin.open.map((text) => (
          <li key={text}>
            <p>
              <Rich text={text} />
            </p>
          </li>
        ))}
        {theme && online && (
          <li>
            <p>
              <Rich text={`${online} \`${showCode(code)}\``} />
            </p>
          </li>
        )}
        {theme && (
          <li>
            {builtIn || online ? (
              <PickTheme theme={theme} />
            ) : (
              <p>Pick any of its themes</p>
            )}
          </li>
        )}
      </ol>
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
}: {
  apps: App[];
  /** The one in the preview, when there are several. */
  seen?: string;
  onSee?: (id: string) => void;
  theme: Theme;
  /** The hub doesn't come with it. */
  toImport: boolean;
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
            <Files names={[`${slugify(theme.name)}.json`]}>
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
            </Files>
          </li>
        )}
        <li>
          <p>
            {several
              ? "Drag one onto another to sync them"
              : `Drag ${apps[0].name} onto another app to sync them`}{" "}
            <small>Optional</small>
            <small className="app-why">
              Synced apps change theme together.
            </small>
          </p>
        </li>
        <li>
          <PickTheme theme={theme} />
        </li>
      </ol>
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
          <Files
            names={files.map(({ path }) =>
              packed ? `${target.id}/${path}` : path,
            )}
          >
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
          </Files>
        </li>
        {installSteps(target.id, theme).map(({ text, code }) => (
          <li key={text}>
            <p>
              <Rich text={text} />
            </p>
            {code && (
              <CopyCode code={code} label={text.replace(/[`*:]/g, "")} />
            )}
          </li>
        ))}
      </ol>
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
      <Facts>
        <Fact name="Source">
          <Out href={`${github}browser-extension`}>browser-extension</Out>
        </Fact>
      </Facts>
    </>
  );
}
