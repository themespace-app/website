import type { Appearance } from "../../../web/lib/theme";
import { everything, type Catalog } from "./catalog";
import type { Login } from "./online";
import { snapshot, snapshotKey, systemDark, wear } from "./css";
import { modeOf, readSettings, startWith, type Settings } from "./settings";

export type StoreOptions = {
  /** The themes the app offers. Everything ThemeSpace ships, unless you make one. */
  catalog?: Catalog;
  /** Where the browser keeps the settings. `null` keeps nothing. */
  storageKey?: string | null;
  /** What to start with when nothing is saved. */
  initial?: Settings;
  /** Called after the person changes something, to save it elsewhere too. */
  onChange?: (settings: Settings) => void;
};

/** Keeps a person's settings and puts them on the page. It needs no framework. */
export function createThemeStore({
  catalog = everything,
  storageKey = "themespace",
  initial = startWith(catalog),
  onChange,
}: StoreOptions = {}) {
  const inBrowser = typeof window !== "undefined";
  const listeners = new Set<() => void>();
  let settings = load() ?? initial;
  /** What to wear instead of the settings, while someone makes or tries a theme. */
  let instead: ((settings: Settings, systemIsDark: boolean) => Settings) | undefined;
  let worn = settings;

  const loginKey = `${storageKey}:login`;
  let login = loadLogin();
  function loadLogin(): Login | undefined {
    if (!inBrowser || storageKey === null) return undefined;
    try {
      const saved = JSON.parse(localStorage.getItem(loginKey) ?? "null");
      return typeof saved?.server === "string" && /^[\w-]+$/.test(saved.token)
        ? {
            server: saved.server,
            token: saved.token,
            ...(typeof saved.name === "string" && { name: saved.name }),
          }
        : undefined;
    } catch {
      return undefined;
    }
  }

  function load(): Settings | undefined {
    if (!inBrowser || storageKey === null) return undefined;
    try {
      const text = localStorage.getItem(storageKey);
      return text ? readSettings(JSON.parse(text), catalog) : undefined;
    } catch {
      return undefined;
    }
  }
  const isDark = () => inBrowser && matchMedia(systemDark).matches;
  const tell = () => {
    for (const listener of listeners) listener();
  };
  const appearance = (): Appearance => {
    const mode = modeOf(worn);
    return mode === "system" ? (isDark() ? "dark" : "light") : mode;
  };
  function show() {
    worn = instead ? instead(settings, isDark()) : settings;
    wear(document.documentElement, snapshot(worn), isDark());
    tell();
  }
  function save() {
    if (storageKey === null) return;
    try {
      localStorage.setItem(storageKey, JSON.stringify(settings));
      localStorage.setItem(snapshotKey(storageKey), JSON.stringify(snapshot(settings)));
    } catch {
      // Storage is full or turned off: the theme lasts until the page closes.
    }
  }

  return {
    catalog,
    initial,
    get: () => settings,
    /** The appearance on screen. */
    appearance,
    /** What's on screen: the settings, unless `wearInstead` changes them. */
    worn: () => worn,
    set(next: Settings) {
      if (next === settings) return;
      settings = next;
      show();
      save();
      onChange?.(settings);
    },
    /**
     * Puts something else on the page without saving it, such as a theme that's being
     * made or tried. Nothing puts the settings back on.
     */
    wearInstead(next?: typeof instead) {
      if (next === instead) return;
      instead = next;
      show();
    },
    /** What the computer asks for. */
    systemIsDark: isDark,
    /** The person's ThemeSpace sign-in, in an app that isn't a website. */
    login: () => login,
    /** Keeps a sign-in apart from the settings, or forgets it. */
    setLogin(next: Login | undefined) {
      login = next;
      tell();
      if (storageKey === null) return;
      try {
        if (next) localStorage.setItem(loginKey, JSON.stringify(next));
        else localStorage.removeItem(loginKey);
      } catch {
        // It lasts until the page closes.
      }
    },
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    /** Puts the theme on the page and keeps up with other tabs and the computer. */
    start() {
      const system = matchMedia(systemDark);
      const onStorage = ({ key }: StorageEvent) => {
        // A null key means everything was cleared.
        if (storageKey === null || ![null, storageKey, loginKey].includes(key)) return;
        if (key !== storageKey) login = loadLogin();
        if (key !== loginKey) settings = load() ?? initial;
        show();
      };
      system.addEventListener("change", show);
      window.addEventListener("storage", onStorage);
      show();
      return () => {
        system.removeEventListener("change", show);
        window.removeEventListener("storage", onStorage);
      };
    },
  };
}
export type ThemeStore = ReturnType<typeof createThemeStore>;
