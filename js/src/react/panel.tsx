import { useEffect, useId, useRef, useState } from "react";
import { showCode } from "../../../web/lib/codes";
import type { Appearance, Theme } from "../../../web/lib/theme";
import { copyDraft, createDraft, editDraft } from "../core/draft";
import { themeLink, uploadLink } from "../core/link";
import { defaultServer } from "../core/online";
import {
  choose,
  exportThemes,
  insert,
  mainList,
  remove,
  type Settings,
} from "../core/settings";
import { AccountButton, count, SignInStep, useAccount } from "./account";
import { Browser, FilePicker, readFile, type Browsing } from "./browser";
import { cardOf, Cards, type Actions, type Card } from "./cards";
import { InlineEditor } from "./editor";
import { Add, Create } from "./icons";
import { Modes, Sliders } from "./main";
import { useSession, useStore, useThemeSpace } from "./provider";

export type AppearancePanelProps = {
  /** The System, Light and Dark tiles. */
  modes?: boolean;
  /** The theme cards. */
  themes?: boolean;
  /** Making, adding, changing and removing themes. */
  library?: boolean;
  /** Text size, contrast, roundness and the rest. */
  sliders?: boolean;
  /**
   * "Add a theme" in a window, and the editor in the corner over every page. Without it
   * both take the panel's place.
   */
  popup?: boolean;
  /**
   * Explore, codes and links from ThemeSpace, and uploading. The server is asked only when
   * someone uses one of them.
   */
  online?: boolean;
  /** Where codes and published themes come from. */
  server?: string;
  /**
   * How someone opens their private themes. On a website, a ThemeSpace `window` sends
   * just the one. Use `code` only in a desktop app: it signs the app in, and keeps a
   * token in its storage.
   */
  signIn?: "window" | "code";
  /**
   * What people see your app called when they approve its sign-in, and in their account's
   * list of signed-in apps.
   */
  appName?: string;
  /** Opens a page in the person's browser, where `window.open` doesn't. */
  openPage?: (address: string) => void;
  className?: string;
};

const openTab = (address: string) => void window.open(address, "_blank", "noopener");

/** A settings page for themes. It needs a `ThemeSpaceProvider` around it. */
export function AppearancePanel({
  modes = true,
  themes = true,
  library = true,
  sliders = true,
  popup = true,
  online = false,
  server = defaultServer,
  signIn = "window",
  appName,
  openPage = openTab,
  className = "",
}: AppearancePanelProps) {
  const { settings, setSettings } = useThemeSpace(),
    { catalog, get } = useStore(),
    session = useSession();
  const { message, say, editing } = session;
  const [browsing, setBrowsing] = useState<Browsing>();
  const reach = { online, server, signsIn: signIn === "code", openPage, appName };
  const account = useAccount(
    reach,
    () => close(),
    () => setBrowsing((at) => ({ tab: at?.tab ?? "all", importing: true })),
  );
  const heading = useId(),
    panel = useRef<HTMLDivElement>(null),
    file = useRef<HTMLInputElement>(null);
  const inside = !!editing && !editing.popup;
  // Without a window around it, what was focused is gone when the page changes.
  const page = inside ? "edit" : browsing && !popup ? "browse" : "main",
    shown = useRef(page);
  useEffect(() => {
    if (shown.current === page) return;
    shown.current = page;
    panel.current?.querySelector<HTMLElement>("[data-tsp-start]")?.focus();
  }, [page]);
  useEffect(() => () => say(undefined), [say]);

  function close() {
    setBrowsing(undefined);
    account.forget();
  }
  function browse(tab: Browsing["tab"]) {
    say(undefined);
    // Everything else is on the first page already.
    setBrowsing({ tab, importing: !online && !catalog.hasMore });
  }
  /** Changes something; what was said before is no longer news. */
  function update(next: Settings) {
    say(undefined);
    setSettings(next);
  }
  async function copy(text: string, said: string) {
    try {
      await navigator.clipboard.writeText(text);
      say({ text: said });
    } catch {
      say({ text: "Couldn't copy. Allow this page to use the clipboard.", problem: true });
    }
  }
  async function use({ found, ...card }: Card, only?: Appearance) {
    session.tryOut(undefined);
    if (!found) return update(choose(settings, card.theme, only));
    // A published one is kept here once someone uses it.
    await catalog.load().catch(() => {});
    const kept = insert(get(), card, catalog);
    update(choose(kept.settings, kept.theme, only));
  }
  function edit(draft: Parameters<typeof session.start>[0]) {
    setBrowsing(undefined);
    session.start(draft, popup);
  }
  const actions: Actions = {
    customize: (theme) => edit(copyDraft(theme)),
    edit: (theme) => edit(editDraft(theme)),
    copyCode({ theme, code }) {
      const shown = showCode(code!);
      void copy(shown, `Copied ${shown}, the code for ${theme.name}.`);
    },
    copyJson: (theme) =>
      void copy(JSON.stringify(theme, null, 2), `Copied ${theme.name} as JSON.`),
    remove(theme) {
      update(remove(settings, theme.id, catalog));
      say({ text: `Removed ${theme.name}.` });
    },
    ...(online && {
      copyLink: ({ theme, code }: Card) =>
        void copy(themeLink(server, code!), `Copied a link to ${theme.name}.`),
      upload(theme: Theme) {
        openPage(uploadLink(server, theme));
        say({ text: `Opened ${theme.name} on ThemeSpace. Save or publish it there.` });
      },
    }),
  };
  function saveAll() {
    const address = URL.createObjectURL(
      new Blob([exportThemes(settings)], { type: "application/json" }),
    );
    Object.assign(document.createElement("a"), { href: address, download: "themes.json" }).click();
    setTimeout(() => URL.revokeObjectURL(address), 60_000);
    say({ text: `Exported your ${count(settings.added)} to themes.json.` });
  }

  const said = <Said />;
  return (
    <div ref={panel} className={`tsp-root tsp-panel ${className}`.trim()}>
      {page === "main" && (
        <>
          {modes && <Modes settings={settings} onChange={update} />}
          {themes && (
            <section className="tsp-section" aria-labelledby={heading}>
              <div className="tsp-heading">
                <h3 id={heading}>Themes</h3>
                {library && (
                  <div className="tsp-row">
                    <button
                      type="button"
                      className="tsp-button"
                      onClick={() => edit(createDraft(settings))}
                    >
                      <Create />
                      Create theme
                    </button>
                    <button
                      type="button"
                      className="tsp-button"
                      data-tsp-start
                      onClick={() => browse("all")}
                    >
                      <Add />
                      Add theme
                    </button>
                    <AccountButton
                      account={account}
                      any={settings.added.length > 0}
                      onMine={() => {
                        say(undefined);
                        setBrowsing({ tab: "mine", importing: false });
                      }}
                      onExport={saveAll}
                      onImport={() => file.current!.click()}
                    />
                    <FilePicker
                      picker={file}
                      label="Import themes"
                      accept=".json,application/json"
                      onFile={(chosen) =>
                        void readFile(chosen).then(account.addAll, (error: Error) =>
                          say({ text: error.message, problem: true }),
                        )
                      }
                    />
                  </div>
                )}
              </div>
              {!browsing && !editing && said}
              {/* A menu closes when they go to their browser, so the code shows here. */}
              {library && !browsing && <SignInStep account={account} />}
              <Cards
                list={mainList(settings, catalog).map((theme) => cardOf(settings, theme, catalog))}
                actions={library ? actions : undefined}
                onUse={(card, only) => void use(card, only)}
              />
            </section>
          )}
          {sliders && <Sliders onChange={update} />}
        </>
      )}
      {browsing && !inside && (
        <Browser
          {...reach}
          popup={popup}
          account={account}
          message={said}
          at={browsing}
          actions={actions}
          onMove={(to) => {
            account.forget();
            setBrowsing({ ...browsing, ...to });
          }}
          onClose={() => {
            say(undefined);
            close();
          }}
          onUse={(card, only) => void use(card, only)}
        />
      )}
      {inside && <InlineEditor editing={editing} />}
    </div>
  );
}

/** What just happened, or why it didn't. */
export function Said() {
  const { message } = useSession();
  return (
    <p role="status" className={message?.problem ? "tsp-message tsp-problem" : "tsp-message"}>
      {message?.text}
    </p>
  );
}
