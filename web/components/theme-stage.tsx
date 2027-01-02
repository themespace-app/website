"use client";
import type { Appearance, Resolved, Theme } from "@core/theme";
import { visions, type Vision } from "@core/accessibility";
import type { ReactNode } from "react";
import { looks } from "@/lib/explore";
import { previewProfiles } from "@/lib/preview-targets";
import { IntegrationPreview } from "./integration-preview";
import { ComponentsScene, OverviewScene } from "./theme-scenes";
import { ThemedSelect } from "./ui/select";
import { useLastApp } from "./use-last-app";

/** What a tab shows: one of the scenes, or an app's preview. */
const tabs = [
  ["overview", "Overview"],
  ["components", "Components"],
  ["vscode", "Code"],
  ["ghostty", "Terminal"],
  ["vencord", "Chat"],
  ["firefox", "Browser"],
  ["spicetify", "Music"],
] as const;
/** The rest of the apps. Components has what the web frameworks would show. */
const others = Object.entries(previewProfiles)
  .filter(
    ([id, { kind }]) =>
      kind !== "framework" &&
      kind !== "tokens" &&
      !tabs.some(([tab]) => tab === id),
  )
  .map(([value, { label }]) => ({ value, label }))
  .sort((x, y) => x.label.localeCompare(y.label, "en"));

/** What the stage under them shows, on a theme's page and in Studio. */
export function StageTabs({
  shown,
  onShow,
  extra,
  children,
}: {
  shown: string;
  onShow: (id: string) => void;
  /** One more tab. */
  extra?: ReactNode;
  /** More at the end of the line. */
  children?: ReactNode;
}) {
  const isOther = others.some(({ value }) => value === shown),
    [last, setLast] = useLastApp();
  return (
    <div className="theme-tabs">
      <div className="explore-tabs" role="group" aria-label="Preview">
        {tabs.map(([id, name]) => (
          <button
            key={id}
            aria-pressed={shown === id}
            onClick={() => onShow(id)}
          >
            {name}
          </button>
        ))}
        <button
          aria-pressed={isOther}
          title={others.find(({ value }) => value === last)?.label}
          onClick={() => onShow(last)}
        >
          Specific app
        </button>
        {extra}
      </div>
      {children}
      <ThemedSelect
        label="See it in another app"
        className={isOther ? "is-on" : ""}
        value={isOther ? shown : ""}
        placeholder="More apps"
        onValueChange={(app) => {
          setLast(app);
          onShow(app);
        }}
        options={others}
      />
    </div>
  );
}

export type Sight = "normal" | Vision | "achromatopsia";
const gray = [0.2126, 0.7152, 0.0722];
export const sights: { value: Sight; label: string }[] = [
  { value: "normal", label: "Normal vision" },
  ...Object.entries(visions).map(([id, { label }]) => ({
    value: id as Vision,
    label,
  })),
  { value: "achromatopsia", label: "Monochrome" },
];
/** Shows what's inside as someone with this sight sees it. */
function SightFilter({ sight }: { sight: Exclude<Sight, "normal"> }) {
  const matrix: readonly (readonly number[])[] =
    sight === "achromatopsia" ? [gray, gray, gray] : visions[sight].matrix;
  return (
    <svg className="sr-only" aria-hidden="true" width="0" height="0">
      <filter id="stage-sight">
        <feColorMatrix
          type="matrix"
          values={[
            ...matrix.map((row) => `${row.join(" ")} 0 0`),
            "0 0 0 1 0",
          ].join("  ")}
        />
      </filter>
    </svg>
  );
}

/** A theme at work, light on the left and dark on the right. */
export function ThemeStage({
  theme,
  shown,
  colors: column,
  side,
  onSide,
  sight = "normal",
}: {
  theme: Theme;
  shown: string;
  /** Beside each side. */
  colors?: (mode: Appearance, colors: Resolved) => ReactNode;
  /** The side being edited, or both. */
  side?: Appearance | "both";
  onSide?: (mode: Appearance) => void;
  sight?: Sight;
}) {
  const sides = looks(theme).toSorted((x) => (x.mode === "light" ? -1 : 1));
  return (
    <div
      className="theme-stage"
      data-sides={sides.length}
      style={sight === "normal" ? undefined : { filter: "url(#stage-sight)" }}
    >
      {sight !== "normal" && <SightFilter sight={sight} />}
      {sides.map(({ mode, colors }) => (
        <section
          key={mode}
          aria-label={mode === "light" ? "Light" : "Dark"}
          data-mode={mode}
          data-edited={
            side && sides.length > 1
              ? side === "both" || side === mode
              : undefined
          }
          style={{ background: colors.background }}
          onPointerDown={() => onSide?.(mode)}
        >
          {column?.(mode, colors)}
          <div className="theme-room">
            <div className="theme-fit" data-shown={shown}>
              {shown === "overview" ? (
                <OverviewScene theme={theme} mode={mode} colors={colors} />
              ) : shown === "components" ? (
                <ComponentsScene theme={theme} mode={mode} colors={colors} />
              ) : (
                <IntegrationPreview
                  key={shown}
                  target={shown}
                  theme={theme}
                  mode={mode}
                />
              )}
            </div>
          </div>
        </section>
      ))}
    </div>
  );
}
