import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { readCode, showCode } from "../../../web/lib/codes";
import { parseTheme, presets, type Theme } from "../../../web/lib/theme";
import {
  canOpenPrivate,
  explore,
  lookUp,
  NoTheme,
  openPrivate,
  signIn,
  signOut,
  type Code,
  type Found,
} from "../core/online";
import { add, builtIn, loadThemes, search, type Settings } from "../core/settings";
import { Cards, type Card } from "./cards";
import type { MenuItem } from "./menu";
import type { Message } from "./panel";
import { useStore, useThemeSpace } from "./provider";

const pageSize = 24;
const tabs = { all: "All", mine: "Mine", explore: "Explore" } as const;
type Tab = keyof typeof tabs;

/** Every theme in the app, the person's own, and what's published on ThemeSpace. */
export function Browser({
  online,
  server,
  signsIn,
  openPage,
  message,
  menu,
  onChange,
  onMessage,
  onDone,
}: {
  online: boolean;
  server: string;
  signsIn: boolean;
  openPage: (address: string) => void;
  message: ReactNode;
  menu: (theme: Theme) => MenuItem[];
  onChange: (next: Settings) => void;
  onMessage: (message?: Message) => void;
  onDone: (said?: string) => void;
}) {
  const { settings, setSettings } = useThemeSpace();
  const id = useId();
  const [entry, setEntry] = useState(""),
    [waiting, setWaiting] = useState(false),
    [tab, setTab] = useState<Tab>("all"),
    [query, setQuery] = useState(""),
    [shown, setShown] = useState(pageSize),
    [known, setKnown] = useState<readonly Theme[]>(presets);
  useEffect(() => {
    let here = true;
    // Without the rest of them the starters are still worth showing.
    loadThemes().then((all) => here && setKnown(all), () => {});
    return () => {
      here = false;
    };
  }, []);
  // Adding can take a while, and the settings may change meanwhile.
  const latest = useRef(settings);
  latest.current = settings;
  const [locked, setLocked] = useState<string>(),
    leaving = useRef<AbortController>(null);
  useEffect(() => {
    leaving.current = new AbortController();
    return () => leaving.current?.abort();
  }, []);
  const store = useStore();
  const [login, setLogin] = useState(() => {
    const kept = signsIn && online ? store.login() : undefined;
    return kept?.server === server.replace(/\/+$/, "") ? kept : undefined;
  });
  const [signingIn, setSigningIn] = useState<{ shown?: Code; cancel: () => void }>();
  function keep(next: typeof login) {
    setLogin(next);
    store.setLogin(next);
    return next;
  }
  function leave() {
    if (login) void signOut(login);
    keep(undefined);
  }
  /** Signs in, then tries the code again. */
  async function enter(code: string) {
    const stop = new AbortController(),
      here = AbortSignal.any([stop.signal, leaving.current!.signal]);
    const cancel = () => stop.abort();
    onMessage(undefined);
    setLocked(undefined);
    setSigningIn({ cancel });
    try {
      const next = await signIn(
        server,
        (shown) => {
          setSigningIn({ shown, cancel });
          openPage(shown.page);
        },
        here,
      );
      keep(next);
      void use(lookUp(code, server, next));
    } catch (error) {
      if (!here.aborted) onMessage({ text: (error as Error).message, problem: true });
    }
    if (!leaving.current!.signal.aborted) setSigningIn(undefined);
  }
  const published = useExplore(tab === "explore", query, server);

  /** Adds what was typed: a code, or a theme's JSON. */
  async function find(): Promise<{ theme: Theme; code?: string }> {
    const text = entry.trim();
    // A link to a theme ends in its code.
    const code = readCode(text.replace(/^https?:\/\/.*\/(?=[^/]+\/*$)/i, "").replace(/\/+$/, ""));
    if (code) {
      const theme = await builtIn(code);
      if (theme) return { theme };
      if (online) return lookUp(code, server, login);
      throw new Error(`This app has no theme with the code ${showCode(code)}.`);
    }
    if (text.startsWith("{")) return { theme: readFile(text) };
    throw new Error(
      "That isn't a theme code or a theme's JSON. Codes are 5 or 8 letters without vowels, like SHJLK or KQMX-HTZR.",
    );
  }
  async function use(finding: Promise<{ theme: Theme; code?: string } | null>) {
    const here = leaving.current!.signal;
    onMessage(undefined);
    setLocked(undefined);
    setWaiting(true);
    try {
      const [found, all] = [await finding, await loadThemes().catch(() => [])];
      if (here.aborted) return;
      if (found) {
        const added = add(latest.current, found.theme, found.code, all);
        setSettings(added.settings);
        return onDone(`Now using ${added.theme.name}.`);
      }
      onMessage({ text: "Nothing was added." });
    } catch (error) {
      if (here.aborted) return;
      onMessage({ text: (error as Error).message, problem: true });
      if (!(error instanceof NoTheme)) return setWaiting(false);
      if (error.ended) leave();
      // Someone signed in has had their own themes looked through.
      const again = signsIn ? error.ended || !store.login() : canOpenPrivate();
      if (again) setLocked(error.code);
    }
    setWaiting(false);
  }

  const busy = waiting || !!signingIn;
  const mine = settings.added.map((a) => a.theme);
  const list: Card[] =
    tab === "explore"
      ? published.found
      : search(
          tab === "mine"
            ? mine
            : [...known.slice(0, presets.length), ...mine, ...known.slice(presets.length)],
          query,
        ).map((theme) => ({ theme }));
  const left = list.length - shown;
  return (
    <div className="tsp-page">
      <div className="tsp-row tsp-top">
        <button type="button" className="tsp-button" onClick={() => onDone()}>
          Back
        </button>
        <h3 tabIndex={-1} data-tsp-start>
          Add a theme
        </h3>
        {login && (
          <div className="tsp-row tsp-account">
            {login.name ? (
              <span>
                <span className="tsp-wide">Signed in as </span>
                {login.name}
              </span>
            ) : (
              <span>
                Signed in<span className="tsp-wide"> to ThemeSpace</span>
              </span>
            )}
            <button type="button" className="tsp-button" onClick={leave}>
              Sign out
            </button>
          </div>
        )}
      </div>
      <form
        className="tsp-row tsp-entry"
        onSubmit={(event) => {
          event.preventDefault();
          if (entry.trim() && !busy) void use(find());
        }}
      >
        <label htmlFor={id}>Code</label>
        <input
          id={id}
          className="tsp-input"
          value={entry}
          readOnly={busy}
          placeholder="KQMX-HTZR, or a theme's JSON"
          autoComplete="off"
          spellCheck={false}
          onChange={(event) => {
            setEntry(event.target.value);
            setLocked(undefined);
            onMessage(undefined);
          }}
        />
        <button className="tsp-button" disabled={!entry.trim() || busy}>
          {waiting ? "Adding…" : "Add"}
        </button>
      </form>
      {message}
      {locked && (
        <div className="tsp-row tsp-step">
          <span>
            {signsIn
              ? "If it's one of your private themes, sign in to add it."
              : "Is it one of your private themes?"}
          </span>
          <button
            type="button"
            className="tsp-button tsp-primary"
            onClick={() =>
              signsIn
                ? void enter(locked)
                : void use(openPrivate(locked, server, leaving.current!.signal))
            }
          >
            {signsIn ? "Sign in" : "Get it from ThemeSpace"}
          </button>
        </div>
      )}
      {signingIn && (
        <div className="tsp-section tsp-step" role="status">
          {signingIn.shown && (
            <>
              <p>
                Check that your browser shows this sign-in code, then approve it. If nothing
                opened, go to {signingIn.shown.address}.
              </p>
              <strong className="tsp-code">{signingIn.shown.code}</strong>
            </>
          )}
          <div className="tsp-row">
            {signingIn.shown && (
              <button
                type="button"
                className="tsp-button tsp-primary"
                onClick={() => openPage(signingIn.shown!.page)}
              >
                Open browser again
              </button>
            )}
            <button type="button" className="tsp-button" onClick={signingIn.cancel}>
              Cancel
            </button>
            <span className="tsp-hint tsp-waiting">
              {signingIn.shown
                ? "Waiting for you to approve it…"
                : "Getting a code from ThemeSpace…"}
            </span>
          </div>
        </div>
      )}
      <div className="tsp-heading">
        <div className="tsp-tabs" role="group" aria-label="Which themes to show">
          {(Object.keys(tabs) as Tab[])
            .filter((key) => online || key !== "explore")
            .map((key) => (
              <button
                key={key}
                type="button"
                aria-pressed={tab === key}
                onClick={() => {
                  setTab(key);
                  setShown(pageSize);
                  setLocked(undefined);
                  onMessage(undefined);
                }}
              >
                {tabs[key]}
              </button>
            ))}
        </div>
        <input
          type="search"
          className="tsp-input"
          aria-label="Search themes"
          placeholder="Search names and authors"
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setShown(pageSize);
          }}
        />
      </div>
      {list.length > 0 ? (
        <Cards browsing list={list.slice(0, shown)} menu={menu} onChange={onChange} />
      ) : (
        <div className="tsp-empty" role="status">
          <Nothing tab={tab} searching={!!query.trim()} published={published} />
        </div>
      )}
      {left > 0 && (
        <button
          type="button"
          className="tsp-button tsp-more"
          onClick={() => setShown(shown + pageSize * 2)}
        >
          Show more ({left} left)
        </button>
      )}
    </div>
  );
}

/** Why there are no cards. */
function Nothing({
  tab,
  searching,
  published,
}: {
  tab: Tab;
  searching: boolean;
  published: ReturnType<typeof useExplore>;
}) {
  if (tab === "explore" && published.problem)
    return (
      <>
        <p>{published.problem}</p>
        <button type="button" className="tsp-button" onClick={published.retry}>
          Try again
        </button>
      </>
    );
  if (tab === "explore" && published.loading) return <p>Loading themes from ThemeSpace…</p>;
  const [title, hint] = searching
    ? ["No themes found", "Try another name or author."]
    : tab === "mine"
      ? ["No themes of your own yet", "Add one with its code, or go back and create one."]
      : ["Nothing published yet", "Publish the first on themespace.app."];
  return (
    <>
      <strong>{title}</strong>
      <p>{hint}</p>
    </>
  );
}

function readFile(text: string): Theme {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    throw new Error("That JSON is incomplete or has a mistake in it.");
  }
  return parseTheme(value);
}

/** Searches what's published, once typing rests. Asks nothing until it's wanted. */
function useExplore(wanted: boolean, query: string, server: string) {
  type Answer = { query: string; found: Found[]; problem?: string };
  const [answer, setAnswer] = useState<Answer>(),
    [tries, setTries] = useState(0);
  const loaded = !!answer && answer.query === query;
  useEffect(() => {
    if (!wanted || loaded) return;
    const stop = new AbortController();
    const wait = setTimeout(
      () =>
        explore(query, server, stop.signal).then(
          (found) => setAnswer({ query, found }),
          (error: Error) =>
            !stop.signal.aborted && setAnswer({ query, found: [], problem: error.message }),
        ),
      answer ? 350 : 0,
    );
    return () => {
      clearTimeout(wait);
      stop.abort();
    };
    // `answer` only decides how long to wait.
  }, [wanted, loaded, query, server, tries]);
  return {
    // What was found before stays until the new answer is here.
    found: answer?.found ?? [],
    problem: loaded ? answer.problem : undefined,
    loading: !loaded,
    retry: () => {
      setAnswer(undefined);
      setTries(tries + 1);
    },
  };
}
