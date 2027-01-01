"use client";

import Link from "next/link";
import type { MouseEvent } from "react";
import { navigation, viewPath, type View } from "@/lib/views";
import { AccountButton } from "./account-button";
import { ModeButton } from "./mode-button";

/** The bar on top of every page. It needs an AccountProvider around it. */
export function SiteHeader({
  view,
  onGo,
  ready = true,
}: {
  /** The page it's on, when it's one of the app's. */
  view?: View;
  /** Goes there without loading the page again. */
  onGo?: (view: View) => void;
  /** The account menu waits for it. */
  ready?: boolean;
}) {
  const to = (next: View) => (event: MouseEvent) => {
    if (!onGo || event.metaKey || event.ctrlKey) return;
    event.preventDefault();
    onGo(next);
  };
  return (
    <header className="site-header">
      <Link className="brand" href="/" prefetch={false} onClick={to("home")}>
        <span className="brand-mark" />
        themespace
      </Link>
      <nav aria-label="Main navigation">
        {navigation.map(({ view: item, label, also }) => (
          <Link
            key={item}
            href={viewPath(item)}
            prefetch={false}
            aria-current={
              view === item
                ? "page"
                : view && also?.includes(view)
                  ? "true"
                  : undefined
            }
            onClick={to(item)}
          >
            {label}
          </Link>
        ))}
      </nav>
      <div className="header-right">
        <ModeButton />
        <AccountButton ready={ready} />
      </div>
    </header>
  );
}
