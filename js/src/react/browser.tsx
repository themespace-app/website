import { useEffect, useLayoutEffect, useRef, useState, type ReactNode, type RefObject } from "react";
import type { Appearance, Theme } from "../../../web/lib/theme";
import { explore, savedThemes, type Found as Published } from "../core/online";
import { search } from "../core/settings";
import { AccountLine, Offer, SignInStep, Waiting, type Account, type Online } from "./account";
import { cardOf, Cards, Found, Tool, type Actions, type Card } from "./cards";
import { Add, Back, Close, Import, Search } from "./icons";
import { useSession, useStore, useThemeSpace } from "./provider";

const pageSize = 24;
export type Tab = "all" | "mine" | "explore";
export type Browsing = { tab: Tab; importing: boolean };
type Shared = Online & {
  account: Account;
  message: ReactNode;
  at: Browsing;
  onMove: (to: Partial<Browsing>) => void;
  onClose: () => void;
};

/** "Add a theme": every theme, and a way to bring one in. */
export function Browser({
  popup,
  ...rest
}: Shared & {
  popup: boolean;
  actions: Actions;
  onUse: (card: Card, only?: Appearance) => void;
}) {
  const { account, at, onMove, onClose, message, online } = rest;
  const { catalog } = useStore();
  const [query, setQuery] = useState("");
  const title = at.importing ? "Import a theme" : "Add a theme";
  const page = (
    <div className="tsp-page">
      <div className="tsp-row tsp-top">
        {at.importing && (online || catalog.hasMore) && (
          <Tool hint="Back" onClick={() => onMove({ importing: false })}>
            <Back />
          </Tool>
        )}
        <h3 tabIndex={-1} data-tsp-start>
          {title}
        </h3>
        <AccountLine account={account} />
        <Tool hint="Close" onClick={onClose}>
          <Close />
        </Tool>
      </div>
      {at.importing ? (
        <Importing {...rest} />
      ) : (
        <Library {...rest} query={query} onQuery={setQuery} message={message} />
      )}
    </div>
  );
  return popup ? (
    <Dialog title={title} fits={at.importing} onClose={onClose}>
      {page}
    </Dialog>
  ) : (
    page
  );
}

/** Over the whole window. The browser keeps the keyboard inside, and gives it back. */
function Dialog({
  title,
  fits,
  onClose,
  children,
}: {
  title: string;
  /** As tall as what's in it, instead of one size as lists come and go. */
  fits: boolean;
  onClose: () => void;
  children: ReactNode;
}) {
  const dialog = useRef<HTMLDialogElement>(null),
    pressed = useRef(false);
  useLayoutEffect(() => {
    const shown = dialog.current!;
    shown.showModal();
    shown.querySelector<HTMLElement>("[data-tsp-start]")?.focus();
    return () => shown.close();
  }, []);
  return (
    <dialog
      ref={dialog}
      className="tsp-root tsp-dialog"
      data-fits={fits || undefined}
      aria-label={title}
      onCancel={(event) => {
        // A file window that was closed says so here too.
        if (event.target !== dialog.current) return;
        event.preventDefault();
        onClose();
      }}
      // Only a press that began and ended on the shade is one on the shade.
      onPointerDown={(event) => (pressed.current = event.target === dialog.current)}
      onClick={(event) => pressed.current && event.target === dialog.current && onClose()}
    >
      {children}
    </dialog>
  );
}

function Library({
  online,
  server,
  account,
  message,
  at: { tab },
  onMove,
  actions,
  onUse,
  query,
  onQuery,
}: Shared & {
  actions: Actions;
  onUse: (card: Card, only?: Appearance) => void;
  query: string;
  onQuery: (query: string) => void;
}) {
  const { settings } = useThemeSpace(),
    { catalog } = useStore(),
    { say } = useSession();
  const [shown, setShown] = useState(pageSize),
    [, setLoaded] = useState(false);
  useEffect(() => {
    let here = true;
    // Without the rest of them the first ones are still worth showing.
    catalog.load().then(() => here && setLoaded(true), () => {});
    return () => {
      here = false;
    };
  }, [catalog]);
  const wanted = query.trim();
  const published = useExplore(online && tab === "explore", wanted, server),
    saved = useSaved(tab === "mine", account);
  function open(next: Tab) {
    say(undefined);
    setShown(pageSize);
    onMove({ tab: next });
  }

  const mine = settings.added.map((a) => a.theme);
  const local: Record<Tab, readonly Theme[]> = {
    all: [...catalog.themes, ...mine, ...catalog.rest()],
    mine,
    explore: [],
  };
  const theirs = {
    all: [],
    mine: saved.found.filter((f) => !settings.added.some((a) => a.code === f.code)),
    explore: published.found,
  }[tab];
  // Results of the search before this one are still here at first.
  const matching = new Set(search(theirs.map((f) => f.theme), wanted));
  const list: Card[] = [
    ...search(local[tab], wanted).map((theme) => cardOf(settings, theme, catalog)),
    ...theirs.filter((f) => matching.has(f.theme)).map((f) => ({ ...f, found: true })),
  ];
  const left = list.length - shown;
  const tabs: [Tab, string][] = [
    ["all", "All"],
    // Without accounts there's nobody for it to be "mine" to.
    ["mine", online ? "Mine" : "Added"],
    ...(online ? [["explore", "Explore"] as [Tab, string]] : []),
  ];
  const missing = tab === "mine" && (saved.problem || saved.loading) && (
    <div className="tsp-row tsp-quiet" role="status">
      {saved.problem ? (
        <>
          {saved.problem}
          <button type="button" className="tsp-button" onClick={saved.retry}>
            Try again
          </button>
        </>
      ) : (
        <Waiting>Loading your ThemeSpace themes…</Waiting>
      )}
    </div>
  );
  return (
    <>
      <div className="tsp-row tsp-finding">
        <div className="tsp-search">
          <Search />
          <input
            type="search"
            className="tsp-input"
            aria-label="Search themes"
            placeholder="Search names and authors"
            value={query}
            onChange={(event) => {
              onQuery(event.target.value);
              setShown(pageSize);
            }}
          />
        </div>
        <button
          type="button"
          className="tsp-button"
          onClick={() => {
            say(undefined);
            onMove({ importing: true });
          }}
        >
          <Import />
          Import
        </button>
      </div>
      <div className="tsp-tabs" role="group" aria-label="Which themes to show">
        {tabs.map(([key, label]) => (
          <button key={key} type="button" aria-pressed={tab === key} onClick={() => open(key)}>
            {label}
          </button>
        ))}
      </div>
      {message}
      {tab === "mine" && account.signingIn && <SignInStep account={account} />}
      {tab === "mine" && account.hasAccount && !account.login && !account.signingIn && (
        <Offer
          why="Sign in to see your ThemeSpace themes."
          action="Sign in"
          onClick={() => void account.enter()}
        />
      )}
      <div key={tab} className="tsp-list">
        {list.length > 0 ? (
          <Cards browsing list={list.slice(0, shown)} actions={actions} onUse={onUse} />
        ) : (
          !missing && (
            <div className="tsp-empty" role="status">
              <Nothing tab={tab} online={online} searching={!!wanted} published={published} />
            </div>
          )
        )}
        {missing}
        {tab === "all" && wanted && online && (
          <button type="button" className="tsp-button tsp-middle" onClick={() => open("explore")}>
            <Search />
            Search ThemeSpace for “{wanted}”
          </button>
        )}
        {left > 0 && (
          <button
            type="button"
            className="tsp-button"
            onClick={() => setShown(shown + pageSize * 2)}
          >
            Show more ({left} left)
          </button>
        )}
      </div>
    </>
  );
}

/** Why there are no cards. */
function Nothing({
  tab,
  online,
  searching,
  published,
}: {
  tab: Tab;
  online: boolean;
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
  if (tab === "explore" && published.loading)
    return <Waiting>Loading themes from ThemeSpace…</Waiting>;
  const [title, hint] = searching
    ? ["No themes found", "Try another name or author."]
    : tab !== "mine"
      ? ["Nothing published yet", "Publish the first on themespace.app."]
      : online
        ? ["No themes of your own yet", "Import one, or close this and create one."]
        : ["Nothing added yet", "Import a theme, or close this and create one."];
  return (
    <>
      <strong>{title}</strong>
      <p>{hint}</p>
    </>
  );
}

const example = `{\n  "schemaVersion": 1,\n  "name": "Rosewood",\n  "modes": { … }\n}`;

/** Bringing in a theme with a code or link, a file, or pasted JSON. */
function Importing({ account, message, online, onMove, onClose }: Shared) {
  const { say, message: said } = useSession(),
    { catalog } = useStore();
  const [code, setCode] = useState(""),
    [json, setJson] = useState("");
  const { found } = account;
  const waiting = account.busy || !!account.signingIn,
    entered = code.trim() || json.trim();
  const trying = useRef<HTMLButtonElement>(null);
  useEffect(() => trying.current?.focus(), [found]);
  const typing = (set: (text: string) => void) => (event: { target: { value: string } }) => {
    set(event.target.value);
    say(undefined);
  };
  if (found)
    return (
      <div className="tsp-importing">
        <div className="tsp-fields">
          {message}
          <Found card={found} />
        </div>
        <div className="tsp-row tsp-end">
          <button
            type="button"
            className="tsp-button"
            onClick={() => {
              say(undefined);
              account.forget();
            }}
          >
            Choose another
          </button>
          <button type="button" className="tsp-button" onClick={account.addFound}>
            <Add />
            Add
          </button>
          <button
            ref={trying}
            type="button"
            className="tsp-button tsp-primary"
            onClick={account.tryFound}
          >
            Try it
          </button>
        </div>
      </div>
    );
  return (
    <form
      className="tsp-importing"
      onSubmit={(event) => {
        event.preventDefault();
        if (entered && !waiting) void account.bring(entered);
      }}
    >
      <div className="tsp-fields">
        {message}
        <label className="tsp-field">
          Theme code or link
          <input
            className="tsp-input"
            aria-invalid={!!said?.problem && !!code.trim()}
            value={code}
            readOnly={waiting}
            placeholder="KQMX-HTZR"
            autoComplete="off"
            spellCheck={false}
            onChange={typing(setCode)}
          />
        </label>
        {account.busy ? (
          <Waiting>Looking it up…</Waiting>
        ) : (
          !account.signingIn && (
            <p className="tsp-quiet">
              From a theme's page on ThemeSpace, or someone who shared theirs.
            </p>
          )
        )}
        <SignInStep account={account} />
        <p className="tsp-or">OR USE A FILE OR JSON</p>
        <DropBox
          title="Theme file"
          hint="Drop a ThemeSpace .json file, or choose one"
          action={
            <>
              <Import />
              Choose file
            </>
          }
          accept=".json,application/json"
          disabled={waiting}
          onFile={(file) =>
            void readFile(file).then(account.bring, (error: Error) =>
              say({ text: error.message, problem: true }),
            )
          }
        />
        <label className="tsp-field">
          Theme JSON
          <textarea
            className="tsp-input"
            rows={7}
            value={json}
            readOnly={waiting}
            placeholder={example}
            spellCheck={false}
            onChange={typing(setJson)}
          />
        </label>
      </div>
      <div className="tsp-row tsp-end">
        {!account.signingIn && (
          <button
            type="button"
            className="tsp-button"
            onClick={() => {
              say(undefined);
              if (online || catalog.hasMore) onMove({ importing: false });
              else onClose();
            }}
          >
            Cancel
          </button>
        )}
        <button
          className={`tsp-button${entered && !waiting ? " tsp-primary" : ""}`}
          disabled={!entered || waiting}
        >
          <Add />
          Import theme
        </button>
      </div>
    </form>
  );
}

/** The text of a theme file. */
export async function readFile(file: File): Promise<string> {
  if (file.size > 1024 * 1024) throw new Error("Choose a theme file smaller than 1 MB.");
  return file.text().catch(() => {
    throw new Error("That file couldn't be opened. Choose another.");
  });
}

/** Takes a file, chosen or dropped. */
export function DropBox({
  title,
  hint,
  action,
  accept,
  disabled,
  onFile,
}: {
  title: string;
  hint: string;
  action: ReactNode;
  accept: string;
  disabled: boolean;
  onFile: (file: File) => void;
}) {
  const picker = useRef<HTMLInputElement>(null),
    [over, setOver] = useState(false);
  return (
    <div
      className="tsp-drop"
      data-over={over || undefined}
      onDragOver={(event) => {
        if (!event.dataTransfer.types.includes("Files")) return;
        event.preventDefault();
        setOver(!disabled);
      }}
      onDragLeave={() => setOver(false)}
      onDrop={(event) => {
        event.preventDefault();
        setOver(false);
        const [file] = event.dataTransfer.files;
        if (file && !disabled) onFile(file);
      }}
    >
      <div>
        <strong>{title}</strong>
        <p className="tsp-quiet">{hint}</p>
      </div>
      <button
        type="button"
        className="tsp-button"
        disabled={disabled}
        onClick={() => picker.current!.click()}
      >
        {action}
      </button>
      <FilePicker picker={picker} label={title} accept={accept} onFile={onFile} />
    </div>
  );
}

export function FilePicker({
  picker,
  label,
  accept,
  onFile,
}: {
  picker: RefObject<HTMLInputElement | null>;
  label: string;
  accept: string;
  onFile: (file: File) => void;
}) {
  return (
    <input
      ref={picker}
      type="file"
      hidden
      aria-label={label}
      accept={accept}
      onChange={(event) => {
        const file = event.target.files?.[0];
        // The same file can be chosen again.
        event.target.value = "";
        if (file) onFile(file);
      }}
    />
  );
}

/** Searches what's published, once typing rests. Asks nothing until it's wanted. */
function useExplore(wanted: boolean, query: string, server: string) {
  type Answer = { query: string; found: Published[]; problem?: string };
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

/** The themes of the account someone's signed in to, asked for once. */
function useSaved(wanted: boolean, { login, ended }: Account) {
  const [answer, setAnswer] = useState<{ token: string; found: Published[]; problem?: string }>();
  const token = login?.token,
    loaded = !!answer && answer.token === token;
  useEffect(() => {
    if (!wanted || !login || loaded) return;
    let here = true;
    savedThemes(login).then(
      (found) => {
        if (!here) return;
        if (found) setAnswer({ token: login.token, found });
        else ended();
      },
      (error: Error) =>
        here && setAnswer({ token: login.token, found: [], problem: error.message }),
    );
    return () => {
      here = false;
    };
    // `ended` is another function each time.
  }, [wanted, login, loaded]);
  return {
    found: loaded ? answer.found : [],
    problem: loaded ? answer.problem : undefined,
    loading: !!login && !loaded,
    retry: () => setAnswer(undefined),
  };
}
