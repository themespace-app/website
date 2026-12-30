/** Core checks the panel's own types, with settings that differ from the site's. */
declare module "@core-js/index" {
  import type { Theme } from "@core/theme";
  import type { ComponentType, ReactNode } from "react";
  type Settings = { readonly mode: string };
  export function add(
    settings: Settings,
    added: { theme: Theme; code?: string; private?: true },
  ): { settings: Settings; theme: Theme };
  export function useThemeSpace(): {
    settings: Settings;
    setSettings: (next: Settings) => void;
  };
  export const AppearancePanel: ComponentType<{
    online?: boolean;
    server?: string;
    signIn?: "window" | "code";
    appName?: string;
    openPage?: (address: string) => void;
  }>;
  export const ThemeSpaceProvider: ComponentType<{
    storageKey?: string;
    children: ReactNode;
  }>;
}
