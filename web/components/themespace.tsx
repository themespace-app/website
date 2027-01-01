"use client";
import {
  useCallback,
  useEffect,
  useReducer,
  useRef,
  useState,
  type ChangeEvent,
} from "react";
import {
  ArrowLeft,
  ArrowRight,
  CheckCheck,
  Download,
  Copy,
  X,
} from "lucide-react";
import Link from "next/link";
import * as Dialog from "@radix-ui/react-dialog";
import {
  parseTheme,
  presets,
  remixTheme,
  slugify,
  type Appearance,
  type Theme,
} from "@core/theme";
import { exportTargets } from "@core/targets";
import { designSystemFiles } from "@core/exporters";
import { downloadBlob, repositoryFiles, zipFiles } from "@/lib/bundle";
import {
  ComponentGallery,
  type ComponentGalleryKind,
} from "./component-gallery";
import { SettingsPage } from "./settings";
import { AccountPage } from "./account";
import { AccountProvider } from "./account-provider";
import {
  getPath,
  navigation,
  readPath,
  readPicked,
  viewPath,
  type View,
} from "@/lib/views";
import { themeCount, websites } from "@/lib/apps";
import { AppsPage } from "./apps-page";
import { DevelopersPage } from "./developers-page";
import { HomePage } from "./home";
import { HubPage } from "./hub-page";
import { ModeButton } from "./mode-button";
import { AccountButton } from "./account-button";
import { authClient } from "@/lib/auth-client";
import type { AccountUser } from "@/lib/account";
import { useSitePreferences } from "./site-preferences";
import { SiteFooter } from "./site-footer";
import {
  draftSnapshot,
  readPreferences,
  GUEST_DRAFT_KEY,
} from "@/lib/preferences";
import {
  applyPalettes,
  type GeneratedPalettes,
  type PaletteTarget,
} from "@core/palette-tools";
import { decodeThemeShare, encodeThemeShare } from "@core/color-tools";
import { importNativeTheme } from "@core/importers";
import type { PublishedTheme } from "@/lib/store";
import { canonical, readCode, showCode, type Access } from "@core/codes";
import { shippedCode } from "@core/shipped-code";
import {
  attachFonts,
  starterPacks,
  type FontPack,
  type PublishedFontPack,
} from "@core/fonts";
import { FontPacksPage, newPackId } from "./font-packs";
import { ShareTheme, accessNames } from "./share-theme";
import { useLibrary } from "./use-library";
import { useFavorites } from "./use-favorites";
import { Explore, StarButton } from "./explore";
import { Studio } from "./studio";
import { ThemePage } from "./theme-page";
import { favoriteOf, isKept } from "@/lib/favorites";
import {
  familyOf,
  noFilters,
  readFilters,
  writeFilters,
  type Filters,
} from "@/lib/explore";

type Entry = {
  id: string;
  theme: Theme;
  version: number;
  publishedAt?: string;
  preset?: boolean;
  code?: string;
  /** Who can open it, when it was opened by its code. */
  access?: Access;
  mine?: boolean;
};
type History = { present: Theme; past: Theme[]; future: Theme[] };
type Action =
  | { type: "edit"; theme: Theme }
  | { type: "load"; theme: Theme }
  | { type: "undo" }
  | { type: "redo" };
function reducer(state: History, action: Action): History {
  if (action.type === "load")
    return { present: action.theme, past: [], future: [] };
  if (action.type === "edit") {
    if (JSON.stringify(state.present) === JSON.stringify(action.theme))
      return state;
    return {
      present: action.theme,
      past: [...state.past.slice(-49), state.present],
      future: [],
    };
  }
  if (action.type === "undo" && state.past.length)
    return {
      present: state.past.at(-1)!,
      past: state.past.slice(0, -1),
      future: [state.present, ...state.future],
    };
  if (action.type === "redo" && state.future.length)
    return {
      present: state.future[0],
      past: [...state.past, state.present],
      future: state.future.slice(1),
    };
  return state;
}
async function request<T>(path: string, options?: RequestInit): Promise<T> {
  const response = await fetch(path, options);
  const data = (await response.json()) as { error?: string };
  if (!response.ok)
    throw new Error(data.error || "Something went wrong. Please try again.");
  return data as T;
}
const shippedEntry = (theme: Theme): Entry => ({
  id: `preset-${theme.id}`,
  theme,
  version: 1,
  preset: true,
});
const presetEntries = presets.map(shippedEntry);
/** The catalogue, fetched only when someone looks for themes. */
const catalogEntries = async () =>
  (
    (await import("../../core/data/catalog.json")).default as unknown as Theme[]
  ).map(shippedEntry);
/** A theme that names no tools gets the starters' ones. */
const withTools = (theme: Theme): Theme =>
  theme.targets.length ? theme : { ...theme, targets: presets[0].targets };
const sameLook = (a: Theme, b: Theme) =>
  a.name === b.name && JSON.stringify(a.modes) === JSON.stringify(b.modes);
/** Finds a theme by the ID in an address. One that's here is there at once. */
async function entryOf(id: string, done: (entry: Entry) => void) {
  const preset = presetEntries.find((e) => e.id === id);
  if (preset) return done(preset);
  if (readCode(id))
    return done({
      ...(await request<Omit<Entry, "id" | "version">>(`/api/codes/${id}`)),
      id,
      version: 1,
    });
  if (!id.startsWith("preset-"))
    return done(await request<Entry>(`/api/themes/${encodeURIComponent(id)}`));
  const found = (await catalogEntries()).find((e) => e.id === id);
  if (!found) throw new Error("Theme not found.");
  done(found);
}
/** Everything to keep a theme on GitHub, and work on it there. */
function saveRepository(theme: Theme) {
  const name = `${slugify(theme.name)}-repository`;
  downloadBlob(
    `${name}.zip`,
    zipFiles(
      name,
      repositoryFiles(
        theme,
        exportTargets.map(({ id }) => id),
      ),
    ),
    "application/zip",
  );
}
/** Copies the theme's code. A starter's is worked out here, the rest arrive with it. */
function CodeButton({
  entry,
  onCopy,
}: {
  entry: Entry;
  onCopy: (text: string) => void;
}) {
  const [own, setOwn] = useState<{ id: string; code: string }>();
  useEffect(() => {
    if (entry.code) return;
    let current = true;
    void shippedCode(entry.theme).then(
      (code) => current && setOwn({ id: entry.id, code }),
    );
    return () => {
      current = false;
    };
  }, [entry]);
  const code = entry.code ?? (own?.id === entry.id ? own.code : undefined);
  return (
    <button
      className="secondary-button"
      disabled={!code}
      onClick={() => code && onCopy(showCode(code))}
      title="Paste it into an app's theme settings, or after themespace apply"
    >
      <Copy size={14} />
      Copy code{" "}
      <span className="theme-code">{code ? showCode(code) : "·····"}</span>
    </button>
  );
}
function Modal({
  open,
  onOpenChange,
  title,
  description,
  children,
  wide = false,
  className = "",
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description: string;
  children: React.ReactNode;
  wide?: boolean;
  className?: string;
}) {
  const returnFocus = useRef<HTMLElement | null>(null);
  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="modal-overlay" />
        <Dialog.Content
          className={`modal-content ${wide ? "modal-wide" : ""} ${className}`}
          onOpenAutoFocus={() => {
            returnFocus.current = document.activeElement as HTMLElement;
          }}
          onCloseAutoFocus={(e) => {
            e.preventDefault();
            returnFocus.current?.focus();
          }}
        >
          <div className="modal-header">
            <div>
              <Dialog.Title>{title}</Dialog.Title>
              <Dialog.Description>{description}</Dialog.Description>
            </div>
            <Dialog.Close className="icon-button" aria-label="Close dialog">
              <X size={18} />
            </Dialog.Close>
          </div>
          {children}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}

export function ThemeSpace({
  initialView = "studio",
  initialSearch = "",
  initialApp,
  initialEntry,
  initialLibrary,
  initialGiven,
  initialPicked,
}: {
  initialView?: View;
  /** Explore's filters, as its address has them. */
  initialSearch?: string;
  /** The app open on the Apps page, or the framework on Developers. */
  initialApp?: string;
  initialEntry?: Entry;
  initialLibrary?: ComponentGalleryKind;
  /** The theme the Apps page is for: one of them, or the draft. */
  initialGiven?: Entry | "studio";
  /** The apps to show side by side there. */
  initialPicked?: string[];
}) {
  const { settings, update, applyTheme, followDraft, syncDraft } =
    useSitePreferences();
  const [history, dispatch] = useReducer(reducer, {
    present: structuredClone(presets[0]),
    past: [],
    future: [],
  });
  const theme = history.present;
  // The side being edited. Another theme opens on its own.
  const [picked, setPicked] = useState<{ of: string; side: Appearance }>(),
    wanted = picked?.of === theme.id ? picked.side : theme.defaultAppearance,
    appearance = theme.modes[wanted] ? wanted : theme.defaultAppearance,
    setSide = (side: Appearance) => setPicked({ of: theme.id, side });
  const [view, setView] = useState<View>(initialView),
    [app, setApp] = useState(initialApp),
    [detail, setDetail] = useState<Entry | undefined>(initialEntry);
  const [loaded, setLoaded] = useState(false),
    [draftReady, setDraftReady] = useState(false),
    [user, setUser] = useState<AccountUser | null>(null),
    [saveState, setSaveState] = useState("Opening workspace");
  const {
    data: liveSession,
    isPending: sessionPending,
    error: sessionError,
  } = authClient.useSession();
  const [draftChoice, setDraftChoice] = useState<{
    browser: Theme;
    saved: Theme;
  } | null>(null);
  const [authTransition, setAuthTransition] = useState(false);
  const [entries, setEntries] = useState<Entry[]>(presetEntries),
    [catalogError, setCatalogError] = useState("");
  const [filters, setFilters] = useState(() => readFilters(initialSearch)),
    exploreTop = useRef(0),
    [filtersOpen, setFiltersOpen] = useState(false);
  function filterThemes(next: Filters) {
    setFilters(next);
    exploreTop.current = 0;
    // Each tab is a step for the Back button; each filter isn't.
    window.history[
      next.tab === filters.tab && next.collection === filters.collection
        ? "replaceState"
        : "pushState"
    ]({}, "", viewPath("explore") + writeFilters(next));
  }
  const [given, setGiven] = useState(initialGiven),
    [pickedApps, setPickedApps] = useState(initialPicked);
  const // "draft" follows the Studio; a theme is one picked elsewhere.
    [shareTarget, setShareTarget] = useState<Theme | "draft">();
  const givenTheme = typeof given === "object" ? given.theme : theme;
  const [toast, setToast] = useState("");
  const toastTimer = useRef<ReturnType<typeof setTimeout> | null>(null),
    latestJSON = useRef(""),
    saveQueue = useRef(Promise.resolve());
  const notify = useCallback((message: string) => {
    setToast(message);
    if (toastTimer.current) clearTimeout(toastTimer.current);
    toastTimer.current = setTimeout(() => setToast(""), 4500);
  }, []);
  const library = useLibrary(user?.id, loaded);
  const { favorites, canKeep, toggle } = useFavorites(user?.id, loaded);
  const star = (favorite: string) =>
    void toggle(favorite).catch((error) =>
      notify(error instanceof Error ? error.message : "Please try again."),
    );
  const [communityPacks, setCommunityPacks] = useState<PublishedFontPack[]>([]),
    [packsError, setPacksError] = useState("");
  const myPacks = library.items.flatMap((i) =>
      i.kind === "fonts" ? [i.item] : [],
    ),
    myThemes = library.items.flatMap((i) => (i.kind === "theme" ? [i] : [])),
    attachable: FontPack[] = [
      ...myPacks,
      ...starterPacks,
      ...communityPacks.map((e) => e.pack),
    ].filter((p, i, all) => all.findIndex((q) => q.id === p.id) === i);
  const attempt = async (work: () => Promise<unknown>, done: string) => {
    try {
      await work();
      notify(done);
    } catch (error) {
      notify(error instanceof Error ? error.message : "Please try again.");
    }
  };
  const saveFontsAsPack = () => {
    const name = `${theme.name} fonts`.slice(0, 80);
    const pack: FontPack = {
      schemaVersion: 1,
      kind: "fonts",
      id: newPackId(name),
      name,
      author: theme.author.trim() || "You",
      description: "",
      fonts: theme.fonts,
    };
    return attempt(async () => {
      await library.save("fonts", pack);
      change(attachFonts(theme, pack));
    }, `Saved ${name}. Find it on the Fonts page.`);
  };
  useEffect(() => {
    if (view !== "fonts" && view !== "studio") return;
    request<{ packs: PublishedFontPack[] }>("/api/fonts")
      .then((data) => {
        setCommunityPacks(data.packs);
        setPacksError("");
      })
      .catch(() => setPacksError("Could not load community font packs."));
  }, [view]);
  const change = (next: Theme) => dispatch({ type: "edit", theme: next });
  const applyImage = (
    palettes: GeneratedPalettes,
    target: PaletteTarget,
    natural: Appearance | null,
  ) => {
    const next = applyPalettes(theme, palettes, target);
    // A dark screenshot imports as a dark-first theme, matching its source.
    if (natural) setSide(natural);
    change(
      target === "both" && natural
        ? { ...next, defaultAppearance: natural }
        : next,
    );
    notify(
      `Image palette applied to ${target === "both" ? "light and dark" : target}. Undo to go back.`,
    );
  };
  // Favorites that were only shared by their code aren't in any list.
  const [shared, setShared] = useState<Entry[]>([]),
    asked = useRef(new Set<string>());
  useEffect(() => {
    if (view !== "explore" || filters.tab !== "favorites") return;
    for (const code of favorites) {
      const isListed = entries.some((entry) => entry.code === code);
      if (!isKept(code) || code.startsWith("preset-") || isListed) continue;
      if (asked.current.has(code)) continue;
      asked.current.add(code);
      request<Omit<Entry, "id" | "version">>(`/api/codes/${code}`).then(
        (found) =>
          setShared((all) => [...all, { ...found, id: code, version: 1 }]),
        // It's no longer shared, so there's nothing to show.
        () => {},
      );
    }
  }, [view, filters.tab, favorites, entries]);
  const refreshCatalog = useCallback(async () => {
    const problem = (error: unknown) =>
      setCatalogError(
        error instanceof Error ? error.message : "Could not load every theme.",
      );
    setCatalogError("");
    const [published, catalog] = await Promise.all([
      request<{ themes: PublishedTheme[] }>("/api/themes")
        .then((data): Entry[] => data.themes)
        .catch(problem),
      catalogEntries().catch(problem),
    ]);
    setEntries((old) => [
      ...presetEntries,
      ...(published ?? old.filter((e) => !e.preset)),
      ...(catalog ?? []),
    ]);
  }, []);
  // ThemeSpace Companion (browser extension): share the live draft so it can
  // preview it on other sites, and accept themes picked up from websites.
  // Messages stay inside this window; the extension's bridge relays them.
  const [companionConnected, setCompanionConnected] = useState(false);
  const companion = useRef(false),
    latestTheme = useRef(theme),
    loadedRef = useRef(loaded),
    draftChoiceRef = useRef(draftChoice),
    companionImport = useRef<Theme | null>(null),
    acceptImport = useRef<(theme: Theme) => void>(() => {});
  useEffect(() => {
    latestTheme.current = theme;
    loadedRef.current = loaded;
    draftChoiceRef.current = draftChoice;
  });
  useEffect(() => {
    const onMessage = (event: MessageEvent) => {
      if (event.source !== window || event.origin !== location.origin) return;
      const data = event.data;
      if (!data || data.source !== "themespace-companion") return;
      if (data.type === "hello") {
        companion.current = true;
        setCompanionConnected(true);
        if (loadedRef.current && !draftChoiceRef.current)
          window.postMessage(
            {
              source: "themespace-app",
              type: "draft",
              theme: latestTheme.current,
            },
            location.origin,
          );
      } else if (data.type === "import") {
        try {
          companionImport.current = parseTheme(data.theme);
          acceptImport.current(companionImport.current);
        } catch {
          notify("The companion sent a theme ThemeSpace couldn't read.");
        }
      } else if (data.type === "saved" && typeof data.name === "string") {
        notify(`${data.name} saved to ThemeSpace Companion.`);
      }
    };
    window.addEventListener("message", onMessage);
    window.postMessage(
      { source: "themespace-app", type: "ready" },
      location.origin,
    );
    return () => window.removeEventListener("message", onMessage);
  }, [notify]);
  useEffect(() => {
    if (companion.current && loaded && !draftChoice)
      window.postMessage(
        { source: "themespace-app", type: "draft", theme },
        location.origin,
      );
  }, [theme, loaded, draftChoice]);
  function sendToCompanion(source: Theme) {
    window.postMessage(
      { source: "themespace-app", type: "save-theme", theme: source },
      location.origin,
    );
  }
  useEffect(() => {
    let active = true;
    (async () => {
      try {
        let guest: Theme | undefined,
          continueGuest = false;
        try {
          const local =
            sessionStorage.getItem("themespace:continue-guest") === "1"
              ? sessionStorage.getItem(GUEST_DRAFT_KEY)
              : readPreferences(localStorage).rememberDraft
                ? localStorage.getItem(GUEST_DRAFT_KEY) ||
                  sessionStorage.getItem(GUEST_DRAFT_KEY)
                : sessionStorage.getItem(GUEST_DRAFT_KEY);
          if (local) guest = parseTheme(JSON.parse(local));
          continueGuest =
            sessionStorage.getItem("themespace:continue-guest") === "1";
        } catch {
          /* Storage may be unavailable in private mode. */
        }
        if (guest && active) dispatch({ type: "load", theme: guest });
        const session = await request<{ user: AccountUser | null }>(
          "/api/session",
        );
        if (!active) return;
        setUser(session.user);
        if (session.user) {
          const draft = await request<{ theme: Theme | null }>("/api/draft");
          if (!active) return;
          if (
            continueGuest &&
            guest &&
            draft.theme &&
            JSON.stringify(guest) !== JSON.stringify(draft.theme)
          ) {
            setDraftChoice({ browser: guest, saved: parseTheme(draft.theme) });
            setSaveState("Choose a draft to continue");
            return;
          }
          const next =
            continueGuest && guest
              ? guest
              : draft.theme
                ? parseTheme(draft.theme)
                : undefined;
          if (next) {
            dispatch({ type: "load", theme: next });
          }
          setDraftReady(true);
          setSaveState("Ready to make it yours");
          try {
            sessionStorage.removeItem("themespace:continue-guest");
          } catch {}
        } else {
          if (guest) dispatch({ type: "load", theme: guest });
          setSaveState(
            readPreferences(localStorage).rememberDraft
              ? "Guest draft · saved in this browser"
              : "Guest draft · this tab only",
          );
        }
      } catch {
        if (active)
          setSaveState("Could not load your draft. Export edits as a backup.");
      } finally {
        if (active) setLoaded(true);
      }
    })();
    return () => {
      active = false;
    };
  }, []);
  useEffect(() => {
    // Better Auth broadcasts sign-in/out changes across tabs. Reload the
    // workspace before a different account can inherit this tab's draft.
    if (
      !authTransition &&
      loaded &&
      !sessionPending &&
      !sessionError &&
      (user?.id ?? null) !== (liveSession?.user.id ?? null)
    ) {
      window.location.reload();
    }
  }, [
    authTransition,
    loaded,
    sessionPending,
    sessionError,
    user?.id,
    liveSession?.user.id,
  ]);
  useEffect(() => {
    if (!loaded || user) return;
    try {
      sessionStorage.setItem(GUEST_DRAFT_KEY, JSON.stringify(theme));
      if (settings.rememberDraft)
        localStorage.setItem(GUEST_DRAFT_KEY, JSON.stringify(theme));
      else localStorage.removeItem(GUEST_DRAFT_KEY);
      // Report the result of writing the draft to external browser storage.
      // eslint-disable-next-line react-hooks/set-state-in-effect
      setSaveState(
        settings.rememberDraft
          ? "Guest draft · saved in this browser"
          : "Guest draft · this tab only",
      );
    } catch {
      setSaveState("Browser storage unavailable · export a backup");
    }
  }, [theme, loaded, user, settings.rememberDraft]);
  useEffect(() => {
    if (loaded) syncDraft(theme);
  }, [loaded, theme, settings.themeId, syncDraft]);
  function prepareSignIn() {
    if (user) return true;
    try {
      sessionStorage.setItem("themespace:guest-draft", JSON.stringify(theme));
      sessionStorage.setItem("themespace:continue-guest", "1");
      return true;
    } catch {
      notify(
        "Download your source before signing in; browser storage is unavailable.",
      );
      return false;
    }
  }
  function stageSignIn(event: React.MouseEvent<HTMLAnchorElement>) {
    if (!prepareSignIn()) event.preventDefault();
  }
  useEffect(() => {
    if (
      !draftReady ||
      !user ||
      sessionPending ||
      sessionError ||
      liveSession?.user.id !== user.id
    )
      return;
    const serialized = JSON.stringify(theme);
    latestJSON.current = serialized;
    const timer = setTimeout(() => {
      setSaveState("Saving…");
      saveQueue.current = saveQueue.current
        .catch(() => {})
        .then(async () => {
          try {
            await request("/api/draft", {
              method: "PUT",
              headers: {
                "Content-Type": "application/json",
                "X-ThemeSpace-Owner": user.id,
              },
              body: serialized,
            });
            if (latestJSON.current === serialized)
              setSaveState("All changes saved");
          } catch {
            if (latestJSON.current === serialized)
              setSaveState("Not saved — export a backup");
          }
        });
    }, 650);
    return () => clearTimeout(timer);
  }, [
    theme,
    draftReady,
    user,
    sessionPending,
    sessionError,
    liveSession?.user.id,
  ]);
  function chooseDraft(next: Theme) {
    dispatch({ type: "load", theme: next });
    setDraftChoice(null);
    setDraftReady(true);
    try {
      sessionStorage.removeItem("themespace:continue-guest");
    } catch {}
  }
  async function beforeSignOut() {
    if (!user || !draftReady) return;
    await saveQueue.current.catch(() => {});
    await request("/api/draft", {
      method: "PUT",
      headers: {
        "Content-Type": "application/json",
        "X-ThemeSpace-Owner": user.id,
      },
      body: JSON.stringify(theme),
    });
  }
  useEffect(() => {
    document.title =
      view === "theme" && detail
        ? `${detail.theme.name} — ThemeSpace`
        : view === "studio"
          ? "ThemeSpace — One theme. Yours everywhere."
          : `${view[0].toUpperCase() + view.slice(1)} — ThemeSpace`;
  }, [view, detail]);
  useEffect(() => {
    // This fetch synchronizes external collection data; state updates follow the request.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    if (view === "explore" || view === "theme") void refreshCatalog();
  }, [view, refreshCatalog]);
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (
        el.matches("input,textarea,select,[role=combobox],[role=switch]") ||
        el.isContentEditable
      )
        return;
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "z") {
        e.preventDefault();
        dispatch({ type: e.shiftKey ? "redo" : "undo" });
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, []);
  useEffect(() => {
    const onPop = () => {
      const { view: next, id } = readPath(window.location.pathname);
      const wanted =
        next === "apps" &&
        new URLSearchParams(window.location.search).get("theme");
      const several = readPicked(
        new URLSearchParams(window.location.search).get("apps"),
      );
      const failed = (error: Error) => notify(error.message);
      if (next === "theme" && id)
        entryOf(id, (entry) => {
          setDetail(entry);
          setView("theme");
        }).catch(failed);
      else if (wanted && wanted !== "studio")
        entryOf(wanted, (entry) => {
          setGiven(entry);
          setPickedApps(several);
          setApp(id);
          setView("apps");
        }).catch(failed);
      else {
        setGiven(wanted ? "studio" : undefined);
        setPickedApps(several);
        setApp(id);
        if (next === "explore") setFilters(readFilters(window.location.search));
        setView(next);
      }
    };
    window.addEventListener("popstate", onPop);
    // After a reload, Back makes Next put up the page it had then, which may
    // not be the address's: going from page to page here doesn't ask Next.
    const at = readPath(window.location.pathname);
    const lists = at.view === "apps" || at.view === "developers";
    const asked =
      new URLSearchParams(window.location.search).get("theme") ?? undefined;
    const had =
      typeof initialGiven === "object" ? initialGiven.id : initialGiven;
    if (
      at.view !== initialView ||
      (lists && at.id !== initialApp) ||
      (at.view === "apps" &&
        (asked !== had ||
          readPicked(
            new URLSearchParams(window.location.search).get("apps"),
          )?.join() !== initialPicked?.join()))
    )
      onPop();
    return () => window.removeEventListener("popstate", onPop);
  }, [notify, initialView, initialApp, initialGiven, initialPicked]);
  function navigate(next: View, entry?: Entry) {
    if (entry) setDetail(entry);
    go(next, next === "theme" ? (entry?.id ?? detail?.id) : undefined);
  }
  /** Opens a page, or one app's place on the Apps page. */
  function go(next: View, id?: string, back = false) {
    // Going back from a theme finds Explore as it was left.
    if (next === "explore" && !back) {
      setFilters(noFilters);
      exploreTop.current = 0;
    }
    setGiven(undefined);
    setPickedApps(undefined);
    setApp(id);
    setView(next);
    window.history.pushState(
      {},
      "",
      viewPath(next, id) + (back ? writeFilters(filters) : ""),
    );
    window.scrollTo({ top: 0, behavior: "instant" });
  }
  /** Opens the Apps page for one theme, or one app or several there. */
  function get(wanted: Entry | "studio", id?: string | string[]) {
    setGiven(wanted);
    setPickedApps(Array.isArray(id) ? id : undefined);
    setApp(Array.isArray(id) ? undefined : id);
    setView("apps");
    window.history.pushState(
      {},
      "",
      getPath(wanted === "studio" ? wanted : wanted.id, id),
    );
    window.scrollTo({ top: 0, behavior: "instant" });
  }
  // Imports wait until the workspace has opened, so they never race the saved draft.
  useEffect(() => {
    acceptImport.current = (picked: Theme) => {
      if (!loaded || draftChoice) return;
      companionImport.current = null;
      const next = structuredClone(picked);
      next.id = `${slugify(next.name).slice(0, 48)}-${crypto.randomUUID().slice(0, 8)}`;
      next.targets = next.targets.filter((id) =>
        exportTargets.some((t) => t.id === id),
      );
      dispatch({ type: "edit", theme: next });
      navigate("studio");
      if (new URLSearchParams(location.search).has("companion"))
        window.history.replaceState(
          window.history.state,
          "",
          location.pathname,
        );
      notify(
        `Picked up ${next.name} from the companion. Review it, then publish. Undo to go back.`,
      );
    };
    if (companionImport.current) acceptImport.current(companionImport.current);
  });
  // Load a theme shared via #share=<base64url> once the workspace is ready.
  const shareHandled = useRef(false);
  useEffect(() => {
    if (!loaded || draftChoice || shareHandled.current) return;
    const hash = window.location.hash;
    if (!hash.startsWith("#share=")) return;
    shareHandled.current = true;
    const payload = hash.slice("#share=".length);
    queueMicrotask(() => {
      window.history.replaceState({}, "", viewPath("studio"));
      setView("studio");
      try {
        const shared = decodeThemeShare(payload);
        shared.id = `${slugify(shared.name).slice(0, 48)}-${crypto.randomUUID().slice(0, 8)}`;
        shared.targets = shared.targets.filter((id) =>
          exportTargets.some((t) => t.id === id),
        );
        dispatch({ type: "edit", theme: shared });
        notify(`Loaded shared theme "${shared.name}". Undo to go back.`);
      } catch (error) {
        notify(
          error instanceof Error
            ? error.message
            : "Could not load shared theme link.",
        );
      }
    });
  }, [loaded, draftChoice, notify]);
  function deleteTheme({ id }: { id: string }) {
    const { item: own, sharing } = myThemes.find((t) => t.item.id === id)!;
    if (
      !window.confirm(
        sharing && sharing.access !== "private"
          ? `Delete ${own.name}? Its code and pages will stop opening for everyone.`
          : `Delete ${own.name}?`,
      )
    )
      return;
    void attempt(async () => {
      await library.remove("theme", own.id);
      await refreshCatalog();
    }, `Deleted ${own.name}.`);
  }
  function startRemix(entry: Entry) {
    if (!loaded) {
      notify("Your workspace is still opening. Please try again in a moment.");
      return;
    }
    const next = remixTheme(withTools(entry.theme), entry.version);
    next.id = `${slugify(entry.theme.name).slice(0, 48)}-${crypto.randomUUID().slice(0, 8)}`;
    next.parent!.id = entry.id;
    dispatch({ type: "edit", theme: next });
    navigate("studio");
    notify(`Made a personal copy of ${entry.theme.name}.`);
  }
  async function copy(text: string) {
    try {
      await navigator.clipboard.writeText(text);
      notify(text.length < 30 ? `Copied ${text}` : "Copied to clipboard.");
    } catch {
      notify("Clipboard unavailable. Download the file instead.");
    }
  }
  async function importTheme(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    if (!file) return;
    try {
      if (file.size > 262_144)
        throw new Error("Choose a theme file smaller than 256 KB.");
      const { theme: next, format } = importNativeTheme(
        await file.text(),
        file.name,
      );
      const removed = next.targets.filter(
        (id) => !exportTargets.some((t) => t.id === id),
      );
      next.targets = next.targets.filter((id) =>
        exportTargets.some((t) => t.id === id),
      );
      dispatch({ type: "edit", theme: next });
      notify(
        removed.length
          ? `Imported from ${format}; unavailable targets were removed.`
          : `Imported "${next.name}" from ${format}.`,
      );
    } catch (error) {
      notify(
        error instanceof Error ? error.message : "Could not import that file.",
      );
    } finally {
      event.target.value = "";
    }
  }
  async function shareThemeLink(theme: Theme) {
    try {
      const encoded = encodeThemeShare(theme);
      const url = `${window.location.origin}/#share=${encoded}`;
      await navigator.clipboard.writeText(url);
      notify("Shareable theme link copied to clipboard.");
    } catch {
      notify("Clipboard unavailable. Download Source JSON instead.");
    }
  }
  const shareTheme =
      shareTarget === "draft" ? draftSnapshot(theme) : shareTarget,
    shareSaved = library.items.find(
      (i) => i.kind === "theme" && i.id === shareTheme?.id,
    );
  async function openCode(code: string) {
    try {
      const found = await request<Entry & { code: string }>(
        `/api/codes/${code}`,
      );
      navigate("theme", { ...found, id: found.code, version: 1 });
    } catch (error) {
      notify(
        error instanceof Error ? error.message : "Couldn't open that code.",
      );
    }
  }
  /** The saved theme behind the page, when it's yours. */
  const ownDetail = myThemes.find(
    (i) => i.sharing && i.sharing.code === detail?.code,
  );
  const queryCode = readCode(filters.q);
  return (
    <AccountProvider
      beforeSignIn={prepareSignIn}
      beforeSignOut={beforeSignOut}
      onSessionTransition={setAuthTransition}
    >
      <div
        className={`site-shell ${view === "studio" || view === "fonts" || view === "apps" || view === "developers" || view === "explore" || view === "theme" ? "fit-shell" : ""}`}
      >
        <header className="site-header">
          <Link
            className="brand"
            href="/"
            prefetch={false}
            onClick={(e) => {
              if (e.metaKey || e.ctrlKey) return;
              e.preventDefault();
              navigate("home");
            }}
          >
            <span className="brand-mark" />
            themespace
          </Link>
          <nav aria-label="Main navigation">
            {navigation.map(({ view: item, label, also }) => (
              <a
                key={item}
                href={viewPath(item)}
                aria-current={
                  view === item
                    ? "page"
                    : also?.includes(view)
                      ? "true"
                      : undefined
                }
                onClick={(e) => {
                  if (!e.metaKey && !e.ctrlKey) {
                    e.preventDefault();
                    navigate(item);
                  }
                }}
              >
                {label}
              </a>
            ))}
          </nav>
          <div className="header-right">
            <ModeButton />
            {loaded && <AccountButton />}
          </div>
        </header>
        {view === "fonts" && (
          <div className="studio-bar">
            <button
              className="icon-button"
              aria-label="Back to Studio"
              title="Back to Studio"
              onClick={() => navigate("studio")}
            >
              <ArrowLeft size={16} />
            </button>
            <h1>Fonts</h1>
          </div>
        )}
        <main
          className={`main-shell${view === "studio" || view === "fonts" || view === "apps" || view === "developers" || view === "explore" || view === "theme" ? " main-shell-fit" : ""}`}
        >
          {draftChoice && (
            <section
              className="panel draft-choice"
              aria-labelledby="draft-choice-title"
            >
              <div>
                <h2 id="draft-choice-title">
                  Two drafts. Which one should we open?
                </h2>
                <p>
                  Your account already has a saved draft. Your browser copy is
                  safe here.
                </p>
              </div>
              <div className="draft-choice-actions">
                <button
                  className="primary-button"
                  onClick={() => chooseDraft(draftChoice.saved)}
                >
                  Open saved draft · {draftChoice.saved.name}
                </button>
                <button
                  className="secondary-button"
                  onClick={() => chooseDraft(draftChoice.browser)}
                >
                  Replace saved draft with browser copy
                </button>
              </div>
            </section>
          )}
          {view === "account" && (
            <AccountPage user={user} loaded={loaded} onUserChange={setUser} />
          )}
          {view === "settings" && (
            <SettingsPage draft={theme} notify={notify} />
          )}
          {view === "components" && (
            <>
              <div className="studio-heading">
                <div>
                  <h1>Components</h1>
                  <p className="subheading">
                    Explore foundations, controls, layouts, and app surfaces in{" "}
                    {theme.name}.
                  </p>
                </div>
                <button
                  className="secondary-button"
                  onClick={() => {
                    const name = `${slugify(theme.name)}-design-system`;
                    downloadBlob(
                      `${name}.zip`,
                      zipFiles(name, designSystemFiles(theme)),
                      "application/zip",
                    );
                  }}
                >
                  Export design system <Download size={14} />
                </button>
              </div>
              <ComponentGallery
                theme={theme}
                mode={appearance}
                initialLibrary={initialLibrary}
              />
            </>
          )}
          {view === "studio" && (
            <Studio
              theme={theme}
              change={change}
              side={appearance}
              onSide={setSide}
              notify={notify}
              saveState={saveState}
              waiting={!loaded || !!draftChoice}
              onUndo={
                history.past.length
                  ? () => dispatch({ type: "undo" })
                  : undefined
              }
              onRedo={
                history.future.length
                  ? () => dispatch({ type: "redo" })
                  : undefined
              }
              onSave={() =>
                void attempt(
                  () => library.save("theme", draftSnapshot(theme)),
                  `Saved ${theme.name}. It's in Explore, under Mine.`,
                )
              }
              onShare={() => setShareTarget("draft")}
              onGet={() => get("studio")}
              onImport={importTheme}
              onRepository={() => saveRepository(theme)}
              onSource={() =>
                downloadBlob(
                  "theme.json",
                  JSON.stringify(theme, null, 2),
                  "application/json",
                )
              }
              worn={settings.themeId === "draft"}
              onWear={() => {
                followDraft(theme);
                notify("ThemeSpace now follows your draft as you edit.");
              }}
              onSites={() => go("apps", websites)}
              packs={attachable}
              onSaveFonts={() => void saveFontsAsPack()}
              onFonts={() => navigate("fonts")}
              onImage={applyImage}
              shelf={{
                items: entries,
                mine: myThemes.map(({ item: own, sharing }) => ({
                  id: own.id,
                  theme: own,
                  code: sharing?.code,
                })),
                favorites,
                canKeep,
                loading:
                  !catalogError && entries.length <= presetEntries.length,
                load: () => void refreshCatalog(),
              }}
              onStart={(picked) => startRemix({ version: 1, ...picked })}
            />
          )}
          {view === "fonts" && (
            <FontPacksPage
              mine={myPacks}
              community={communityPacks}
              error={library.error || packsError}
              signedIn={!!user}
              activePack={
                settings.fonts.mode === "pack" ? settings.fonts.pack : undefined
              }
              theme={theme}
              appearance={appearance}
              onSave={async (pack) => {
                await library.save("fonts", pack);
                // What's using the pack here follows the edit.
                if (settings.fonts.pack?.id === pack.id)
                  update({ fonts: { ...settings.fonts, pack } });
                if (theme.fontPack?.id === pack.id)
                  change(attachFonts(theme, pack));
                notify(`Saved ${pack.name}.`);
              }}
              onDelete={(pack) =>
                attempt(
                  () => library.remove("fonts", pack.id),
                  `Deleted ${pack.name}. Themes it's attached to keep their fonts.`,
                )
              }
              onUse={(pack) =>
                update({
                  fonts: pack
                    ? { ...settings.fonts, mode: "pack", pack }
                    : { ...settings.fonts, mode: "sync" },
                })
              }
              onAttach={(pack) => {
                change(attachFonts(theme, pack));
                notify(
                  pack
                    ? `Attached ${pack.name} to ${theme.name}.`
                    : `${theme.name} has no fonts now.`,
                );
              }}
              onPublish={(pack) =>
                attempt(async () => {
                  const entry = await request<PublishedFontPack>("/api/fonts", {
                    method: "POST",
                    headers: {
                      "Content-Type": "application/json",
                      ...(user ? { "X-ThemeSpace-Owner": user.id } : {}),
                    },
                    body: JSON.stringify(pack),
                  });
                  setCommunityPacks((all) => [entry, ...all]);
                }, `Published ${pack.name}.`)
              }
            />
          )}
          {view === "explore" && (
            <Explore
              items={
                filters.tab === "favorites" ? [...entries, ...shared] : entries
              }
              loading={!catalogError && entries.length <= presetEntries.length}
              filters={filters}
              onFilters={filterThemes}
              topRef={exploreTop}
              open={filtersOpen}
              onOpenFilters={setFiltersOpen}
              onOpen={(entry) => navigate("theme", entry)}
              mine={myThemes.map(({ item: own, sharing }) => ({
                id: own.id,
                theme: own,
                code: sharing?.code,
                note: sharing
                  ? accessNames[sharing.access] +
                    (sharing.changed ? ", changes not shared" : "")
                  : "Not shared",
              }))}
              signedIn={!!user}
              favorites={favorites}
              canKeep={canKeep}
              onStar={star}
              onEdit={({ theme: own }) => {
                dispatch({ type: "edit", theme: own });
                navigate("studio");
                notify(`Opened ${own.name}. Undo to go back.`);
              }}
              onShare={({ theme: own }) => setShareTarget(own)}
              onDelete={deleteTheme}
              onRemix={startRemix}
              onCopyCode={async ({ theme: picked, code }) =>
                copy(showCode(code ?? (await shippedCode(picked))))
              }
            >
              {catalogError && (
                <div className="notice warning" role="alert">
                  <span>{catalogError}</span>
                  <button
                    className="text-button"
                    onClick={() => void refreshCatalog()}
                  >
                    Retry
                  </button>
                </div>
              )}
              {queryCode && (
                <button
                  className="secondary-button open-code"
                  onClick={() => void openCode(queryCode)}
                >
                  Open the theme with code{" "}
                  <span className="theme-code">{showCode(queryCode)}</span>
                  <ArrowRight size={14} />
                </button>
              )}
            </Explore>
          )}
          {view === "home" && (
            <HomePage
              count={themeCount}
              go={go}
              onMake={(made) =>
                startRemix({ id: "comfy", theme: made, version: 1 })
              }
            />
          )}
          {view === "hub" && <HubPage go={go} />}
          {view === "developers" && (
            <DevelopersPage
              selected={app}
              onSelect={(id) => go("developers", id)}
              go={go}
            />
          )}
          {view === "apps" && (
            <AppsPage
              // Another theme starts over; going from app to app doesn't.
              key={typeof given === "object" ? given.id : given}
              selected={app}
              onSelect={(id) => (given ? get(given, id) : go("apps", id))}
              theme={typeof given === "object" ? given.theme : theme}
              given={
                given && {
                  name: givenTheme.name,
                  builtIn:
                    typeof given === "object"
                      ? !!given.preset
                      : presets.some((preset) => sameLook(preset, theme)),
                  onBack: () =>
                    given === "studio"
                      ? navigate("studio")
                      : navigate("theme", given),
                  backTo: given === "studio" ? "Studio" : givenTheme.name,
                  onCompanion: companionConnected
                    ? () => sendToCompanion(givenTheme)
                    : undefined,
                }
              }
              picked={pickedApps}
              onSeveral={given && ((ids) => get(given, ids))}
              ready={loaded || typeof given === "object"}
              companionConnected={companionConnected}
              go={go}
            />
          )}
          {view === "theme" && detail && (
            <ThemePage
              key={detail.id}
              theme={detail.theme}
              note={
                detail.preset
                  ? undefined
                  : detail.access
                    ? {
                        private: "Only you can open it",
                        code: "Shared with a code",
                        public: "Public",
                      }[detail.access]
                    : `Version ${detail.version}`
              }
              versions={
                detail.preset
                  ? entries.filter(
                      (e) =>
                        e.preset &&
                        e.id !== detail.id &&
                        familyOf(e) === familyOf(detail),
                    )
                  : []
              }
              onVersion={(entry) => navigate("theme", entry)}
              onBack={() => go("explore", undefined, true)}
              codeButton={
                <CodeButton entry={detail} onCopy={(code) => void copy(code)} />
              }
              star={
                canKeep && (
                  <StarButton
                    className="secondary-button theme-star"
                    name={detail.theme.name}
                    on={favorites.includes(favoriteOf(detail))}
                    onClick={() => star(favoriteOf(detail))}
                  />
                )
              }
              onCopy={(text) => void copy(text)}
              onGet={() => get(detail)}
              onRemix={() => startRemix(detail)}
              onWear={() => {
                applyTheme(detail.theme);
                notify(`${detail.theme.name} applied to ThemeSpace.`);
              }}
              onRepository={() => saveRepository(detail.theme)}
              onSave={() =>
                downloadBlob(
                  "theme.json",
                  JSON.stringify(detail.theme, null, 2),
                  "application/json",
                )
              }
              onShare={
                detail.mine || ownDetail
                  ? () => setShareTarget(ownDetail?.item ?? detail.theme)
                  : undefined
              }
              onCompanion={
                companionConnected
                  ? () => sendToCompanion(detail.theme)
                  : undefined
              }
            />
          )}
        </main>
        <SiteFooter />
        <Modal
          open={!!shareTheme}
          onOpenChange={(open) => !open && setShareTarget(undefined)}
          title={`Share ${shareTheme?.name ?? "this theme"}`}
          description="A short code opens this theme in apps and on Explore."
        >
          {shareTheme && (
            <ShareTheme
              theme={shareTheme}
              sharing={
                shareSaved?.kind === "theme" ? shareSaved.sharing : undefined
              }
              edited={
                !shareSaved ||
                JSON.stringify(shareSaved.item) !== canonical(shareTheme)
              }
              signedIn={!!user}
              onSignIn={stageSignIn}
              onShare={async (access) => {
                await library.share(shareTheme, access);
                notify(
                  {
                    private: `${shareTheme.name} is private.`,
                    code: `Anyone with the code can open ${shareTheme.name}.`,
                    public: `${shareTheme.name} is on Explore.`,
                  }[access],
                );
                void refreshCatalog();
              }}
              onCopy={(text) => void copy(text)}
              onCopyWhole={() => void shareThemeLink(shareTheme)}
            />
          )}
        </Modal>
        {toast && (
          <div className="toast" role="status">
            <CheckCheck size={15} />
            {toast}
            <button
              aria-label="Dismiss notification"
              onClick={() => setToast("")}
            >
              <X size={13} />
            </button>
          </div>
        )}
      </div>
    </AccountProvider>
  );
}
