import type { Appearance, Theme } from "@core/theme";
import type { ReactNode } from "react";
import { sceneStyle } from "./theme-scenes";

/*
 * What the windows on the hub page's desktop show. They're apart from
 * app-scenes.tsx on purpose: an app that's in there loses its real preview.
 */
const K = ({ children }: { children: ReactNode }) => (
  <b data-ink="keyword">{children}</b>
);
const F = ({ children }: { children: ReactNode }) => (
  <b data-ink="function">{children}</b>
);
const S = ({ children }: { children: ReactNode }) => (
  <b data-ink="string">{children}</b>
);
const N = ({ children }: { children: ReactNode }) => (
  <b data-ink="number">{children}</b>
);
const C = ({ children }: { children: ReactNode }) => (
  <b data-ink="comment">{children}</b>
);
const G = ({ children }: { children: ReactNode }) => (
  <b data-ink="green">{children}</b>
);

const bars = [34, 52, 41, 66, 58, 82, 71, 48, 60, 77, 92, 68, 54, 63, 45, 57];

const inside: Record<string, ReactNode> = {
  neovim: (
    <pre>
      <C>{"// Which one feels like yours?"}</C>
      {"\n"}
      <K>export function</K> <F>settle</F>
      {"(name) {\n  "}
      <K>const</K>
      {" found = rooms\n    ."}
      <F>filter</F>
      {"((r) => r.light >= "}
      <N>0.75</N>
      {")\n    ."}
      <F>sort</F>
      {"((a, b) => b.light - a.light);\n\n  "}
      <K>if</K>
      {" (!found.length)\n    "}
      <K>throw</K> <F>Error</F>(<S>&quot;No room left&quot;</S>
      {");\n  "}
      <K>return</K>
      {" { ...found["}
      <N>0</N>
      {"], owner: name };\n}"}
      <span className="hub-app-line">
        <b>NORMAL</b> rooms.ts
      </span>
    </pre>
  ),
  ghostty: (
    <pre>
      <F>~/home</F> <K>main</K>
      {" $ git status -s\n"}
      <G>A</G>
      {"  rooms.ts\n"}
      <N>M</N>
      {"  settle.ts\n\n"}
      <F>~/home</F> <K>main</K>
      {" $ npm test\n"}
      <G>✓</G>
      {" finds a room "}
      <C>12ms</C>
      {"\n"}
      <G>✓</G>
      {" keeps the light on "}
      <C>8ms</C>
      {"\n"}
      <G>2 passed</G>
      {"\n\n"}
      <F>~/home</F> <K>main</K>
      {" $ "}
      <span className="hub-app-cursor" />
    </pre>
  ),
  obsidian: (
    <div className="hub-app-note">
      <strong>Moving in</strong>
      <span>
        <i data-done /> Pick up the keys
      </span>
      <span>
        <i /> Paint the hallway
      </span>
      <span>
        <i /> Call about the <a>Lease</a>
      </span>
      <a>#home</a>
    </div>
  ),
  vesktop: (
    <div className="hub-app-chat">
      <aside>
        <i data-on />
        <i />
        <i />
      </aside>
      <div>
        <p>
          <b data-ink="accent">Noor</b>
          Did you get the flat?
        </p>
        <p>
          <b data-ink="function">Ada</b>
          They did! Top floor, big windows
        </p>
        <p>
          <b data-ink="accent">Noor</b>
          Party on <a>Saturday</a> then
        </p>
        <span>Message #home</span>
      </div>
    </div>
  ),
  btop: (
    <div className="hub-app-stats">
      <div>
        <small>cpu 38%</small>
        <div>
          {bars.map((height, i) => (
            <i key={i} style={{ height: `${height}%` }} />
          ))}
        </div>
      </div>
      <pre>
        <C>{"Program      Mem   Cpu%\n"}</C>
        <F>nvim</F>
        {"         74M   1.3\n"}
        <F>obsidian</F>
        {"    296M   0.9\n"}
        <F>vesktop</F>
        {"     412M   3.6\n"}
        <F>ghostty</F>
        {"     184M   4.8"}
      </pre>
    </div>
  ),
};

export function HubScene({
  app,
  theme,
  mode,
}: {
  app: string;
  theme: Theme;
  mode: Appearance;
}) {
  return (
    <div className="hub-app" style={sceneStyle(theme, mode)}>
      {inside[app]}
    </div>
  );
}
