"use client";
import { github, hubApps } from "@/lib/apps";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { CopyCode } from "./copy-code";
import { HubBoard } from "./hub-board";

export function HubPage({ go }: { go: (view: View, id?: string) => void }) {
  return (
    <div className="page-column">
      <div className="page-title">
        <div>
          <h1>One theme for all your apps</h1>
          <p>
            The hub is a free program for Linux. Try its board: drop an app on
            another, then pick a theme for both.
          </p>
        </div>
        <a
          className="secondary-button"
          href={`${github}hub`}
          target="_blank"
          rel="noopener noreferrer"
        >
          GitHub
        </a>
      </div>
      <HubBoard />
      <dl className="facts">
        <div>
          <dt>Light and dark</dt>
          <dd>A group has one theme for each.</dd>
        </div>
        <div>
          <dt>Pick from inside an app</dt>
          <dd>The rest of its group follows.</dd>
        </div>
        <div>
          <dt>Undo anything</dt>
          <dd>Your settings files come back as they were.</dd>
        </div>
      </dl>
      <section className="page-split">
        <div>
          <h2>Install it on Linux</h2>
          <p>
            There&apos;s no download yet, so your computer builds it. You need{" "}
            <a
              href="https://rustup.rs"
              target="_blank"
              rel="noopener noreferrer"
            >
              Rust
            </a>
            .
          </p>
          <CopyCode
            label="the install commands"
            code={`cargo install --git ${github}hub themespace-cli\nthemespace`}
          />
          <p>The same program works from a terminal.</p>
          <CopyCode
            label="an example command"
            code="themespace apply nord --app ghostty,bat"
          />
        </div>
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img
          src="/shots/hub-apps-dark.webp"
          width={1100}
          height={750}
          loading="lazy"
          alt="The hub's Apps page, listing the apps it found with a button to add each"
        />
      </section>
      <section>
        <h2>It can change {hubApps.length} apps</h2>
        <div className="logo-links">
          {hubApps.map((app) => (
            <button key={app.id} onClick={() => go("apps", app.id)}>
              <AppLogo id={app.id} name={app.name} />
              <span>{app.name}</span>
            </button>
          ))}
        </div>
      </section>
    </div>
  );
}
