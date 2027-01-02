import { resolve, type Theme } from "@core/theme";
import { installSteps } from "@core/install";
import { showCode } from "@core/codes";
import { getTarget } from "@core/targets";
import { appFiles } from "./app-files";
import { github, type App, type Found, type Step } from "./apps";
import type { ZipFile } from "./archive";

/** "Terminal" is where to run it; anything else is a file to add it to. */
export const where = (text: string) =>
  text.startsWith("Terminal")
    ? `Run in a terminal${text.slice(8)}`
    : text === "Claude Code"
      ? "Run in Claude Code"
      : `Add to ${text}`;
const escaped = (text: string) =>
  text.replace(
    /[&<>"]/g,
    (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!,
  );
const rich = (text: string) =>
  escaped(text)
    .replace(/`([^`]+)`/g, "<code>$1</code>")
    .replace(/\*\*([^*]+)\*\*/g, "<b>$1</b>")
    .replace(/\[([^\]]+)\]/g, "<kbd>$1</kbd>");
const link = (href: string, text: string) =>
  `<a href="${escaped(href)}">${escaped(text)}</a>`;

/** A plugin's step for someone who has it in a ZIP. */
export const copyStep = (
  app: App,
  { name, to, where }: Step["copy"] & object,
) => `Copy \`${app.id}/${name}\` to \`${to}\`${where ? ` ${where}` : ""}`;

/** The stages with something to download. */
export type Stage = "plugin" | "file";

/** What to do in one app, each step as HTML. */
function steps(
  app: App,
  way: Stage,
  theme: Theme,
  paths: string[],
  { builtIn, code }: Found,
) {
  const mine = paths.filter(
    (path) => path.startsWith(`${app.id}/`) && !path.endsWith("/README.md"),
  );
  if (way === "plugin")
    return [
      ...app.plugin!.steps.map(({ text = "Terminal", code, copy }) =>
        copy && mine.length
          ? rich(copyStep(app, copy))
          : `${escaped(where(text))}:<pre>${escaped(code)}</pre>`,
      ),
      ...app.plugin!.open.map(rich),
      ...(!builtIn && code && app.plugin!.online
        ? [rich(`${app.plugin!.online} \`${showCode(code)}\``)]
        : []),
      `Pick <b>${escaped(theme.name)}</b>.`,
    ];
  return [
    `Find the ${mine.length === 1 ? "file" : "files"} next to this guide:<ul>${mine
      .map((path) => `<li>${link(path, path)}</li>`)
      .join("")}</ul>`,
    ...installSteps(app.file!, theme).map(
      ({ text, code }) =>
        rich(text) + (code ? `<pre>${escaped(code)}</pre>` : ""),
    ),
  ];
}

/** One page with the steps for every app, in the theme's own colors. */
function guide(
  theme: Theme,
  way: Stage,
  apps: App[],
  paths: string[],
  found: Found,
) {
  const colors = (mode: "light" | "dark") => {
    const c = resolve(
      theme,
      theme.modes[mode] ? mode : theme.defaultAppearance,
    );
    return `--bg:${c.background};--panel:${c.surface};--line:${c.border};--text:${c.foreground};--quiet:${c.muted};--link:${c.accent}`;
  };
  const plugin = way === "plugin";
  const note = (app: App) =>
    (plugin ? app.plugin!.note : getTarget(app.file!).limitation) ?? "";
  const more = (app: App) =>
    plugin
      ? link(github + app.plugin!.repo, "Source")
      : link(getTarget(app.file!).docs, "Official guide");
  return `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<title>${escaped(theme.name)}: how to add it</title>
<style>
:root{color-scheme:light dark;${colors("light")}}
@media (prefers-color-scheme:dark){:root{${colors("dark")}}}
body{max-width:720px;margin:0 auto;padding:40px 20px;background:var(--bg);color:var(--text);font:15px/1.6 system-ui,sans-serif}
h1{margin:0;font-size:26px}h2{margin:0;font-size:18px}
p{margin:4px 0 0;color:var(--quiet)}a{color:var(--link)}
nav{display:flex;flex-wrap:wrap;gap:4px 16px;margin:16px 0 24px}
section{margin:0 0 16px;padding:20px;border:1px solid var(--line);border-radius:12px;background:var(--panel)}
h2 small{margin-left:8px;color:var(--quiet);font-size:13px;font-weight:400}
ol{margin:12px 0 0;padding-left:22px}li{margin:6px 0}ul{margin:0;padding-left:18px}
code,pre,kbd{font:13px/1.5 ui-monospace,monospace}
code,kbd{padding:1px 5px;border:1px solid var(--line);border-radius:5px;overflow-wrap:anywhere}
pre{margin:8px 0;padding:12px;overflow-x:auto;border:1px solid var(--line);border-radius:8px;background:var(--bg)}
</style>
<h1>How to add ${escaped(theme.name)}</h1>
<p>By ${escaped(theme.author)} \u00b7 ${escaped(theme.license)}</p>
<p>Make any folder that isn\u2019t there yet.</p>
<nav>${apps.map((app) => link(`#${app.id}`, app.name)).join("")}</nav>
${apps
  .map(
    (app) => `<section id="${app.id}">
<h2>${escaped(app.name)}<small>${plugin ? "Plugin" : "Theme file"}</small></h2>
<ol>${steps(app, way, theme, paths, found)
      .map((step) => `<li>${step}</li>`)
      .join("\n")}</ol>
${[escaped(note(app)), more(app)]
  .filter(Boolean)
  .map((line) => `<p>${line}</p>`)
  .join("\n")}
</section>`,
  )
  .join("\n")}
</html>
`;
}

/** A stage's download: the guide, and a folder for each app that has files. */
export function packFor(
  theme: Theme,
  way: Stage,
  apps: App[],
  /** What the plugins are made of, in those folders. */
  plugins: ZipFile[] = [],
  found: Found = { builtIn: true },
): ZipFile[] {
  const files =
    way === "plugin"
      ? plugins
      : appFiles(
          theme,
          apps.map((app) => app.file!),
        );
  return [
    {
      path: "Guide.html",
      content: guide(
        theme,
        way,
        apps,
        files.map(({ path }) => path),
        found,
      ),
    },
    ...files,
  ];
}
