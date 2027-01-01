import { resolve, type Theme } from "@core/theme";
import { getTarget } from "@core/targets";
import { appFiles } from "./app-files";
import { github, type App, type Way } from "./apps";

/** "Terminal" is where to run it; anything else is a file to add it to. */
export const where = (text: string) =>
  text.startsWith("Terminal")
    ? `Run in a terminal${text.slice(8)}`
    : text === "Claude Code"
      ? "Run in Claude Code"
      : `Add to ${text}`;
/** A target's own steps are plain text: folders and addresses in it are code. */
export const marked = (text: string) =>
  text.replace(
    /(?:~\/|\$[({A-Z]|about:|chrome:\/\/)[^\s,]*(?:\)\/[^\s,]*)?/g,
    (found) => {
      const [, code, rest] = /^(.*?)([.)]*)$/.exec(found)!;
      return `\`${code}\`${rest}`;
    },
  );

const escaped = (text: string) =>
  text.replace(
    /[&<>"]/g,
    (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!,
  );
const rich = (text: string) =>
  escaped(text)
    .replace(/`([^`]+)`/g, "<code>$1</code>")
    .replace(/\[([^\]]+)\]/g, "<kbd>$1</kbd>");
const link = (href: string, text: string) =>
  `<a href="${escaped(href)}">${escaped(text)}</a>`;

export type Pick = { app: App; way: Way };
/** The name of a theme's own file, which the hub can import. */
const source = "theme.json";

/** What to do in one app, each step as HTML. */
function steps(
  { app, way }: Pick,
  theme: Theme,
  builtIn: boolean,
  paths: string[],
) {
  const pick = `Pick <b>${escaped(theme.name)}</b>.`;
  if (way === "plugin")
    return [
      ...app.plugin!.steps.map(
        ({ text = "Terminal", code }) =>
          `${escaped(where(text))}:<pre>${escaped(code)}</pre>`,
      ),
      rich(app.plugin!.open),
      pick,
    ];
  if (way === "hub")
    return [
      `Get ${link("https://themespace.app/hub", "the ThemeSpace hub")}, if you don\u2019t have it.`,
      `Add ${escaped(app.name)}.`,
      ...(builtIn
        ? []
        : [
            `Import ${link(source, source)}, which is next to this guide. It\u2019s under Account in the hub.`,
          ]),
      pick,
    ];
  const mine = paths.filter(
    (path) => path.startsWith(`${app.id}/`) && !path.endsWith("/README.md"),
  );
  return [
    `Find the ${mine.length === 1 ? "file" : "files"} next to this guide:<ul>${mine
      .map((path) => `<li>${link(path, path)}</li>`)
      .join("")}</ul>`,
    rich(marked(getTarget(app.file!).install)),
  ];
}

/** One page with the steps for every app, in the theme's own colors. */
function guide(theme: Theme, picks: Pick[], builtIn: boolean, paths: string[]) {
  const colors = (mode: "light" | "dark") => {
    const c = resolve(
      theme,
      theme.modes[mode] ? mode : theme.defaultAppearance,
    );
    return `--bg:${c.background};--panel:${c.surface};--line:${c.border};--text:${c.foreground};--quiet:${c.muted};--link:${c.accent}`;
  };
  const note = ({ app, way }: Pick) =>
    (way === "plugin" && app.plugin!.note) ||
    (way === "file" && getTarget(app.file!).limitation) ||
    "";
  const more = ({ app, way }: Pick) =>
    way === "plugin"
      ? link(github + app.plugin!.repo, "Source")
      : way === "file"
        ? link(getTarget(app.file!).docs, "Official guide")
        : "";
  const names = { plugin: "Plugin", hub: "Hub", file: "Theme file" };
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
<h1>${escaped(theme.name)}</h1>
<p>By ${escaped(theme.author)} \u00b7 ${escaped(theme.license)}</p>
<nav>${picks.map(({ app }) => link(`#${app.id}`, app.name)).join("")}</nav>
${picks
  .map(
    (pick) => `<section id="${pick.app.id}">
<h2>${escaped(pick.app.name)}<small>${names[pick.way]}</small></h2>
<ol>${steps(pick, theme, builtIn, paths)
      .map((step) => `<li>${step}</li>`)
      .join("\n")}</ol>
${[escaped(note(pick)), more(pick)]
  .filter(Boolean)
  .map((line) => `<p>${line}</p>`)
  .join("\n")}
</section>`,
  )
  .join("\n")}
</html>
`;
}

/** What someone downloads for several apps: the guide, and a folder for each file. */
export function packFor(theme: Theme, picks: Pick[], builtIn: boolean) {
  const files = appFiles(
    theme,
    picks.filter(({ way }) => way === "file").map(({ app }) => app.file!),
  );
  const own = !builtIn && picks.some(({ way }) => way === "hub");
  return [
    {
      path: "Guide.html",
      content: guide(
        theme,
        picks,
        builtIn,
        files.map(({ path }) => path),
      ),
    },
    ...(own
      ? [{ path: source, content: JSON.stringify(theme, null, 2) + "\n" }]
      : []),
    ...files,
  ];
}
