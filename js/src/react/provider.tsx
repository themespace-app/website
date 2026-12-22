import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useLayoutEffect,
  useMemo,
  useState,
  useSyncExternalStore,
  type ReactNode,
} from "react";
import type { Appearance } from "../../../web/lib/theme";
import type { Draft } from "../core/draft";
import { nearest, type Added, type Settings } from "../core/settings";
import { createThemeStore, type StoreOptions, type ThemeStore } from "../core/store";
import { FloatingEditor } from "./floating";
import { TryBar } from "./trying";

const Store = createContext<ThemeStore | null>(null);
// React 18 warns about a layout effect on the server, where neither runs.
export const useBeforePaint = typeof window === "undefined" ? useEffect : useLayoutEffect;

/** What the panel last said. */
export type Message = {
  text: string;
  problem?: boolean;
  /** A code that opened nothing, which its owner may be able to open. */
  locked?: string;
};
/** A theme that's being made. */
export type Editing = {
  /** Another for each time someone starts. */
  id: number;
  draft: Draft;
  appearance: Appearance;
  /** Every colour, instead of the eight most come from. */
  advanced: boolean;
  /** Over every page, or in the panel's place. */
  popup: boolean;
};
/** What goes on between the panel and the editor, which stays as the person changes pages. */
type Session = {
  message?: Message;
  say: (message?: Message) => void;
  editing?: Editing;
  start: (draft: Draft, popup: boolean) => void;
  change: (edit: (editing: Editing) => Partial<Editing>) => void;
  stop: () => void;
  /** A theme the app wears until someone keeps it or goes back. */
  trying?: Added;
  /** Wears a theme without saving it, or goes back. */
  tryOut: (added?: Added) => void;
};
const Session = createContext<Session | null>(null);

export type ThemeSpaceProviderProps = StoreOptions & { children?: ReactNode };
/**
 * Puts the person's theme on the page and remembers it. Wrap the app in one: while
 * someone makes a theme, it also keeps the editor over every page.
 * The options are read once, when it first appears.
 */
export function ThemeSpaceProvider({ children, ...options }: ThemeSpaceProviderProps) {
  const [store] = useState(() => createThemeStore(options));
  const [message, say] = useState<Message>(),
    [editing, setEditing] = useState<Editing>(),
    [trying, tryOut] = useState<Added>();
  useBeforePaint(() => store.start(), [store]);
  const start = useCallback(
    (draft: Draft, popup: boolean) => {
      say(undefined);
      tryOut(undefined);
      setEditing((old) => ({
        id: (old?.id ?? 0) + 1,
        draft,
        appearance: nearest(draft.theme, store.appearance()),
        advanced: false,
        popup,
      }));
    },
    [store],
  );
  const change = useCallback<Session["change"]>(
    (edit) => setEditing((old) => old && { ...old, ...edit(old) }),
    [],
  );
  const stop = useCallback(() => setEditing(undefined), []);
  const session = useMemo(
    () => ({ message, say, editing, start, change, stop, trying, tryOut }),
    [message, editing, start, change, stop, trying],
  );
  return (
    <Store.Provider value={store}>
      <Session.Provider value={session}>
        {children}
        {trying && <TryBar trying={trying} />}
        {editing?.popup && <FloatingEditor key={editing.id} editing={editing} />}
      </Session.Provider>
    </Store.Provider>
  );
}

const missing = () =>
  new Error("Put <ThemeSpaceProvider> around the part of the app that uses ThemeSpace.");
export function useStore(): ThemeStore {
  const store = useContext(Store);
  if (!store) throw missing();
  return store;
}
export function useSession(): Session {
  const session = useContext(Session);
  if (!session) throw missing();
  return session;
}

/** The person's settings, the appearance on screen, and a way to change them. */
export function useThemeSpace(): {
  settings: Settings;
  appearance: Appearance;
  setSettings: (next: Settings) => void;
} {
  const store = useStore();
  return {
    settings: useSyncExternalStore(store.subscribe, store.get, () => store.initial),
    appearance: useSyncExternalStore(store.subscribe, store.appearance, () =>
      store.initial.mode === "dark" ? "dark" : "light",
    ),
    setSettings: store.set,
  };
}
