import type { ReactNode } from "react";
import { core } from "@/lib/frameworks";
import { Ask, More, Out } from "./app-setup";

/** What someone is making. Without it, every question fits. */
export type Making = { crate: boolean; online: boolean; inApp: boolean };

const js = `${core}/tree/main/js`,
  rust = `${core}/tree/main/rust`;

/** Every question about the panel. Each answer is here once, for all frameworks. */
const questions: {
  about: string;
  name: string;
  /** Left out where it doesn't fit. */
  fits?: (making: Making) => boolean;
  answer: ReactNode;
}[] = [
  {
    about: "The panel",
    name: "How do my pages get the colors?",
    fits: ({ crate }) => !crate,
    answer: (
      <p>
        Use the theme&apos;s CSS variables, such as{" "}
        <code>var(--background)</code> and <code>var(--primary)</code>. An app
        made with shadcn/ui already does.
      </p>
    ),
  },
  {
    about: "The panel",
    name: "Can I choose the themes?",
    answer: (
      <p>
        Yes. Offer your own, some of ours or all of them. See how for{" "}
        <Out href={`${js}#choosing-the-themes`}>web pages</Out>,{" "}
        <Out href={`${rust}/themespace-egui#readme`}>egui</Out> and{" "}
        <Out href={`${rust}/themespace-gpui#readme`}>GPUI</Out>.
      </p>
    ),
  },
  {
    about: "The panel",
    name: "Can I leave parts out?",
    answer: (
      <p>
        Yes, each has a switch: <code>modes</code> for light and dark,{" "}
        <code>themes</code> for the cards, <code>library</code> for adding and
        making themes, and <code>sliders</code> for text size and the rest.
      </p>
    ),
  },
  {
    about: "The panel",
    name: "What if I use another Rust UI?",
    fits: ({ crate }) => crate,
    answer: (
      <p>
        Use the <Out href={`${rust}/themespace#readme`}>themespace crate</Out>{" "}
        with a menu of your own. It has the themes and their colors.
      </p>
    ),
  },
  {
    about: "Offline and online",
    name: "Does it need the internet?",
    answer: (
      <p>
        No. Offline, it never contacts ThemeSpace. Online, it does only when
        someone opens something from ThemeSpace, and the rest works without it.
      </p>
    ),
  },
  {
    about: "Offline and online",
    name: "How do people bring in a theme?",
    answer: <p>As a file or pasted JSON. Online, with a code or link too.</p>,
  },
  {
    about: "Offline and online",
    name: "How do people sign in?",
    fits: ({ online }) => online,
    answer: (
      <>
        <p>
          With a code they approve on ThemeSpace. Your app can then read their
          saved themes, fonts and name, and change nothing. In a desktop app,
          put your app&apos;s name where the steps say Notebook.
        </p>
        <p>
          On a website, the sign-in stays in the page&apos;s storage, where your
          other scripts can read it. In egui and GPUI, set{" "}
          <code>login_file</code> to <code>None</code> to leave signing in out.
        </p>
      </>
    ),
  },
  {
    about: "Offline and online",
    name: "What if I have a Content-Security-Policy?",
    fits: ({ crate, online }) => online && !crate,
    answer: (
      <p>
        Allow <code>https://themespace.app</code> in <code>connect-src</code>.{" "}
        <Out href={`${js}#going-online`}>Going online</Out>
      </p>
    ),
  },
  {
    about: "Desktop apps",
    name: "Does it work with the hub?",
    fits: ({ inApp }) => inApp,
    answer: (
      <>
        <p>
          On Linux, yes, and offline too. People&apos;s themes are in their
          other apps as well, and from the hub they can change your app&apos;s.
          It&apos;s on until they turn it off in the panel.
        </p>
        <p>
          To leave it out, skip that step in Electron or Tauri, or set{" "}
          <code>hub</code> to <code>None</code> in egui or GPUI.
        </p>
      </>
    ),
  },
  {
    about: "Desktop apps",
    name: "How does signing in open a browser?",
    fits: ({ crate, online, inApp }) => online && inApp && !crate,
    answer: (
      <p>
        In Tauri, with its own <code>openUrl</code>. In Electron, with a
        function of yours: Electron&apos;s steps here have one.
      </p>
    ),
  },
];

const Questions = ({ of }: { of: typeof questions }) =>
  of.map(({ name, answer }) => (
    <Ask key={name} name={name} group="faq">
      {answer}
    </Ask>
  ));

/** The questions that fit one framework, folded into one row. */
export function FrameworkFaq({
  making,
  onAll,
}: {
  making: Making;
  onAll: () => void;
}) {
  return (
    <Ask name="FAQ">
      <More>
        <Questions of={questions.filter(({ fits }) => !fits || fits(making))} />
      </More>
      <button className="text-button" onClick={onAll}>
        All questions
      </button>
    </Ask>
  );
}

export function AllQuestions() {
  return [...new Set(questions.map(({ about }) => about))].map((about) => (
    <section key={about} className="dev-faq">
      <h2>{about}</h2>
      <More>
        <Questions of={questions.filter((one) => one.about === about)} />
      </More>
    </section>
  ));
}
