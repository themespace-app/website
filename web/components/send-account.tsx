"use client";

import { useState } from "react";
import { Button } from "@/components/auth-ui/button";
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from "@/components/auth-ui/card";
import type { Access } from "@core/codes";
import type { Theme } from "@core/theme";

export type SentTheme = { theme: Theme; code: string; access: Access };

/** Asks whether the website that opened this window may have a copy of someone's themes. */
export function SendAccount({
  name,
  site,
  themes,
  onDecided,
}: {
  name: string | null;
  site: string | null;
  themes: SentTheme[];
  /** Who's told, when no window opened this one. */
  onDecided?: (send: boolean) => void;
}) {
  const [lost, setLost] = useState(false),
    host = site && new URL(site).host;

  function send() {
    if (onDecided) return onDecided(true);
    // Only a page at this address can read it, whoever opened the window.
    if (!window.opener || window.opener.closed) return setLost(true);
    (window.opener as Window).postMessage(
      { type: "themespace:account", name, themes },
      site!,
    );
    window.close();
  }
  const cancel = (
    <Button
      variant="outline"
      onClick={() => (onDecided ? onDecided(false) : window.close())}
    >
      Cancel
    </Button>
  );
  const account = (page: string) =>
    `/account/${page}?redirectTo=${encodeURIComponent(
      `/open?to=${encodeURIComponent(site!)}`,
    )}`;
  const names = themes.slice(0, 3).map(({ theme }) => theme.name),
    more = themes.length - names.length;

  const [title, body] = !site
    ? [
        "Nothing to send",
        <p key="p">
          Open this from the theme settings of the website you use, under its
          account button.
        </p>,
      ]
    : lost
      ? [
          "The website isn't waiting any more",
          <p key="p">
            Nothing was sent. Go back to <strong>{host}</strong> and try again.
          </p>,
        ]
      : !name
        ? [
            "Use your themes there",
            <div key="d">
              <p>
                <strong>{host}</strong> is asking for your name and saved
                themes. Sign in to choose whether to send them.
              </p>
              <div className="device-actions">
                {/* A full page load, so the sign-in page starts fresh. */}
                <Button asChild>
                  <a href={account("sign-in")}>Sign in</a>
                </Button>
                <Button asChild variant="outline">
                  <a href={account("sign-up")}>Create account</a>
                </Button>
              </div>
            </div>,
          ]
        : [
            `Use your themes on ${host}?`,
            <div key="d">
              <p>
                <strong>{host}</strong> gets your name and a copy of{" "}
                {themes.length
                  ? `your saved themes, private ones too: ${names.join(", ")}${more > 0 ? ` and ${more} more` : ""}.`
                  : "your saved themes. You have none yet."}
              </p>
              <p>
                It can&apos;t change them or your account. Send only to a site
                you trust: a copy can&apos;t be taken back.
              </p>
              <p>
                You&apos;re signed in as <strong>{name}</strong>.
              </p>
              <div className="device-actions">
                <Button onClick={send}>Send</Button>
                {cancel}
              </div>
            </div>,
          ];
  return (
    <Card className="device-card">
      <CardHeader>
        <CardTitle>
          <h1>{title}</h1>
        </CardTitle>
      </CardHeader>
      <CardContent aria-live="polite">{body}</CardContent>
    </Card>
  );
}
