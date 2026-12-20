/** A made-up notes app's settings, with the panel as one of the pages. */
import { useState } from "react";
import { createRoot } from "react-dom/client";
import { AppearancePanel, ThemeSpaceProvider } from "@themespace/react";

// ?server= tries another ThemeSpace, such as one running on this computer.
const server = new URLSearchParams(location.search).get("server") ?? undefined;
// ?signIn=code is how it works in a desktop app.
const signIn = new URLSearchParams(location.search).get("signIn") === "code" ? "code" : "window";

const pages = {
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

function Settings() {
  const [page, setPage] = useState<keyof typeof pages>("Appearance");
  return (
    <div className="app">
      <nav aria-label="Settings">
        <h1>Settings</h1>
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
        {page === "Appearance" && <AppearancePanel server={server} signIn={signIn} />}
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
    <Settings />
  </ThemeSpaceProvider>,
);
