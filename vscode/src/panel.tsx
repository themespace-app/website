import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { everything } from "../../core/js/src/core/catalog";
import { systemDark } from "../../core/js/src/core/css";
import { defaultSettings, readSettings } from "../../core/js/src/core/settings";
import { AppearancePanel } from "../../core/js/src/react/panel";
import { ThemeSpaceProvider, useThemeSpace } from "../../core/js/src/react/provider";
import styles from "../../core/js/src/styles.css";
import type { ToPanel, ToVSCode } from "./messages";
import own from "./panel.css";

declare const acquireVsCodeApi: () => { postMessage: (message: ToVSCode) => void };
declare global {
  interface Window {
    start: ToPanel;
  }
}

const code = acquireVsCodeApi();
const style = document.createElement("style");
style.textContent = styles + own;
document.head.append(style);

/** The panel asks the page for light or dark. In here that's VS Code's, not the computer's. */
const isDark = () => !document.body.matches(".vscode-light, .vscode-high-contrast-light");
const ofPage = window.matchMedia.bind(window);
class Follows extends EventTarget {
  media = systemDark;
  get matches() {
    return isDark();
  }
}
const follows = new Follows();
window.matchMedia = (query) =>
  query === systemDark ? (follows as unknown as MediaQueryList) : ofPage(query);
let was = isDark();
new MutationObserver(() => {
  if (was === isDark()) return;
  was = isDark();
  follows.dispatchEvent(new Event("change"));
}).observe(document.body, { attributes: true, attributeFilter: ["class"] });

const read = (text?: string) => (text ? readSettings(JSON.parse(text), everything) : undefined);
/** Until VS Code wears a theme from here, the panel looks like VS Code does. */
const show = ({ worn }: ToPanel) => document.documentElement.classList.toggle("own", !worn);
show(window.start);

let hearing = false;
/** Another window may change it, or someone picks another theme in VS Code. */
function Hears() {
  const { setSettings } = useThemeSpace();
  useEffect(() => {
    const hear = ({ data }: MessageEvent<ToPanel>) => {
      show(data);
      const settings = read(data.settings);
      hearing = true;
      if (settings) setSettings(settings);
      hearing = false;
    };
    window.addEventListener("message", hear);
    return () => window.removeEventListener("message", hear);
  }, [setSettings]);
  return null;
}

const list = new Intl.ListFormat("en");
/** Whom a pick changes too, since it isn't asked about. */
function Others() {
  const [others, setOthers] = useState(window.start.others);
  useEffect(() => {
    const hear = ({ data }: MessageEvent<ToPanel>) => setOthers(data.others);
    window.addEventListener("message", hear);
    return () => window.removeEventListener("message", hear);
  }, []);
  return others.length ? <p className="others">Themes here also change {list.format(others)}</p> : null;
}

createRoot(document.getElementById("root")!).render(
  <ThemeSpaceProvider
    storageKey={null}
    initial={read(window.start.settings) ?? { ...defaultSettings, mode: window.start.mode }}
    onChange={(settings) => {
      if (!hearing) code.postMessage({ settings: JSON.stringify(settings) });
    }}
  >
    <Hears />
    <Others />
    <AppearancePanel popup={false} sliders={false} />
  </ThemeSpaceProvider>,
);
