"use client";
import { ArrowLeft } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { projects } from "@/lib/apps";
import {
  core,
  findFramework,
  frameworks,
  newLines,
  packages,
  stepsFor,
  type Framework,
  type Mode,
} from "@/lib/frameworks";
import {
  signInAsked,
  type SignInAsked,
  type SendAsked,
} from "@/lib/pretend-sign-in";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { Ask, Fact, Facts, More, Out } from "./app-setup";
import { CopyCode } from "./copy-code";
import { PretendBrowser } from "./pretend-browser";

const groups = [...new Set(frameworks.map(({ group }) => group))];
/** The ones drawn by their own library, not by a web page. */
const native = ["egui", "gpui"] as const;

type Props = {
  /** The framework in the address, or none for the list. */
  selected?: string;
  onSelect: (id?: string) => void;
  go: (view: View) => void;
  ready: boolean;
  /** Gets the Studio's theme for one kind of project. */
  onGet: (target: string) => void;
};
/** The list or one framework's steps, beside the panel, which stays as it is. */
export function DevelopersPage(props: Props) {
  const framework = findFramework(props.selected),
    [group, setGroup] = useState("All"),
    // Kept while someone looks from framework to framework.
    [online, setOnline] = useState(false),
    [desktop, setDesktop] = useState(false),
    /** How often a mode was picked beside the live panel, which then shows what it adds. */
    [picked, setPicked] = useState(0),
    [asked, setAsked] = useState<SignInAsked | SendAsked>();
  // Another framework shows the same mode, but doesn't open what it adds again.
  const [last, setLast] = useState(framework);
  if (last !== framework) {
    setLast(framework);
    setPicked(0);
  }
  const inApp =
      !!framework && (!!framework.native || (desktop && !!framework.desktop)),
    mode: Mode = !online
      ? "offline"
      : inApp && !framework.native
        ? "desktop"
        : "online";
  const picture = native.find((id) => id === framework?.id);
  // On a phone the whole page scrolls: steps start at the top, and the list is where it was.
  const box = useRef<HTMLDivElement>(null),
    top = useRef(0),
    listed = !framework;
  useLayoutEffect(() => {
    box.current!.scrollTop = listed ? top.current : 0;
  }, [listed]);
  const panel = useRef<HTMLIFrameElement>(null);
  useEffect(() => {
    const frame = panel.current!;
    const show = (event: Event) =>
      setAsked((event as CustomEvent<typeof asked>).detail);
    frame.addEventListener(signInAsked, show);
    return () => frame.removeEventListener(signInAsked, show);
  }, []);
  const shown =
    !framework || !online ? "offline" : inApp ? "desktop" : "online";
  function pick(choose: () => void) {
    choose();
    if (!picture) setPicked(picked + 1);
  }
  return (
    <div
      className="theme-page app-page dev-page"
      ref={box}
      onScroll={(e) => {
        if (listed) top.current = e.currentTarget.scrollTop;
      }}
    >
      {framework ? (
        <Steps
          key={framework.id}
          framework={framework}
          mode={mode}
          inApp={inApp}
          onOnline={(online) => pick(() => setOnline(online))}
          onInApp={(inApp) => pick(() => setDesktop(inApp))}
          onBack={() => props.onSelect()}
        />
      ) : (
        <List {...props} group={group} onGroup={setGroup} />
      )}
      <div className="app-show">
        <figure className="dev-window">
          {/* A site is in a browser, and an app in a window of its own. */}
          <figcaption data-app={inApp}>
            <AppLogo id={framework?.id ?? "websites"} />
            {inApp ? `Your ${framework!.name} app` : "localhost:3000/settings"}
          </figcaption>
          {/* Kept while a picture is shown, so what someone picked in it stays. */}
          <iframe
            ref={panel}
            src="/panel"
            data-mode={`${shown} ${framework ? picked : 0}`}
            title="The theme picker in a sample app, working"
            hidden={!!picture}
          />
          {picture && (
            <div className="dev-picture">
              {(["light", "dark"] as const).map((side) => (
                // eslint-disable-next-line @next/next/no-img-element
                <img
                  key={side}
                  data-mode={side}
                  src={`/shots/${picture}-${online ? "online-" : ""}${side}.webp`}
                  alt={`The theme picker in ${framework!.name}, with a choice of light, dark and system, a grid of themes${online ? " and a code to sign in with" : ""}`}
                />
              ))}
            </div>
          )}
        </figure>
        {asked && !picture && (
          <PretendBrowser asked={asked} onClose={() => setAsked(undefined)} />
        )}
      </div>
    </div>
  );
}

function List({
  onSelect,
  go,
  ready,
  onGet,
  group,
  onGroup,
}: Props & { group: string; onGroup: (group: string) => void }) {
  return (
    <section className="app-setup" aria-label="Frameworks">
      <header className="dev-head">
        <h1>A theme picker for your app</h1>
        <p>Put it in your settings page. The themes come with it.</p>
      </header>
      <div
        className="explore-tabs"
        role="group"
        aria-label="Kinds of frameworks"
      >
        {["All", ...groups].map((name) => (
          <button
            key={name}
            aria-pressed={group === name}
            onClick={() => onGroup(name)}
          >
            {name}
          </button>
        ))}
      </div>
      <div className="dev-grid">
        {frameworks
          .filter((one) => group === "All" || one.group === group)
          .map(({ id, name }) => (
            <button key={id} onClick={() => onSelect(id)}>
              <AppLogo id={id} />
              {name}
            </button>
          ))}
      </div>
      <div className="dev-more">
        <h2>Just one theme, as code</h2>
        <p>Download your Studio theme for a web project.</p>
        <div className="dev-grid">
          {projects.map(({ id, name }) => (
            <button key={id} disabled={!ready} onClick={() => onGet(id)}>
              <AppLogo id={id} />
              {name}
            </button>
          ))}
        </div>
        <p className="dev-links">
          <button className="text-button" onClick={() => go("components")}>
            Components
          </button>
          <Out href={`${core}/blob/main/docs/theme-format.md`}>
            Theme format
          </Out>
          <Out href={core}>Source</Out>
          <span>
            Inspired by{" "}
            <Out href="https://github.com/pingdotgg/t3code">T3 Code</Out>
          </span>
        </p>
      </div>
    </section>
  );
}

/** "Add to" a file, or the words for a place that has no name of its own. */
const Place = ({ to, path }: { to: string; path: string }) =>
  path.includes(" ") ? (
    path[0].toUpperCase() + path.slice(1)
  ) : (
    <>
      {to} <code>{path}</code>
    </>
  );

/** One of two. */
function Choice({
  label,
  options,
  second,
  onChange,
}: {
  label: string;
  options: [string, string];
  second: boolean;
  onChange: (second: boolean) => void;
}) {
  return (
    <div className="choice" role="group" aria-label={label}>
      {options.map((option, i) => (
        <button
          key={option}
          aria-pressed={second === !!i}
          onClick={() => onChange(!!i)}
        >
          {option}
        </button>
      ))}
    </div>
  );
}

function Steps({
  framework,
  mode,
  inApp,
  onOnline,
  onInApp,
  onBack,
}: {
  framework: Framework;
  mode: Mode;
  /** Whether it's for a desktop app, not a website. */
  inApp: boolean;
  onOnline: (online: boolean) => void;
  onInApp: (inApp: boolean) => void;
  onBack: () => void;
}) {
  const { id, name, works, app, note, native } = framework;
  const kit = packages[framework.package],
    crate = !kit.get,
    readme = `${core}/tree/main/${kit.folder}#readme`,
    guide = crate
      ? `${core}/tree/main/${kit.folder}#offline-and-online`
      : `${core}/tree/main/js#going-online`;
  const { add, setup, page } = stepsFor(framework, mode),
    offline = stepsFor(framework, "offline"),
    online = mode !== "offline",
    signsIn = online && inApp;
  /** What this mode changes in a step. */
  const marked = (code: string, path?: string) =>
    mode === "offline"
      ? undefined
      : newLines(
          code,
          path === undefined
            ? offline.add
            : [...offline.setup, offline.page].find((f) => f.path === path)
                ?.code,
        );
  return (
    <section className="app-setup" aria-label={`Add it to ${name}`}>
      <button className="app-back" onClick={onBack}>
        <ArrowLeft size={14} aria-hidden="true" />
        All frameworks
      </button>
      <header>
        <AppLogo id={id} />
        <div>
          <h1>{name}</h1>
          <p>Tested with {works}</p>
        </div>
      </header>
      <div className="dev-modes">
        {framework.desktop && !native && (
          <Choice
            label="What you're making"
            options={["Website", "Desktop app"]}
            second={inApp}
            onChange={onInApp}
          />
        )}
        <Choice
          label="Whether it uses ThemeSpace"
          options={["Offline", "Online"]}
          second={online}
          onChange={onOnline}
        />
        <p>
          {online ? (
            <>
              Also themes from ThemeSpace, with sign-in. Adds the{" "}
              <mark>marked lines</mark>
              {signsIn && !native && ", for Tauri"}.
            </>
          ) : (
            "The themes that come with the panel, and files or pasted JSON."
          )}
        </p>
      </div>
      <ol className="app-steps">
        {!crate && (
          <li>
            <p>
              Build the package <small>It isn&apos;t on npm yet</small>
            </p>
            <CopyCode code={kit.get} label="the commands that build it" />
          </li>
        )}
        <li>
          <p>
            {crate ? (
              <>
                Add to <code>Cargo.toml</code>
              </>
            ) : (
              "Run in your project"
            )}
          </p>
          <CopyCode
            code={add}
            label={`how to add ${kit.name}`}
            marked={marked(add)}
          />
        </li>
        {setup.map(({ path, code, run }) => (
          <li key={path}>
            <p>
              <Place to="Add to" path={path} />
            </p>
            <CopyCode
              code={code}
              label={run ? `the command to run` : `the code for ${path}`}
              marked={marked(code, path)}
            />
          </li>
        ))}
        <li>
          <p>
            <Place to="Show it in" path={page.path} />
          </p>
          <CopyCode
            code={page.code}
            label={`the code for ${page.path}`}
            marked={marked(page.code, page.path)}
          />
        </li>
      </ol>
      <More>
        {note && <Ask name="Good to know">{note}</Ask>}
        {crate ? (
          <Ask name="What if I use another Rust UI?">
            <p>
              Use the{" "}
              <Out href={`${core}/tree/main/rust/themespace#readme`}>
                themespace crate
              </Out>{" "}
              with a menu of your own. It has the themes and their colors.
            </p>
          </Ask>
        ) : (
          <Ask name="How do my pages get the colors?">
            <p>
              Use the theme&apos;s CSS variables, such as{" "}
              <code>var(--background)</code> and <code>var(--primary)</code>. An
              app made with shadcn/ui already does.
            </p>
          </Ask>
        )}
        <Ask name="Can I choose the themes?">
          <p>
            Yes. Offer your own, some of ours or all of them.{" "}
            <Out
              href={crate ? readme : `${core}/tree/main/js#choosing-the-themes`}
            >
              Choosing the themes
            </Out>
          </p>
        </Ask>
        <Ask name="Can I leave parts out?">
          <p>
            Yes, each has a switch: <code>modes</code> for light and dark,{" "}
            <code>themes</code> for the cards, <code>library</code> for adding
            and making themes, and <code>sliders</code> for text size and the
            rest.
          </p>
        </Ask>
        {inApp && (
          <Ask name="Does it work with the hub?">
            {crate
              ? "On Linux, yes, and offline too. People turn it on under Other apps in the panel. Then your app can share themes with their other apps and change along with a group. To leave it out, set hub to None."
              : "Not yet. The egui and GPUI panels do."}
          </Ask>
        )}
        {signsIn && (
          <Ask name="How do people sign in?">
            <p>
              With a code they approve in their browser. Your app can then read
              their saved themes, fonts and name, and change nothing. Put your
              app&apos;s name where it says Notebook.
              {crate && " To leave signing in out, set login_file to None."}
            </p>
          </Ask>
        )}
        {mode === "desktop" && (
          <Ask name="What about Electron?">
            openUrl is Tauri&apos;s. In Electron, use a function of your own
            that opens their browser: Electron&apos;s steps here have one.
          </Ask>
        )}
        {mode === "online" && !signsIn && (
          <Ask name="How do people sign in?">
            <p>
              With the account button. ThemeSpace opens in its own window, and
              sends your site a copy of their name and saved themes. Your site
              gets no key to their account, so the copy only changes when they
              update it.
            </p>
          </Ask>
        )}
        {mode === "offline" ? (
          <Ask name="Does it need the internet?">
            No. It never contacts ThemeSpace. People bring in a theme as a file
            or pasted JSON, and online with a code or link too.
          </Ask>
        ) : (
          <Ask name="When does it go online?">
            <p>
              Only when someone opens something from ThemeSpace. The rest works
              without it.
              {!crate && (
                <>
                  {" "}
                  If you have a Content-Security-Policy, allow{" "}
                  <code>https://themespace.app</code> in connect-src.
                </>
              )}{" "}
              <Out href={guide}>Going online</Out>
            </p>
          </Ask>
        )}
      </More>
      <Facts>
        <Fact name="Package">
          <Out href={readme}>{kit.name}</Out>
        </Fact>
        {app && (
          <Fact name="Example">
            <Out href={`${core}/tree/main/frameworks/apps/${app}`}>{app}</Out>
          </Fact>
        )}
      </Facts>
    </section>
  );
}
