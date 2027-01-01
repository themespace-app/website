"use client";

import type { ReactNode } from "react";
import { GUEST_DRAFT_KEY } from "@/lib/preferences";
import { AccountProvider } from "./account-provider";
import { SiteFooter } from "./site-footer";
import { SiteHeader } from "./site-header";

/** Takes the draft along to sign in, as the app's own pages do. */
function keepDraft() {
  try {
    const draft =
      sessionStorage.getItem(GUEST_DRAFT_KEY) ??
      localStorage.getItem(GUEST_DRAFT_KEY);
    if (draft) {
      sessionStorage.setItem(GUEST_DRAFT_KEY, draft);
      sessionStorage.setItem("themespace:continue-guest", "1");
    }
  } catch {}
  return true;
}

/** A page with only words on it, like Credits: the same bars as everywhere. */
export function SitePage({ children }: { children: ReactNode }) {
  return (
    <AccountProvider
      beforeSignIn={keepDraft}
      // Nothing is edited here, so there is nothing to save first.
      beforeSignOut={async () => {}}
      onSessionTransition={() => {}}
    >
      <div className="site-shell">
        <SiteHeader />
        <main className="main-shell">
          <article className="prose">{children}</article>
        </main>
        <SiteFooter />
      </div>
    </AccountProvider>
  );
}
