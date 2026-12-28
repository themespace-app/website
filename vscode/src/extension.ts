import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import * as vscode from "vscode";
import { modeOf, type Settings } from "../../core/js/src/core/settings";
import type { Appearance } from "../../core/lib/theme";
import { othersFrom, settingsFrom, themeFile } from "./files";
import type { ToPanel, ToVSCode } from "./messages";

const modes = ["light", "dark"] as const;
const names = { light: "ThemeSpace Light", dark: "ThemeSpace Dark" };
/** How long VS Code takes to put a theme on, before it hears that its file changed. */
const settling = 700;
/** How often a panel someone can see looks for what the hub or another window changed. */
const often = 1000;

const read = (path: string) => {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return undefined;
  }
};
/** Whole or not at all, as another window may read it now. */
function write(path: string, text: string) {
  mkdirSync(dirname(path), { recursive: true });
  const next = `${path}.${process.pid}.tmp`;
  writeFileSync(next, text);
  renameSync(next, path);
}

export function activate(context: vscode.ExtensionContext) {
  const kept = join(context.globalStorageUri.fsPath, "settings.json");
  const fileOf = (mode: Appearance) => join(context.extensionPath, "dist/themes", `${mode}.json`);
  let view: vscode.WebviewView | undefined;
  /** What the panel here has, so it isn't told what it said. */
  let known = read(kept);
  /** The apps the hub changes with this one, while it's open. */
  const others = () => othersFrom(read(join(dirname(kept), "group.json")));
  let told = "";

  /** Puts the theme files where VS Code looks, if they aren't there: an update brings new ones. */
  function put(settings: Settings) {
    for (const mode of modes) {
      const text = themeFile(settings, mode);
      // Into the file: VS Code watches that one, and not what takes its place.
      if (read(fileOf(mode)) !== text) writeFileSync(fileOf(mode), text);
    }
  }

  async function wear(settings: Settings) {
    put(settings);
    const config = vscode.workspace.getConfiguration();
    const set = async (key: string, value: unknown) => {
      if (config.get(key) !== value) await config.update(key, value, vscode.ConfigurationTarget.Global);
    };
    const mode = modeOf(settings);
    if (mode !== "system") {
      // In this order the settings never name another theme in between.
      await set("workbench.colorTheme", names[mode]);
      await set("window.autoDetectColorScheme", false);
    } else {
      await set("workbench.preferredLightColorTheme", names.light);
      await set("workbench.preferredDarkColorTheme", names.dark);
      await set("window.autoDetectColorScheme", true);
    }
  }

  const state = (): ToPanel => ({
    settings: known,
    mode: follows() ? "system" : modeOn(),
    worn: isWorn(),
    others: others(),
  });
  function tell() {
    const now = state();
    told = JSON.stringify(now.others);
    void view?.webview.postMessage(now);
  }
  /** The hub or another window may have changed it. */
  function look() {
    const now = read(kept);
    const isNew = now !== known && !!now && !!settingsFrom(now);
    if (isNew) known = now;
    if (isNew || JSON.stringify(others()) !== told) tell();
  }

  const provider: vscode.WebviewViewProvider = {
    resolveWebviewView(shown) {
      view = shown;
      known = read(kept);
      told = JSON.stringify(others());
      const looking = setInterval(() => shown.visible && look(), often);
      const { webview } = shown;
      const dist = vscode.Uri.joinPath(context.extensionUri, "dist");
      webview.options = { enableScripts: true, localResourceRoots: [dist] };
      webview.html = page(webview.asWebviewUri(vscode.Uri.joinPath(dist, "panel.js")), webview.cspSource, state());
      webview.onDidReceiveMessage(async (message: ToVSCode) => {
        const settings = settingsFrom(message.settings);
        if (!settings) return;
        try {
          known = message.settings;
          write(kept, known);
          await wear(settings);
          tell();
        } catch (error) {
          void vscode.window.showErrorMessage(`ThemeSpace couldn't change the theme: ${(error as Error).message}`);
        }
      });
      shown.onDidDispose(() => {
        clearInterval(looking);
        view = undefined;
      });
    },
  };

  const follows = () => vscode.workspace.getConfiguration().get<boolean>("window.autoDetectColorScheme");
  function modeOn(): Appearance {
    const { Light, HighContrastLight } = vscode.ColorThemeKind;
    return [Light, HighContrastLight].includes(vscode.window.activeColorTheme.kind) ? "light" : "dark";
  }
  function wornName() {
    const half = modeOn() === "light" ? "Light" : "Dark";
    return vscode.workspace
      .getConfiguration("workbench")
      .get<string>(follows() ? `preferred${half}ColorTheme` : "colorTheme");
  }
  const isWorn = () => modes.some((mode) => names[mode] === wornName());
  /** The file VS Code has on, if it's one of these. */
  function wornFile(): string | undefined {
    const name = wornName();
    const mode = modes.find((mode) => names[mode] === name);
    return mode && fileOf(mode);
  }
  /** What VS Code last read of each. */
  const shown = new Map<string, string>();
  let again: NodeJS.Timeout | undefined;
  function turn() {
    look();
    tell();
    const file = wornFile(),
      text = file && read(file);
    if (!text) return;
    const before = shown.get(file);
    shown.set(file, text);
    if (before === undefined || before === text) return;
    // It put this one on as it remembered it.
    clearTimeout(again);
    again = setTimeout(() => {
      if (wornFile() === file && read(file) === text) writeFileSync(file, text);
    }, settling);
  }

  const settings = known && settingsFrom(known);
  if (settings) put(settings);
  turn();
  context.subscriptions.push(
    vscode.window.registerWebviewViewProvider("themespace.panel", provider, {
      webviewOptions: { retainContextWhenHidden: true },
    }),
    vscode.commands.registerCommand("themespace.open", () =>
      vscode.commands.executeCommand("themespace.panel.focus"),
    ),
    vscode.window.onDidChangeActiveColorTheme(turn),
    vscode.window.onDidChangeWindowState(({ focused }) => focused && look()),
  );
}

function page(script: vscode.Uri, source: string, start: ToPanel) {
  const nonce = Array.from(crypto.getRandomValues(new Uint8Array(16)), (n) => n.toString(16)).join("");
  const text = JSON.stringify(start).replaceAll("<", "\\u003c");
  return `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src ${source} data: blob:; style-src 'unsafe-inline'; font-src ${source}; script-src 'nonce-${nonce}'" />
  </head>
  <body>
    <div id="root"></div>
    <script nonce="${nonce}">window.start = ${text};</script>
    <script nonce="${nonce}" src="${script}"></script>
  </body>
</html>`;
}
