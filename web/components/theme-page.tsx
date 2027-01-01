"use client";
import { contrast, type Resolved, type Theme } from "@core/theme";
import * as Menu from "@radix-ui/react-dropdown-menu";
import {
  ArrowLeft,
  Download,
  FileJson2,
  FolderGit2,
  Globe2,
  Link2,
  MoreHorizontal,
  Paintbrush,
  Pencil,
  Share2,
} from "lucide-react";
import { useState, type ReactNode } from "react";
import { ThemePreview } from "./theme-preview";
import { StageTabs, ThemeStage } from "./theme-stage";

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
  /** Makes it a favorite, where those can be kept. */
  star: ReactNode;
  onCopy: (text: string) => void;
  onGet: () => void;
  onRemix: () => void;
  onWear: () => void;
  onSave: () => void;
  onRepository: () => void;
  /** Only for your own theme. */
  onShare?: () => void;
  /** Only when the browser extension is there. */
  onCompanion?: () => void;
};

/** One side's colors, each a button that copies it. */
function Colors({
  colors: c,
  label,
  onCopy,
}: {
  colors: Resolved;
  label: string;
  onCopy: (text: string) => void;
}) {
  return (
    <div className="theme-colors" role="group" aria-label={label}>
      {roles
        // Some themes use one color for several things.
        .filter(
          ([role], i) =>
            roles.findIndex(([other]) => c[other] === c[role]) === i,
        )
        .map(([role, name]) => (
          <button
            key={role}
            title={`Copy ${c[role]}`}
            aria-label={`Copy ${name}, ${c[role]}`}
            style={{
              background: c[role],
              color:
                contrast(c[role], "#ffffff") > contrast(c[role], "#000000")
                  ? "#fff"
                  : "#000",
            }}
            onClick={() => onCopy(c[role])}
          >
            <span>{name}</span>
            <code>{c[role]}</code>
          </button>
        ))}
    </div>
  );
}

export function ThemePage<T extends { id: string; theme: Theme }>({
  theme,
  note,
  versions,
  onVersion,
  onBack,
  codeButton,
  star,
  onCopy,
  onGet,
  onRemix,
  onWear,
  onSave,
  onRepository,
  onShare,
  onCompanion,
}: Props<T>) {
  const [shown, setShown] = useState("overview");
  const more = [
    { label: "Put it on this site", Icon: Paintbrush, run: onWear },
    { label: "Share", Icon: Share2, run: onShare },
    { label: "Save to Companion", Icon: Globe2, run: onCompanion },
    {
      label: "Copy link",
      Icon: Link2,
      run: () => onCopy(window.location.href),
    },
    { label: "Save as theme.json", Icon: FileJson2, run: onSave },
    { label: "Save as a Git repository", Icon: FolderGit2, run: onRepository },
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
          {star}
          <button
            className="secondary-button"
            title="Opens a copy in Studio"
            onClick={onRemix}
          >
            <Pencil size={14} />
            Edit
          </button>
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
      <StageTabs
        shown={shown}
        onShow={setShown}
        extra={
          versions.length > 0 && (
            <button
              aria-pressed={shown === "versions"}
              onClick={() => setShown("versions")}
            >
              Versions <small>{versions.length}</small>
            </button>
          )
        }
      />
      {shown === "versions" ? (
        <div className="theme-versions">
          <div className="explore-grid">
            {versions.map((item) => (
              <article key={item.id} className="explore-card">
                <button onClick={() => onVersion(item)}>
                  <ThemePreview size="card" theme={item.theme} />
                  <strong>{item.theme.name}</strong>
                </button>
              </article>
            ))}
          </div>
        </div>
      ) : (
        <ThemeStage
          theme={theme}
          shown={shown}
          colors={(mode, colors) => (
            <Colors
              colors={colors}
              label={mode === "light" ? "Light colors" : "Dark colors"}
              onCopy={onCopy}
            />
          )}
        />
      )}
    </div>
  );
}
