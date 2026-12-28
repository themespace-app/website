/** Core checks the panel's own types, with settings that differ from the site's. */
declare module "@core-js/index" {
  import type { ComponentType, ReactNode } from "react";
  export const AppearancePanel: ComponentType;
  export const ThemeSpaceProvider: ComponentType<{
    storageKey?: string;
    children: ReactNode;
  }>;
}
