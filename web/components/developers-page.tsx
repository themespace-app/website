"use client";
import { ArrowLeft } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import {
  core,
  findFramework,
  frameworks,
  groups,
  newLines,
  packages,
  stepsFor,
  type Framework,
  type Mode,
} from "@/lib/frameworks";
import { signInAsked, type SignInAsked } from "@/lib/pretend-sign-in";
import type { View } from "@/lib/views";
import { AppLogo } from "./app-logo";
import { Fact, Facts, Out } from "./app-setup";
import { CopyCode } from "./copy-code";
import { questions } from "./developers-faq";
import { FaqButton, Questions } from "./faq";
import { PretendBrowser } from "./pretend-browser";

/** The ones drawn by their own library, not by a web page. */
const native = ["egui", "gpui"] as const;

type Props = {
  /** The framework in the address, "faq" for the questions, or none for the list. */
  selected?: string;
  onSelect: (id?: string) => void;
  go: (view: View) => void;
};
/** The list, the questions or one framework's steps, beside the panel, which stays as it is. */
export function DevelopersPage(props: Props) {
  const framework = findFramework(props.selected),
    faq = props.selected === "faq",
    [group, setGroup] = useState("All"),
    // Kept while someone looks from framework to framework.
    [online, setOnline] = useState(false),
    [desktop, setDesktop] = useState(false),
    [asked, setAsked] = useState<SignInAsked>(),
    // Where the questions go back to.
    [from, setFrom] = useState(framework);
  if (!faq && from !== framework) setFrom(framework);
  const inApp =
      !!framework && (!!framework.native || (desktop && !!framework.desktop)),
    mode: Mode = !online
      ? "offline"
      : inApp && !framework.native
        ? "desktop"
        : "online";
  const own = native.find((id) => id === framework?.id);
  // A sign-in belongs to the panel that asked for it.
  const shown = own ? `${own} ${online}` : "web",
    [last, setLast] = useState(shown);
  if (last !== shown) {
    setLast(shown);
    setAsked(undefined);
  }
  // On a phone the whole page scrolls: steps start at the top, and the list is where it was.
  const box = useRef<HTMLDivElement>(null),
    top = useRef(0),
    listed = !framework && !faq;
  useLayoutEffect(() => {
    box.current!.scrollTop = listed ? top.current : 0;
  }, [listed]);
  const panel = useRef<HTMLElement>(null);
  useEffect(() => {
    const frame = panel.current!;
    const show = (event: Event) =>
      setAsked((event as CustomEvent<typeof asked>).detail);
    frame.addEventListener(signInAsked, show);
    return () => frame.removeEventListener(signInAsked, show);
  }, []);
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
          onOnline={setOnline}
          onInApp={setDesktop}
          onBack={() => props.onSelect()}
          onFaq={() => props.onSelect("faq")}
        />
      ) : faq ? (
        <Faq {...props} from={from} />
      ) : (
        <List {...props} group={group} onGroup={setGroup} />
      )}
      <div className="app-show">
        <figure className="dev-window" ref={panel}>
          {/* A site is in a browser, and an app in a window of its own. */}
          <figcaption data-app={inApp}>
            <AppLogo id={framework?.id ?? "websites"} />
            {inApp ? `Your ${framework!.name} app` : "localhost:3000/settings"}
          </figcaption>
          {/* Kept while another panel is shown, so what someone picked in it stays. */}
          <iframe
            src="/panel"
            data-online={online && !!framework}
            title="The theme picker in a sample app, working"
            hidden={!!own}
          />
          {own && (
            <iframe
              key={shown}
              src={`/panel?native=${own}${online ? "&online" : ""}`}
              title={`The theme picker in a sample ${framework!.name} app, working`}
            />
          )}
        </figure>
        {asked && (
          <PretendBrowser asked={asked} onClose={() => setAsked(undefined)} />
        )}
      </div>
    </div>
  );
}

/** The foot of the pages that aren't about one framework. */
const Links = ({ go }: { go: Props["go"] }) => (
  <p className="dev-links app-foot">
    <button className="text-button" onClick={() => go("components")}>
      Components
    </button>
    <Out href={`${core}/blob/main/docs/theme-format.md`}>Theme format</Out>
    <Out href={core}>Source</Out>
    <span>
      Inspired by <Out href="https://github.com/pingdotgg/t3code">T3 Code</Out>
    </span>
  </p>
);

function List({
  onSelect,
  go,
  group,
  onGroup,
}: Props & { group: string; onGroup: (group: string) => void }) {
  return (
    <section className="app-setup" aria-label="Frameworks">
      <header className="dev-head">
        <div>
          <h1>A theme picker for your app</h1>
          <p>Put it in your settings page. The themes come with it.</p>
        </div>
        <FaqButton onFaq={() => onSelect("faq")} />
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
      <Links go={go} />
    </section>
  );
}

const Back = ({
  to = "All frameworks",
  onBack,
}: {
  to?: string;
  onBack: () => void;
}) => (
  <button className="app-back" onClick={onBack}>
    <ArrowLeft size={14} aria-hidden="true" />
    {to}
  </button>
);

function Faq({
  from,
  onSelect,
  go,
}: Props & {
  /** The framework someone came from. */
  from?: Framework;
}) {
  return (
    <section className="app-setup" aria-label="FAQ">
      <Back to={from?.name} onBack={() => onSelect(from?.id)} />
      <h1>FAQ</h1>
      <Questions
        questions={[
          ...(from?.note
            ? [
                {
                  about: from.name,
                  name: "What should I know first?",
                  answer: <p>{from.note}</p>,
                },
              ]
            : []),
          ...questions,
        ]}
        first={from?.note && from.name}
      />
      <Links go={go} />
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
  onFaq,
}: {
  framework: Framework;
  mode: Mode;
  /** Whether it's for a desktop app, not a website. */
  inApp: boolean;
  onOnline: (online: boolean) => void;
  onInApp: (inApp: boolean) => void;
  onBack: () => void;
  onFaq: () => void;
}) {
  const { id, name, works, app, native } = framework;
  const kit = packages[framework.package],
    crate = !kit.get,
    readme = `${core}/tree/main/${kit.folder}#readme`;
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
      <div className="app-top">
        <Back onBack={onBack} />
        <FaqButton onFaq={onFaq} />
      </div>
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
