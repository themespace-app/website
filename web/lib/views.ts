import { findApp } from "./apps";

/** The site's pages, and the address of each. */
export type View =
  | "home"
  | "studio"
  | "explore"
  | "apps"
  | "hub"
  | "developers"
  | "theme"
  | "settings"
  | "components"
  | "fonts"
  | "account";

export const navigation: { view: View; label: string; also?: View[] }[] = [
  { view: "explore", label: "Explore", also: ["theme"] },
  { view: "studio", label: "Studio", also: ["fonts"] },
  { view: "apps", label: "Apps" },
  { view: "hub", label: "Hub" },
  { view: "developers", label: "Developers", also: ["components"] },
];

/** `id` names one theme, one app or one framework. */
export const viewPath = (view: View, id?: string) =>
  view === "home"
    ? "/"
    : view === "theme"
      ? `/themes/${id}`
      : `/${view}${(view === "apps" || view === "developers") && id ? `/${id}` : ""}`;

/**
 * The Apps page for one theme: its ID, or "studio" for the draft. It can be for one
 * app, or for several, a step at a time.
 */
export const getPath = (theme: string, app?: string | string[]): string =>
  Array.isArray(app)
    ? `${getPath(theme)}&apps=${app.join(",")}`
    : `${viewPath("apps", app)}?theme=${encodeURIComponent(theme)}`;
/** The several apps in an address. */
export const readPicked = (apps?: string | string[] | null) =>
  typeof apps === "string" && apps
    ? apps.split(",").filter((id) => findApp(id))
    : undefined;

const pages: View[] = [
  "studio",
  "explore",
  "apps",
  "hub",
  "developers",
  "settings",
  "components",
  "fonts",
  "account",
];
export function readPath(path: string): { view: View; id?: string } {
  const [first, id] = path.split("/").filter(Boolean);
  if (first === "themes" && id) return { view: "theme", id };
  const view = pages.find((page) => page === first);
  return view ? { view, id } : { view: "home" };
}
