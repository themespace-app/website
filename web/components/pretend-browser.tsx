"use client";
import { Lock, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import {
  approvedFor,
  pretendName,
  type SignInAsked,
  type SendAsked,
} from "@/lib/pretend-sign-in";
import { DeviceSignIn } from "./device-sign-in";
import { HandOver } from "./hand-over";
import { SendAccount } from "./send-account";

/** The sample website, as its address bar says. */
const site = "http://localhost:3000";

/** The real page where someone signs an app in, or sends a website their themes, in a browser window over the sample app, with a made-up account. */
export function PretendBrowser({
  asked,
  onClose,
}: {
  asked: SignInAsked | SendAsked;
  onClose: () => void;
}) {
  const sends = "themes" in asked,
    [decided, setDecided] = useState(false),
    close = useRef(onClose);
  useEffect(() => {
    close.current = onClose;
  });
  // Long enough to read that it worked, then back to the app.
  useEffect(() => {
    if (!decided) return;
    const wait = setTimeout(() => close.current(), approvedFor);
    return () => clearTimeout(wait);
  }, [decided]);
  return (
    <section className="dev-browser" aria-label="Their browser, a demo">
      <header>
        <span>
          <Lock size={12} aria-hidden="true" />
          themespace.app/{sends ? "open" : "device"}
        </span>
        <small>Demo</small>
        <button
          aria-label="Close the browser"
          onClick={() => (sends ? asked.decide(false) : onClose())}
        >
          <X size={16} aria-hidden="true" />
        </button>
      </header>
      <div className="account-ui">
        {sends && asked.code ? (
          <HandOver
            name={pretendName}
            code={asked.code}
            site={site}
            theme={asked.themes[0]?.theme ?? null}
            problem=""
            onDecided={asked.decide}
          />
        ) : sends ? (
          <SendAccount
            name={pretendName}
            site={site}
            themes={asked.themes}
            onDecided={asked.decide}
          />
        ) : (
          <DeviceSignIn
            name={pretendName}
            given={asked.code}
            ask={asked.ask}
            onDecided={() => setDecided(true)}
          />
        )}
      </div>
    </section>
  );
}
