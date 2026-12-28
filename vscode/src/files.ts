/** The theme files VS Code wears, from the panel's settings. */
import { createCatalog, themespace } from "../../core/js/src/core/catalog";
import { worn } from "../../core/js/src/core/controls";
import { nearest, readSettings, startWith, type Settings } from "../../core/js/src/core/settings";
import { generateTarget } from "../../core/lib/exporters";
import type { Appearance } from "../../core/lib/theme";

const catalog = createCatalog([themespace]);
export const start = startWith(catalog);

/** What the panel kept, or nothing if it isn't that. */
export function settingsFrom(text: string): Settings | undefined {
  try {
    return readSettings(JSON.parse(text), catalog);
  } catch {
    return undefined;
  }
}

/** The file for one half. A theme with only the other half shows that. */
export function themeFile(settings: Settings, mode: Appearance): string {
  const theme = worn(settings, mode),
    half = nearest(theme, mode);
  const file = generateTarget(theme, "vscode").find((f) => f.path.endsWith(`-${half}.json`))!;
  return file.content;
}

/** The other apps the hub changes with this one, if it's still open. */
export function othersFrom(text?: string): string[] {
  try {
    const { pid, apps } = JSON.parse(text ?? "");
    process.kill(pid, 0);
    return apps.map(String);
  } catch {
    return [];
  }
}
