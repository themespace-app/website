"use client";
import { ExternalLink } from "lucide-react";
import { useState } from "react";
import { projects, github } from "@/lib/apps";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { CopyCode } from "./copy-code";

const core = `${github}core`;
const cargo = (name: string) =>
  `${name} = { git = "${core}", rev = "<commit>" }`;
const kits = [
  {
    id: "react",
    name: "React",
    folder: "js",
    get: `git clone ${core}\ncd core/js && npm ci && npm run build`,
    note: "It isn't on npm yet, so you build it.",
    code: `import { AppearancePanel, ThemeSpaceProvider } from "@themespace/react";
import "@themespace/react/styles.css";

<ThemeSpaceProvider>
  <App />
</ThemeSpaceProvider>;

// In your settings page:
<AppearancePanel />;`,
  },
  {
    id: "egui",
    name: "egui",
    folder: "rust/themespace-egui",
    get: cargo("themespace-egui"),
    note: "It isn't on crates.io yet, so Cargo uses GitHub.",
    code: `use themespace_egui::{AppearancePanel, apply, themespace::Settings};

// When the app starts:
apply(ctx, &settings);

// In your settings page:
if panel.show(ui, &mut settings) {
    // It's already on screen. Save \`settings\`.
}`,
  },
  {
    id: "gpui",
    name: "GPUI",
    folder: "rust/themespace-gpui",
    get: cargo("themespace-gpui"),
    note: "It isn't on crates.io yet, so Cargo uses GitHub.",
    code: `use themespace_gpui::{AppearancePanel, Changed};

// When the app starts:
themespace_gpui::apply(saved.unwrap_or_default(), cx);

// In your settings page:
let panel = cx.new(|cx| AppearancePanel::new(window, cx));
cx.subscribe(&panel, |_, _: &Changed, cx| {
    // It's already on screen. Save it.
    let _settings = themespace_gpui::settings(cx);
})
.detach();`,
  },
];

export function DevelopersPage({
  go,
  ready,
  onGet,
}: {
  go: (view: View) => void;
  ready: boolean;
  /** Gets the Studio's theme for one kind of project. */
  onGet: (target: string) => void;
}) {
  const [chosen, setChosen] = useState("react"),
    kit = kits.find((k) => k.id === chosen)!;
  return (
    <div className="page-column">
      <div className="page-title">
        <div>
          <h1>A theme picker for your app</h1>
          <p>Put it in your settings page. The themes come with it.</p>
          <p>
            Inspired by{" "}
            <a
              href="https://github.com/pingdotgg/t3code"
              target="_blank"
              rel="noopener noreferrer"
            >
              T3 Code
            </a>
          </p>
        </div>
        <div className="segments" role="group" aria-label="Made for">
          {kits.map((k) => (
            <button
              key={k.id}
              aria-pressed={k.id === chosen}
              onClick={() => setChosen(k.id)}
            >
              {k.name}
            </button>
          ))}
        </div>
      </div>
      <section className="page-split kit">
        <div>
          <h2>Get it</h2>
          <CopyCode code={kit.get} label={`how to get it for ${kit.name}`} />
          <p>{kit.note}</p>
          <h2>Add it</h2>
          <CopyCode code={kit.code} label={`the ${kit.name} code`} />
          <div className="home-actions">
            <a
              className="secondary-button"
              href={`${core}/tree/main/${kit.folder}`}
              target="_blank"
              rel="noopener noreferrer"
            >
              Read more on GitHub <ExternalLink size={14} />
            </a>
          </div>
        </div>
        {kit.id === "react" ? (
          <iframe
            className="kit-live"
            src="/panel"
            title="The React panel in a sample app, working"
          />
        ) : (
          <picture className="kit-picture">
            {(["light", "dark"] as const).map((mode) => (
              // eslint-disable-next-line @next/next/no-img-element
              <img
                key={mode}
                data-mode={mode}
                src={`/shots/${kit.id}-${mode}.webp`}
                alt={`The ${kit.name} panel, with a choice of light, dark and system, and a grid of themes`}
              />
            ))}
          </picture>
        )}
      </section>
      <dl className="facts">
        <div>
          <dt>Works offline</dt>
          <dd>It contacts ThemeSpace only if you turn that on.</dd>
        </div>
        <div>
          <dt>Your themes or ours</dt>
          <dd>Offer a few of your own, or all of these.</dd>
        </div>
        <div>
          <dt>Any Rust app</dt>
          <dd>
            Use the{" "}
            <a
              href={`${core}/tree/main/rust/themespace`}
              target="_blank"
              rel="noopener noreferrer"
            >
              themespace crate
            </a>{" "}
            with your own UI.
          </dd>
        </div>
      </dl>
      <section className="page-split">
        <div>
          <h2>One theme, as code</h2>
          <p>Download your Studio theme for a web project.</p>
        </div>
        <div className="logo-links">
          {projects.map(({ id, name }) => (
            <button key={id} disabled={!ready} onClick={() => onGet(id)}>
              <AppLogo id={id} />
              <span>{name}</span>
            </button>
          ))}
        </div>
      </section>
      <section className="page-split">
        <div>
          <h2>See it on real parts</h2>
          <p>Buttons, forms, charts and more, in your Studio theme.</p>
        </div>
        <div className="home-actions">
          <button className="secondary-button" onClick={() => go("components")}>
            Open the components
          </button>
          <a
            className="secondary-button"
            href={`${core}/blob/main/docs/theme-format.md`}
            target="_blank"
            rel="noopener noreferrer"
          >
            Theme format <ExternalLink size={14} />
          </a>
        </div>
      </section>
    </div>
  );
}
