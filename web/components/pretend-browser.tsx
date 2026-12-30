"use client";
import { Lock, X } from "lucide-react";
import { pretendName, type SignInAsked } from "@/lib/pretend-sign-in";
import { DeviceSignIn } from "./device-sign-in";

/** The real page where someone signs an app in, in a browser window over the sample app, with a made-up account. */
export function PretendBrowser({
  asked,
  onClose,
}: {
  asked: SignInAsked;
  onClose: () => void;
}) {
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
        <DeviceSignIn name={pretendName} given={asked.code} ask={asked.ask} />
      </div>
    </section>
  );
}
