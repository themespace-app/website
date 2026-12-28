"use client";
import type { Theme } from "@core/theme";
import * as Menu from "@radix-ui/react-dropdown-menu";
import {
  ArrowLeft,
  Download,
  FileJson2,
  GitFork,
  Globe2,
  Link2,
  MoreHorizontal,
  Paintbrush,
  Share2,
} from "lucide-react";
import { useState, type ReactNode } from "react";
import { looks } from "@/lib/explore";
import { ThemePreview, scenes } from "./preview";
import { ThemeSample } from "./theme-sample";

const roles = [
  ["background", "Background"],
  ["surface", "Surface"],
  ["border", "Border"],
  ["muted", "Muted text"],
  ["foreground", "Text"],
  ["accent", "Accent"],
  ["error", "Error"],
  ["warning", "Warning"],
  ["success", "Success"],
  ["syntaxKeyword", "Keyword"],
  ["syntaxFunction", "Function"],
  ["syntaxString", "String"],
] as const;

type Props<T extends { id: string; theme: Theme }> = {
  theme: Theme;
  /** Who can open it, for a theme someone published. */
  note?: string;
  /** Other themes of its family. */
  versions: T[];
  onVersion: (item: T) => void;
  onBack: () => void;
  codeButton: ReactNode;
  onCopy: (text: string) => void;
  onGet: () => void;
  onRemix: () => void;
  onWear: () => void;
  onSave: () => void;
  onAllPreviews: () => void;
  /** Only for your own theme. */
  onShare?: () => void;
  /** Only when the browser extension is there. */
  onCompanion?: () => void;
};

export function ThemePage<T extends { id: string; theme: Theme }>({
  theme,
  note,
  versions,
  onVersion,
  onBack,
  codeButton,
  onCopy,
  onGet,
  onRemix,
  onWear,
  onSave,
  onAllPreviews,
  onShare,
  onCompanion,
}: Props<T>) {
  const [scene, setScene] = useState("overview");
  const sides = looks(theme).toSorted((x) => (x.mode === "light" ? -1 : 1));
  const more = [
    { label: "Edit a copy in Studio", Icon: GitFork, run: onRemix },
    { label: "Put it on this site", Icon: Paintbrush, run: onWear },
    { label: "Share", Icon: Share2, run: onShare },
    { label: "Save to Companion", Icon: Globe2, run: onCompanion },
    {
      label: "Copy link",
      Icon: Link2,
      run: () => onCopy(window.location.href),
    },
    { label: "Save as theme.json", Icon: FileJson2, run: onSave },
  ];
  return (
    <div className="theme-page">
      <header className="theme-head">
        <button
          className="icon-button"
          aria-label="Back to Explore"
          title="Back to Explore"
          onClick={onBack}
        >
          <ArrowLeft size={16} />
        </button>
        <div>
          <h1>{theme.name}</h1>
          <p>
            {[`By ${theme.author}`, theme.license, note]
              .filter(Boolean)
              .join(" · ")}
            {theme.parent &&
              ` · Remixed from ${theme.parent.name} by ${theme.parent.author}`}
          </p>
        </div>
        <div className="theme-actions">
          {codeButton}
          <button className="primary-button" onClick={onGet}>
            <Download size={14} />
            Get it for your apps
          </button>
          <Menu.Root modal={false}>
            <Menu.Trigger
              className="secondary-button"
              aria-label="More"
              title="More"
            >
              <MoreHorizontal size={16} />
            </Menu.Trigger>
            <Menu.Portal>
              <Menu.Content
                className="app-select-content theme-menu"
                align="end"
                sideOffset={6}
              >
                {more.map(
                  ({ label, Icon, run }) =>
                    run && (
                      <Menu.Item
                        key={label}
                        className="app-select-item"
                        onSelect={run}
                      >
                        <Icon size={14} />
                        {label}
                      </Menu.Item>
                    ),
                )}
              </Menu.Content>
            </Menu.Portal>
          </Menu.Root>
        </div>
      </header>
      <div className="explore-tabs" role="group" aria-label="Preview">
        {scenes.map(({ id, name }) => (
          <button
            key={id}
            aria-pressed={scene === id}
            onClick={() => setScene(id)}
          >
            {name}
          </button>
        ))}
        <button onClick={onAllPreviews}>In real apps…</button>
      </div>
      <div className="theme-stage">
        {sides.map(({ mode, colors: c }) => (
          <section
            key={mode}
            aria-label={mode === "light" ? "Light" : "Dark"}
            style={{ background: c.background }}
          >
            <ThemePreview theme={theme} mode={mode} scene={scene} />
          </section>
        ))}
      </div>
      <div className="theme-colors">
        {sides.map(({ mode, colors: c }) => (
          <div key={mode} role="group" aria-label={`${mode} colors`}>
            {roles
              // Some themes use one color for several things.
              .filter(
                ([role], i) =>
                  roles.findIndex(([other]) => c[other] === c[role]) === i,
              )
              .map(([role, label]) => (
                <button
                  key={role}
                  title={`${label} ${c[role]}`}
                  aria-label={`Copy ${label}, ${c[role]}`}
                  style={{ background: c[role] }}
                  onClick={() => onCopy(c[role])}
                />
              ))}
          </div>
        ))}
      </div>
      {versions.length > 0 && (
        <>
          <h2>Other versions</h2>
          <div className="explore-grid">
            {versions.map((item) => (
              <article key={item.id} className="explore-card">
                <button onClick={() => onVersion(item)}>
                  <ThemeSample theme={item.theme} />
                  <strong>{item.theme.name}</strong>
                </button>
              </article>
            ))}
          </div>
        </>
      )}
    </div>
  );
}
