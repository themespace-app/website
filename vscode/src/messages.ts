import type { Mode } from "../../core/js/src/core/settings";

/** What the panel and VS Code tell each other. */
export type ToPanel = {
  /** What was kept, as it was written. */
  settings?: string;
  /** Whether VS Code is light, dark or follows the computer. */
  mode: Mode;
  /** Whether VS Code wears a theme from here. */
  worn: boolean;
  /** The apps that change with VS Code, by the hub. */
  others: string[];
};
export type ToVSCode = { settings: string };
