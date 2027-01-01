"use client";
import { getTarget } from "@core/targets";
import { github, hubReleased, websites, type App } from "@/lib/apps";
import type { View } from "@/lib/views";
import { BackLink } from "./back-link";
import { Out } from "./app-setup";
import { Questions, type Question } from "./faq";

const sites = "Websites";
/** What's good to know about one app. */
const notes = ({ name, plugin, file }: App): Question[] =>
  [
    ["the plugin", plugin?.note],
    ["the theme file", file && getTarget(file).limitation],
  ].flatMap(([what, note]) =>
    note
      ? [
          {
            about: name,
            name: `What should I know about ${what}?`,
            answer: <p>{note}</p>,
          },
        ]
      : [],
  );

const shared = (go: (view: View) => void): Question[] => [
  {
    about: "Adding a theme",
    name: "Which way should I pick?",
    answer: (
      <p>
        The hub, if you can: it changes all your apps from one place. A plugin
        changes themes inside one app. A theme file adds one theme by hand.
      </p>
    ),
  },
  {
    about: "Adding a theme",
    name: "Why isn\u2019t my theme in the plugin?",
    answer: (
      <p>
        Plugins come with ThemeSpace&rsquo;s own themes, and work offline. In
        Neovim, press <kbd>s</kbd> to search for any other online, or to type a
        theme&rsquo;s code. In other apps, use the hub or a theme file.
      </p>
    ),
  },
  {
    about: "The hub",
    name: "How does syncing work?",
    answer: (
      <p>
        Drop one app on another in the hub to make a group. Pick its light and
        dark theme, and every app in it changes.{" "}
        <button className="text-button" onClick={() => go("hub")}>
          Try it
        </button>
      </p>
    ),
  },
  {
    about: "The hub",
    name: "Can I undo it?",
    answer: (
      <p>Yes, every change. Your settings files come back as they were.</p>
    ),
  },
  {
    about: "The hub",
    name: "What does it run on?",
    answer: (
      <p>
        {hubReleased ? "Linux, macOS and Windows" : "Linux, for now"}. Its code
        is on <Out href={`${github}hub`}>GitHub</Out>.
      </p>
    ),
  },
  {
    about: sites,
    name: "Can I install the extension from a file?",
    answer: (
      <>
        <p>
          <a
            href="/downloads/themespace-companion-chrome.zip"
            download="themespace-companion-chrome.zip"
          >
            Chromium ZIP
          </a>
          : unzip it, open <code>chrome://extensions</code>, turn on Developer
          mode and choose Load unpacked.
        </p>
        <p>
          <a
            href="/downloads/themespace-companion-firefox.zip"
            download="themespace-companion-firefox.zip"
          >
            Firefox ZIP
          </a>
          : unzip it, open <code>about:debugging#/runtime/this-firefox</code>,
          choose Load Temporary Add-on and pick <code>manifest.json</code>. Then
          press Enable ThemeSpace sync in the popup.
        </p>
      </>
    ),
  },
];

/** The questions about getting a theme into apps, those about `from` first. */
export function AppsFaq({
  from,
  back,
  onBack,
  go,
}: {
  /** The apps someone was at, or the websites. */
  from: App[] | typeof websites;
  back: string;
  onBack: () => void;
  go: (view: View) => void;
}) {
  const own = from === websites ? [] : from.flatMap(notes);
  return (
    <section className="app-setup" aria-label="FAQ">
      <BackLink to={back} onClick={onBack} />
      <h1>FAQ</h1>
      <Questions
        questions={[...own, ...shared(go)]}
        first={from === websites ? sites : own[0]?.about}
      />
    </section>
  );
}
