"use client";
import { AppearancePanel, ThemeSpaceProvider } from "@core-js/index";

/** The real panel, as an app's settings page would have it. */
export function PanelDemo() {
  return (
    <ThemeSpaceProvider storageKey="themespace:panel-demo">
      <main className="panel-demo">
        <h1>Appearance</h1>
        <AppearancePanel />
      </main>
    </ThemeSpaceProvider>
  );
}
