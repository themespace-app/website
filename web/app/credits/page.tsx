import sources from "../../../core/data/collections.json";
import { SiteFooter } from "@/components/site-footer";
import Link from "next/link";
import type { Metadata } from "next";
import type { ReactNode } from "react";
import { navigation, viewPath } from "@/lib/views";

export const metadata: Metadata = {
  title: "Credits — ThemeSpace",
  description: "The open source work ThemeSpace is built with.",
};

const Out = ({ href, children }: { href: string; children: ReactNode }) => (
  <a href={href} target="_blank" rel="noopener noreferrer">
    {children}
  </a>
);

export default function CreditsPage() {
  return (
    <div className="site-shell">
      <header className="site-header">
        <Link className="brand" href="/">
          <span className="brand-mark" />
          themespace
        </Link>
        <nav aria-label="Main navigation">
          {navigation.map(({ view, label }) => (
            <Link key={view} href={viewPath(view)}>
              {label}
            </Link>
          ))}
        </nav>
      </header>
      <main className="main-shell privacy-page">
        <article className="panel privacy-card">
          <h1>Credits</h1>
          <p className="subheading">
            The open source work ThemeSpace is built with. Names and logos
            belong to their owners.
          </p>
          <section>
            <h2>Themes</h2>
            <ul>
              {sources.map(({ name, url, by, license, licenseUrl }) => (
                <li key={name}>
                  <Out href={url}>{name}</Out> (
                  <Out href={licenseUrl}>{license}</Out>), by {by}
                </li>
              ))}
              <li>Each theme&rsquo;s page names its author.</li>
            </ul>
          </section>
          <section>
            <h2>Design</h2>
            <ul>
              <li>
                <Out href="https://github.com/pingdotgg/t3code">T3 Code</Out>{" "}
                (MIT) inspired the theme picker.
              </li>
              <li>
                <Out href="https://ui.shadcn.com">shadcn/ui</Out> (MIT):
                components.
              </li>
              <li>
                <Out href="https://lucide.dev">Lucide</Out> (ISC): icons.
              </li>
              <li>
                App logos: each belongs to its project.{" "}
                <Out href="https://github.com/themespace-app/website/blob/main/web/public/logos/README.md">
                  Where each is from
                </Out>
                .
              </li>
              <li>
                <Out href="https://fontsource.org">Fontsource</Out>: the fonts,
                each under its own open license.
              </li>
            </ul>
          </section>
          <section>
            <h2>App previews</h2>
            <ul>
              <li>
                <Out href="https://github.com/leoronne/discord-ui-clone">
                  discord-ui-clone
                </Out>{" "}
                by Leonardo Ronne and{" "}
                <Out href="https://github.com/BF-GO/discord-message-kit">
                  Discord Message Kit
                </Out>{" "}
                (MIT)
              </li>
              <li>
                <Out href="https://github.com/francoborrelli/spotify-react-web-client">
                  spotify-react-web-client
                </Out>{" "}
                by Franco Borrelli (MIT)
              </li>
              <li>
                <Out href="https://github.com/microsoft/monaco-editor">
                  Monaco
                </Out>
                , <Out href="https://codemirror.net">CodeMirror</Out>,{" "}
                <Out href="https://xtermjs.org">xterm.js</Out> and{" "}
                <Out href="https://github.com/coder/ghostty-web">
                  ghostty-web
                </Out>{" "}
                (MIT)
              </li>
            </ul>
          </section>
        </article>
      </main>
      <SiteFooter />
    </div>
  );
}
