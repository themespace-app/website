"use client";
import { Lock, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import {
  approvedFor,
  pretendName,
  type SignInAsked,
  type ThemeAsked,
} from "@/lib/pretend-sign-in";
import { DeviceSignIn } from "./device-sign-in";
import { HandOver } from "./hand-over";

/** The real page where someone signs an app in, or sends a website one theme, in a browser window over the sample app, with a made-up account. */
export function PretendBrowser({
  asked,
  onClose,
}: {
  asked: SignInAsked | ThemeAsked;
  onClose: () => void;
}) {
  const [decided, setDecided] = useState(false),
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
          themespace.app/{"theme" in asked ? "open" : "device"}
        </span>
        <small>Demo</small>
        <button aria-label="Close the browser" onClick={onClose}>
          <X size={16} aria-hidden="true" />
        </button>
      </header>
      <div className="account-ui">
        {"theme" in asked ? (
          <HandOver
            name={pretendName}
            code={asked.code}
            site="http://localhost:3000"
            theme={asked.theme}
            problem=""
            onDecided={(send) => {
              if (send) asked.give();
              onClose();
            }}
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
