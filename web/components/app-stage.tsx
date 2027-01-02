"use client";
import type { Appearance, Resolved, Theme } from "@core/theme";
import { findApp, webProjects } from "@/lib/apps";
import { looks } from "@/lib/explore";
import { AppScene, hasScene } from "./app-scenes";
import { IntegrationPreview } from "./integration-preview";
import { ComponentsScene, OverviewScene } from "./theme-scenes";

/** One app in a theme: light on the left, dark on the right. */
export function AppStage({ id, theme }: { id: string; theme: Theme }) {
  const sides = looks(theme).toSorted((x) => (x.mode === "light" ? -1 : 1));
  return (
    <div className="theme-stage">
      {sides.map(({ mode, colors }) => (
        <section
          key={mode}
          aria-label={mode === "light" ? "Light" : "Dark"}
          data-mode={mode}
          style={{ background: colors.background }}
        >
          <div className="theme-room">
            <div className="theme-fit">
              <Look id={id} theme={theme} mode={mode} colors={colors} />
            </div>
          </div>
        </section>
      ))}
    </div>
  );
}

/** Apps that look like another one, which has a preview. */
const alike: Record<string, string> = {
  vscodium: "vscode",
  cursor: "vscode",
  vesktop: "vencord",
};
/** It has no renderer that reads its own theme file. */
export const isDrawnFromColors = (id: string) => hasScene(id) || id in alike;
function Look(props: {
  id: string;
  theme: Theme;
  mode: Appearance;
  colors: Resolved;
}) {
  const { id, theme, mode } = props,
    app = findApp(id);
  if (!app) return <OverviewScene {...props} />;
  if (app.group === webProjects) return <ComponentsScene {...props} />;
  if (hasScene(id)) return <AppScene {...props} />;
  return (
    <IntegrationPreview
      target={alike[id] ?? id}
      name={alike[id] && app.name}
      theme={theme}
      mode={mode}
    />
  );
}
