import type { Metadata } from "next";
import Link from "next/link";
import { SendAccount, type SentTheme } from "@/components/send-account";
import { askingSite } from "@/lib/asking-site";
import { getAccountUser } from "@/lib/auth";
import { libraryOf } from "@/lib/library";

export const dynamic = "force-dynamic";
export const metadata: Metadata = {
  title: "Use your themes on a website — ThemeSpace",
  robots: { index: false, follow: false },
  referrer: "no-referrer",
};

/** Where someone sends a website a copy of their name and saved themes. */
export default async function Page({
  searchParams,
}: {
  searchParams: Promise<{ to?: string | string[] }>;
}) {
  const site = askingSite((await searchParams).to),
    user = await getAccountUser();
  const themes: SentTheme[] =
    site && user
      ? (await libraryOf(user.id)).flatMap((saved) =>
          "sharing" in saved && saved.sharing
            ? [
                {
                  theme: saved.item as SentTheme["theme"],
                  code: saved.sharing.code,
                  access: saved.sharing.access,
                },
              ]
            : [],
        )
      : [];
  return (
    <div className="site-shell">
      <header className="site-header">
        <Link className="brand" href="/">
          <span className="brand-mark" />
          themespace
        </Link>
      </header>
      <main className="main-shell device-page account-ui">
        <SendAccount
          name={user?.displayName ?? null}
          site={site}
          themes={themes}
        />
      </main>
    </div>
  );
}
