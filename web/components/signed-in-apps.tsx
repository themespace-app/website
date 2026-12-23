"use client";

import { useEffect, useRef, useState } from "react";
import { Button } from "@/components/auth-ui/button";
import type { SignedInApp } from "@/lib/auth";

const DAY = 24 * 60 * 60 * 1000;
const date = (time: number) =>
  new Date(time).toLocaleDateString(undefined, {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
/** "today", "yesterday", or the date, in this browser's time zone. */
function day(time: number) {
  const start = new Date().setHours(0, 0, 0, 0);
  if (time >= start) return "today";
  return time >= start - DAY ? "yesterday" : date(time);
}

/** Every app and terminal that can read this account's themes. */
export function SignedInApps() {
  const [apps, setApps] = useState<SignedInApp[]>(),
    [busy, setBusy] = useState(""),
    [error, setError] = useState("");
  const heading = useRef<HTMLHeadingElement>(null);

  useEffect(() => {
    void fetch("/api/apps")
      .then(async (response) => {
        if (!response.ok) throw new Error();
        setApps(((await response.json()) as { apps: SignedInApp[] }).apps);
      })
      .catch(() => setError("Couldn't load your apps. Reload to try again."));
  }, []);

  async function signOut({ id, name }: SignedInApp) {
    setBusy(id);
    setError("");
    try {
      const response = await fetch("/api/apps/" + encodeURIComponent(id), {
        method: "DELETE",
      });
      if (!response.ok) throw new Error();
      setApps((all) => all?.filter((app) => app.id !== id));
      // Its button is gone, so the keyboard needs somewhere to be.
      heading.current?.focus();
    } catch {
      setError(`Couldn't sign out ${name}. Try again.`);
    }
    setBusy("");
  }

  return (
    <section className="panel account-card account-apps">
      <h2 ref={heading} tabIndex={-1}>
        Signed-in apps
      </h2>
      <p>
        Apps you sign in to can read your saved themes, fonts and name, but only
        the ThemeSpace hub can add and change themes. They&apos;re signed out
        after 90 days without use.
      </p>
      {error && (
        <p className="account-feedback error" role="alert">
          {error}
        </p>
      )}
      {apps?.length === 0 && (
        <p className="account-apps-none">No apps are signed in.</p>
      )}
      {!!apps?.length && (
        <ul>
          {apps.map((app) => (
            <li key={app.id}>
              <div>
                <strong>{app.name}</strong>
                <span>
                  <span>Last used {day(app.usedAt)} ·</span>{" "}
                  <span>Signed in {day(app.signedInAt)}</span>
                </span>
              </div>
              <Button
                variant="outline"
                onClick={() => signOut(app)}
                disabled={busy === app.id}
                aria-label={`Sign out ${app.name}`}
              >
                Sign out
              </Button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
