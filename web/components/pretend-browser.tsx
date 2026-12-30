"use client";
import { Lock, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import {
  approvedFor,
  pretendName,
  type SignInAsked,
} from "@/lib/pretend-sign-in";
import { DeviceSignIn } from "./device-sign-in";

/** The real approval page in a browser window over the sample app, with a made-up account. */
export function PretendBrowser({
  asked,
  onClose,
}: {
  asked: SignInAsked;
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
          themespace.app/device
        </span>
        <small>Demo</small>
        <button aria-label="Close the browser" onClick={onClose}>
          <X size={16} aria-hidden="true" />
        </button>
      </header>
      <div className="account-ui">
        <DeviceSignIn
          name={pretendName}
          given={asked.code}
          ask={asked.ask}
          onDecided={() => setDecided(true)}
        />
      </div>
    </section>
  );
}
