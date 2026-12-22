/** A made-up notes app, with the panel as one of its pages. */
import { useState } from "react";
import { createRoot } from "react-dom/client";
import { AppearancePanel, ThemeSpaceProvider } from "@themespace/react";

const asked = new URLSearchParams(location.search);
const panel = {
  // ?online lets people look for themes on ThemeSpace.
  online: asked.has("online"),
  // ?server= tries another ThemeSpace, such as one running on this computer.
  server: asked.get("server") ?? undefined,
  // ?signIn=code is how it works in a desktop app.
  signIn: asked.get("signIn") === "code" ? ("code" as const) : ("window" as const),
  appName: "Notebook",
  // ?popup=no keeps everything on the page.
  popup: asked.get("popup") !== "no",
};

const pages = {
  Notes: [],
  General: [
    ["Open at login", "Start Notes with the computer."],
    ["Check spelling", "Underline mistakes as you type."],
    ["Early updates", "Get new versions before others."],
  ],
  Appearance: [],
  Notifications: [
    ["Reminders", "When a note is due."],
    ["Mentions", "When someone names you in a note."],
    ["Sounds", "Play one with each notification."],
  ],
  About: [],
};

/** Something of the app's own to see a theme on. */
function Notes() {
  return (
    <>
      <div className="bar">
        <input aria-label="Search notes" placeholder="Search notes" />
        <button className="main">New note</button>
      </div>
      {[
        ["Trip to the coast", "Trains leave at 9:12 and 10:40. Bring the good umbrella.", "Today"],
        ["Bread, third try", "Less water, longer rest. The crust was right this time.", "Yesterday"],
        ["Book club", "Chapters 4 to 9. Ask Ines about the ending of part one.", "Monday"],
      ].map(([title, text, when]) => (
        <article key={title}>
          <h3>{title}</h3>
          <p>{text}</p>
          <small>{when}</small>
        </article>
      ))}
      <p className="done">✓ Everything is saved</p>
    </>
  );
}

function App() {
  const [page, setPage] = useState<keyof typeof pages>("Appearance");
  return (
    <div className="app">
      <nav aria-label="Notebook">
        <h1>Notebook</h1>
        <div>
          {(Object.keys(pages) as (keyof typeof pages)[]).map((name) => (
            <button key={name} aria-current={name === page ? "page" : undefined} onClick={() => setPage(name)}>
              {name}
            </button>
          ))}
        </div>
      </nav>
      <main key={page}>
        <h2>{page}</h2>
        {page === "Appearance" && <AppearancePanel {...panel} />}
        {page === "Notes" && <Notes />}
        {page === "About" && <p>Notes 1.0, an example app. Only Appearance does something.</p>}
        {pages[page].map(([name, about]) => (
          <label key={name}>
            <span>
              {name}
              <small>{about}</small>
            </span>
            <input type="checkbox" role="switch" defaultChecked />
          </label>
        ))}
      </main>
    </div>
  );
}

createRoot(document.getElementById("app")!).render(
  <ThemeSpaceProvider>
    <App />
  </ThemeSpaceProvider>,
);
