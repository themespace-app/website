"use client";
import { generateTarget } from "@core/exporters";
import { getTarget } from "@core/targets";
import { slugify, type Theme } from "@core/theme";
import { Check, Download, ExternalLink, File } from "lucide-react";
import { useState, type ReactNode } from "react";
import { github, stores, type App, type Plugin } from "@/lib/apps";
import { downloadBlob, zipFiles } from "@/lib/bundle";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { CopyCode } from "./copy-code";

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
/** A target's own steps are plain text: folders and addresses in it are code. */
const marked = (text: string) =>
  text.replace(
    /(?:~\/|\$[({A-Z]|about:|chrome:\/\/)[^\s,]*(?:\)\/[^\s,]*)?/g,
    (found) => {
      const [, code, rest] = /^(.*?)([.)]*)$/.exec(found)!;
      return `\`${code}\`${rest}`;
    },
  );

function Facts({ children }: { children: ReactNode }) {
  return <dl className="app-facts">{children}</dl>;
}
function Fact({ name, children }: { name: string; children: ReactNode }) {
  return (
    <div>
      <dt>{name}</dt>
      <dd>{children}</dd>
    </div>
  );
}
function Out({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a href={href} target="_blank" rel="noopener noreferrer">
      {children}
      <ExternalLink size={12} aria-hidden="true" />
    </a>
  );
}

export function PluginSetup({ plugin }: { plugin: Plugin }) {
  return (
    <>
      <ol className="app-steps">
        {plugin.steps.map(({ text = "Terminal", code }) => (
          <li key={code}>
            <CopyCode code={code} label={text} title={text} />
          </li>
        ))}
        <li>
          <p>
            <Rich text={plugin.open} />
          </p>
        </li>
      </ol>
      <Facts>
        {plugin.needs && <Fact name="Works with">{plugin.needs}</Fact>}
        {plugin.note && <Fact name="Good to know">{plugin.note}</Fact>}
        <Fact name="Source">
          <Out href={github + plugin.repo}>{plugin.repo}</Out>
        </Fact>
      </Facts>
    </>
  );
}

/** The app in a group with others, as on the hub's Board. */
export function HubSetup({
  app,
  others,
  theme,
  swatch,
  go,
}: {
  app: App;
  others: App[];
  theme: Theme;
  swatch: ReactNode;
  go: (view: View) => void;
}) {
  return (
    <>
      <p>
        Put {app.name} in a group. Change the theme once, and every app in the
        group follows.
      </p>
      <ul className="app-group" aria-label="A group in the hub">
        {[app, ...others].map(({ id, name }) => (
          <li key={id}>
            <AppLogo id={id} />
            <span>{name}</span>
            <small>{theme.name}</small>
            {swatch}
          </li>
        ))}
      </ul>
      <button className="primary-button" onClick={() => go("hub")}>
        See the hub
      </button>
      <Facts>
        {app.plugin && (
          <Fact name="Good to know">It adds the plugin for you.</Fact>
        )}
        <Fact name="Source">
          <Out href={`${github}hub`}>hub</Out>
        </Fact>
      </Facts>
    </>
  );
}

export function FileSetup({
  app,
  theme,
  ready,
}: {
  app: App;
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
          <div className="app-files">
            <div className="app-files-title">
              {files.length === 1 ? "1 file" : `${files.length} files`}
            </div>
            <ul aria-label="Files">
              {files.map(({ path }) => (
                <li key={path}>
                  <File size={14} aria-hidden="true" />
                  {path}
                </li>
              ))}
            </ul>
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
          </div>
        </li>
        <li>
          <p>
            <Rich text={marked(target.install)} />
          </p>
        </li>
      </ol>
      <Facts>
        {target.limitation && (
          <Fact name="Good to know">{target.limitation}</Fact>
        )}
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
      <Facts>
        <Fact name="Source">
          <Out href={`${github}browser-extension`}>browser-extension</Out>
        </Fact>
      </Facts>
    </>
  );
}
