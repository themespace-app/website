"use client";
import { ArrowLeft, Globe, Monitor, WifiOff } from "lucide-react";
import { useLayoutEffect, useRef, useState } from "react";
import { projects } from "@/lib/apps";
import {
  core,
  findFramework,
  frameworks,
  modesOf,
  newLines,
  packages,
  stepsFor,
  type Framework,
  type Mode,
} from "@/lib/frameworks";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { Ask, Fact, Facts, More, Out } from "./app-setup";
import { CopyCode } from "./copy-code";

const groups = [...new Set(frameworks.map(({ group }) => group))];
/** The ones drawn by their own library, not by a web page. */
const native = ["egui", "gpui"] as const;

const modes: Record<Mode, { label: string; says: string; Icon: typeof Globe }> =
  {
    offline: {
      label: "Offline",
      says: "Only the themes that come with it",
      Icon: WifiOff,
    },
    online: {
      label: "Online",
      says: "Also themes and codes from ThemeSpace",
      Icon: Globe,
    },
    desktop: {
      label: "Desktop app",
      says: "Online, with sign-in, inside Tauri",
      Icon: Monitor,
    },
  };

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
    [wanted, setMode] = useState<Mode>("offline");
  const mode =
    framework && !modesOf(framework).includes(wanted) ? "online" : wanted;
  const picture = native.find((id) => id === framework?.id);
  // On a phone the whole page scrolls: steps start at the top, and the list is where it was.
  const box = useRef<HTMLDivElement>(null),
    top = useRef(0),
    listed = !framework;
  useLayoutEffect(() => {
    box.current!.scrollTop = listed ? top.current : 0;
  }, [listed]);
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
          onMode={setMode}
          onBack={() => props.onSelect()}
        />
      ) : (
        <List {...props} group={group} onGroup={setGroup} />
      )}
      <div className="app-show">
        <figure className="dev-window">
          <figcaption>
            <AppLogo id={framework?.id ?? "websites"} />
            {framework ? `Your ${framework.name} app` : "Your app"}
          </figcaption>
          {/* Kept while a picture is shown, so what someone picked in it stays. */}
          <iframe
            src="/panel"
            data-online={!!framework && mode !== "offline"}
            title="The theme picker in a sample app, working"
            hidden={!!picture}
          />
          {picture && (
            <div className="dev-picture">
              {(["light", "dark"] as const).map((mode) => (
                // eslint-disable-next-line @next/next/no-img-element
                <img
                  key={mode}
                  data-mode={mode}
                  src={`/shots/${picture}-${mode}.webp`}
                  alt={`The theme picker in ${framework!.name}, with a choice of light, dark and system, and a grid of themes`}
                />
              ))}
            </div>
          )}
        </figure>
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

function Steps({
  framework,
  mode,
  onMode,
  onBack,
}: {
  framework: Framework;
  mode: Mode;
  onMode: (mode: Mode) => void;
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
    signsIn = mode === "desktop" || (mode === "online" && !!native);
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
      <div className="app-ways" role="group" aria-label="Ways to use it">
        {modesOf(framework).map((one) => {
          const { label, says, Icon } = modes[one];
          return (
            <button
              key={one}
              aria-pressed={mode === one}
              onClick={() => onMode(one)}
            >
              <Icon size={18} strokeWidth={1.6} aria-hidden="true" />
              <strong>{label}</strong>
              <small>
                {one === "online" && native
                  ? "Also themes and codes from ThemeSpace, with sign-in"
                  : says}
              </small>
              <i aria-hidden="true" />
            </button>
          );
        })}
      </div>
      {mode !== "offline" && (
        <p className="dev-key">
          <mark>Marked lines</mark> are what {modes[mode].label} changes
        </p>
      )}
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
          <Ask name="Do people sign in?">
            <p>
              Not to your site. To open a private theme, they sign in to
              ThemeSpace in its own window, which sends you just that theme.
            </p>
          </Ask>
        )}
        {mode === "offline" ? (
          <Ask name="Does it need the internet?">
            No. It never contacts ThemeSpace.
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
