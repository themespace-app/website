"use client";
import { Download, RotateCcw, Upload } from "lucide-react";
import { useRef, useState, type ReactNode } from "react";
import { presets, type Theme } from "@core/theme";
import {
  parsePreferences,
  appliedSiteTheme,
  siteHalves,
} from "@/lib/preferences";
import { downloadBlob } from "@/lib/bundle";
import { useSitePreferences } from "./site-preferences";
import { ThemeTile } from "./theme-preview";
import { Choice } from "./ui/choice";
import { ThemedSelect } from "./ui/select";
import { FontPicker } from "./font-picker";
import {
  fontRoleLabels,
  fontRoles,
  starterPacks,
  type FontChoice,
} from "@core/fonts";
const siteFont = { value: "none", label: "Site default" };
type Page = "Appearance" | "Fonts" | "General" | "Backup";

export function SettingsPage({
  draft,
  notify,
}: {
  draft: Theme;
  notify: (text: string) => void;
}) {
  const { settings, update, applyTheme, followDraft, reset, storageError } =
      useSitePreferences(),
    input = useRef<HTMLInputElement>(null),
    [importError, setImportError] = useState(""),
    [page, setPage] = useState<Page>("Appearance");

  // The chosen pack may be someone's own, so list it even when it isn't a starter.
  const packChoices = [
    ...(settings.fonts.pack &&
    !starterPacks.some((p) => p.id === settings.fonts.pack!.id)
      ? [settings.fonts.pack]
      : []),
    ...starterPacks,
  ];
  const active = appliedSiteTheme(settings);
  function useDraft() {
    try {
      applyTheme(draft);
      notify(`${draft.name} is now your ThemeSpace theme.`);
    } catch {
      notify("Give your draft a name and creator before applying it.");
    }
  }
  const themes: {
    id: typeof settings.themeId;
    name: string;
    theme: Theme | typeof siteHalves;
    run?: () => void;
  }[] = [
    { id: "default", name: "ThemeSpace", theme: siteHalves },
    {
      id: "draft",
      name: "Your draft",
      theme: draft,
      run: () => {
        followDraft(draft);
        notify("ThemeSpace now follows your draft as you edit.");
      },
    },
    ...(settings.customTheme
      ? [
          {
            id: "custom",
            name: `${settings.customTheme.name} (copy)`,
            theme: settings.customTheme,
          },
        ]
      : []),
    ...presets.map((theme) => ({ id: theme.id, name: theme.name, theme })),
  ];
  const pages: Record<Page, ReactNode> = {
    Appearance: (
      <>
        <div className="setting-row">
          <span>
            <strong>Mode</strong>
            <small>
              {active && (!active.modes.light || !active.modes.dark)
                ? `This theme is only ${active.defaultAppearance}, so the site is too.`
                : "System follows your computer."}
            </small>
          </span>
          <Choice
            label="Mode"
            value={settings.appearance}
            options={[
              ["system", "System"],
              ["light", "Light"],
              ["dark", "Dark"],
            ]}
            onChange={(appearance) => update({ appearance })}
          />
        </div>
        <div className="setting-themes">
          <strong>Theme for this site</strong>
          <small>Your draft changes the site as you edit it.</small>
          <div>
            {themes.map(({ id, name, theme, run }) => (
              <ThemeTile
                key={id}
                name={name}
                theme={theme}
                on={settings.themeId === id}
                onClick={run ?? (() => update({ themeId: id }))}
              />
            ))}
          </div>
        </div>
        <div className="setting-row">
          <span>
            <strong>Keep {draft.name} as it is now</strong>
            <small>
              A copy of your draft that later edits don&apos;t change.
            </small>
          </span>
          <button className="secondary-button" onClick={useDraft}>
            Use a copy
          </button>
        </div>
      </>
    ),
    Fonts: (
      <>
        <label className="setting-row">
          <span>
            <strong>Font source</strong>
            <small>
              Sync uses the selected theme&apos;s fonts, or the site&apos;s own
              when it has none.
            </small>
          </span>
          <ThemedSelect
            label="Font source"
            value={settings.fonts.mode}
            onValueChange={(mode) =>
              update({
                fonts: {
                  ...settings.fonts,
                  mode: mode as FontChoice["mode"],
                },
              })
            }
            options={[
              { value: "sync", label: "Sync with selected theme" },
              { value: "pack", label: "Font pack" },
              { value: "single", label: "Single font" },
              { value: "multi", label: "Multi-font" },
            ]}
          />
        </label>
        {settings.fonts.mode === "pack" && (
          <label className="setting-row">
            <span>
              <strong>Font pack</strong>
              <small>Make and find more on the Fonts page.</small>
            </span>
            <ThemedSelect
              label="Font pack"
              value={settings.fonts.pack?.id ?? "none"}
              onValueChange={(id) =>
                update({
                  fonts: {
                    ...settings.fonts,
                    pack: packChoices.find((p) => p.id === id),
                  },
                })
              }
              options={[
                siteFont,
                ...packChoices.map((p) => ({ value: p.id, label: p.name })),
              ]}
            />
          </label>
        )}
        {settings.fonts.mode === "single" && (
          <label className="setting-row">
            <span>
              <strong>All typography</strong>
            </span>
            <FontPicker
              label="Font for all typography"
              none="Site default"
              value={settings.fonts.single}
              onValueChange={(single) =>
                update({ fonts: { ...settings.fonts, single } })
              }
            />
          </label>
        )}
        {settings.fonts.mode === "multi" &&
          fontRoles.map((role) => (
            <label className="setting-row" key={role}>
              <span>
                <strong>{fontRoleLabels[role]}</strong>
              </span>
              <FontPicker
                label={`${fontRoleLabels[role]} font`}
                none="Site default"
                category={role === "mono" ? "mono" : "all"}
                value={settings.fonts.multi[role]}
                onValueChange={(family) =>
                  update({
                    fonts: {
                      ...settings.fonts,
                      multi: { ...settings.fonts.multi, [role]: family },
                    },
                  })
                }
              />
            </label>
          ))}
      </>
    ),
    General: (
      <>
        <label className="setting-row">
          <span>
            <strong>Interface density</strong>
            <small>Adjust the spacing around controls and panels.</small>
          </span>
          <ThemedSelect
            label="Interface density"
            value={settings.density}
            onValueChange={(density) =>
              update({ density: density as typeof settings.density })
            }
            options={[
              { value: "comfortable", label: "Comfortable" },
              { value: "compact", label: "Compact" },
            ]}
          />
        </label>
        <label className="setting-row">
          <span>
            <strong>Motion</strong>
            <small>The system option follows reduced-motion preferences.</small>
          </span>
          <ThemedSelect
            label="Motion preference"
            value={settings.motion}
            onValueChange={(motion) =>
              update({ motion: motion as typeof settings.motion })
            }
            options={[
              { value: "system", label: "Follow system" },
              { value: "reduced", label: "Reduce motion" },
            ]}
          />
        </label>
        <label className="setting-row">
          <span>
            <strong>Remember guest draft</strong>
            <small>
              Restore your theme after closing and reopening the browser.
            </small>
          </span>
          <input
            className="app-switch"
            role="switch"
            aria-label="Remember guest draft"
            type="checkbox"
            checked={settings.rememberDraft}
            onChange={(e) => update({ rememberDraft: e.target.checked })}
          />
        </label>
      </>
    ),
    Backup: (
      <>
        <div className="setting-row">
          <span>
            <strong>Back up settings</strong>
            <small>One file with everything on these pages.</small>
          </span>
          <button
            className="secondary-button"
            onClick={() =>
              downloadBlob(
                "themespace-settings.json",
                JSON.stringify(settings, null, 2),
                "application/json",
              )
            }
          >
            <Download size={14} />
            Download
          </button>
        </div>
        <div className="setting-row">
          <span>
            <strong>Restore settings</strong>
            <small>From a file you downloaded here.</small>
            {importError && (
              <small className="error-text" role="alert">
                {importError}
              </small>
            )}
          </span>
          <button
            className="secondary-button"
            onClick={() => input.current?.click()}
          >
            <Upload size={14} />
            Choose file
          </button>
          <input
            type="file"
            hidden
            accept="application/json,.json"
            ref={input}
            onChange={async (e) => {
              const file = e.target.files?.[0];
              if (!file) return;
              try {
                if (file.size > 65_536)
                  throw new Error("Settings must be under 64 KB.");
                const raw = JSON.parse(await file.text());
                if (raw.version !== 1)
                  throw new Error("Choose a ThemeSpace settings file.");
                update({
                  ...parsePreferences(raw),
                  customTheme: parsePreferences(raw).customTheme,
                  draftTheme: parsePreferences(raw).draftTheme,
                });
                setImportError("");
                notify("Settings restored in this browser.");
              } catch (error) {
                setImportError(
                  error instanceof Error
                    ? error.message
                    : "Could not restore settings.",
                );
              }
              e.target.value = "";
            }}
          />
        </div>
        <div className="setting-row">
          <span>
            <strong>Reset settings</strong>
            <small>Your draft and your themes stay as they are.</small>
          </span>
          <button
            className="secondary-button"
            onClick={() => {
              reset();
              notify("Settings reset. Your theme draft is unchanged.");
            }}
          >
            <RotateCcw size={14} />
            Reset
          </button>
        </div>
      </>
    ),
  };
  return (
    <div className="settings">
      <header className="theme-head">
        <div>
          <h1>Settings</h1>
          <p>
            {storageError
              ? "Not saved"
              : "Kept in this browser. No sign-in needed."}
          </p>
        </div>
      </header>
      {storageError && (
        <p role="alert" className="notice warning">
          {storageError}
        </p>
      )}
      <div className="settings-layout">
        <div className="settings-pages" role="group" aria-label="Settings">
          {(Object.keys(pages) as Page[]).map((name) => (
            <button
              key={name}
              aria-pressed={page === name}
              onClick={() => setPage(name)}
            >
              {name}
            </button>
          ))}
        </div>
        <section aria-label={page}>{pages[page]}</section>
      </div>
    </div>
  );
}
