import type { Appearance, Resolved, Theme } from "@core/theme";
import { sceneStyle } from "./theme-scenes";

/**
 * Small likenesses of the apps that have no theme file, and so no preview of
 * their own. Text takes a color as `[k|const]`; a row that starts with `>` is
 * the chosen one.
 */
type Pane = { title?: string; on?: boolean; rows: string[] };
type Scene = {
  title: string;
  /** Panes stand under each other in a column. */
  columns: Pane[][];
  foot?: string;
  /** Panes have lines around them. */
  boxed?: boolean;
};

const inks: Record<string, keyof Resolved> = {
  k: "syntaxKeyword",
  f: "syntaxFunction",
  s: "syntaxString",
  n: "syntaxNumber",
  m: "muted",
  a: "accent",
  g: "success",
  w: "warning",
  e: "error",
};

const code = [
  "[m|// Colors for the evening]",
  '[k|import] { dusk } [k|from] [s|"./sky"];',
  "",
  "[k|export function] [f|paint](hour: [f|number]) {",
  "  [k|if] (hour > [n|20]) [k|return] dusk;",
  '  [k|return] [s|"#fbf1c7"];',
  "}",
  "",
  "[k|const] sky = [f|paint]([n|21]);",
  "[f|show](sky);",
];
const numbered = code.map(
  (line, i) => `[m|${String(i + 1).padStart(2)}]  ${line}`,
);
const letter = [
  "Saturday",
  "",
  "The walk starts at the bridge at half past six.",
  "Bring a coat, it gets cold by the river.",
  "",
  "Ada is cooking. We said we would bring dessert.",
  "",
  "The comet should be up around half past nine.",
  "Look west, just above the trees.",
];

const scenes: Record<string, Scene> = {
  vim: {
    title: "vim sky.ts",
    columns: [
      [{ rows: [...numbered, "[m|~]", "[m|~]", "[m|~]", "[m|~]", "[m|~]"] }],
    ],
    foot: "[a|sky.ts]                 1,1    All",
  },
  micro: {
    title: "micro sky.ts",
    columns: [[{ rows: numbered }]],
    foot: "sky.ts (1,1) | ft:typescript | [m|Alt-g: help]",
  },
  "gnome-text-editor": {
    title: "Saturday",
    columns: [[{ rows: letter }]],
  },
  gedit: {
    title: "Saturday.txt",
    columns: [[{ rows: letter }]],
    foot: "[m|Plain Text   Ln 1, Col 1   INS]",
  },
  claude: {
    title: "claude",
    columns: [
      [
        {
          rows: [
            "[a|✻] Claude Code",
            "[m|  ~/projects/sky]",
            "",
            "> make the sky darker after nine",
            "",
            "[g|●] Read(sky.ts)",
            "[m|  ⎿  10 lines]",
            "",
            "[g|●] Update(sky.ts)",
            "[e|  5 -  if (hour > 20) return dusk;]",
            "[g|  5 +  if (hour > 21) return night;]",
            "",
            "● The sky is darker after nine now.",
          ],
        },
        { on: true, rows: ["❯ "] },
      ],
    ],
    foot: "[m|? for shortcuts]",
  },
  opencode: {
    title: "opencode",
    columns: [
      [
        {
          rows: [
            "> make the sky darker after nine",
            "",
            "[m|→ Read sky.ts]",
            "[m|← Edit sky.ts]",
            "[e|- if (hour > 20) return dusk;]",
            "[g|+ if (hour > 21) return night;]",
            "",
            "The sky is darker after nine now.",
          ],
        },
        { on: true, rows: ["[m|Ask anything]", "", "[a|Build]"] },
      ],
    ],
    foot: "[m|~/projects/sky:main]",
  },
  yazi: {
    title: "yazi",
    columns: [
      [{ rows: ["> [a|projects]", "pictures", "music", "notes"] }],
      [
        {
          rows: [
            "[a|src/]",
            "[a|themes/]",
            "> sky.ts",
            "README.md",
            "[s|moon.png]",
            "[w|sky.zip]",
          ],
        },
      ],
      [{ rows: code.slice(0, 7) }],
    ],
    foot: "[a|NOR]  214 B  sky.ts          [g|rw-]  3/6",
  },
  gitui: {
    title: "gitui",
    boxed: true,
    columns: [
      [
        {
          title: "Unstaged Changes",
          on: true,
          rows: ["> [w|M sky.ts]", "[g|+ moon.ts]"],
        },
        { title: "Staged Changes", rows: ["[w|M README.md]"] },
      ],
      [
        {
          title: "Diff: sky.ts",
          rows: [
            "[a|@@ -4,3 +4,3 @@]",
            " function paint() {",
            "[e|-  hour > 20]",
            "[g|+  hour > 21]",
            " }",
          ],
        },
      ],
    ],
    foot: "[m|Status 1   Log 2   Files 3   Stashing 4]",
  },
  lazydocker: {
    title: "lazydocker",
    boxed: true,
    columns: [
      [
        { title: "Project", rows: ["sky"] },
        {
          title: "Containers",
          on: true,
          rows: ["> [g|running] web", "[g|running] db", "[e|exited]  jobs"],
        },
        { title: "Images", rows: ["node    24", "postgres 18"] },
      ],
      [
        {
          title: "Logs - web",
          rows: [
            "[g|ready] on port 3000",
            "GET /        [g|200]  9ms",
            "GET /themes  [g|200] 14ms",
            "GET /moon    [w|404]  2ms",
            "GET /        [g|200]  8ms",
          ],
        },
      ],
    ],
    foot: "[m|x: menu   q: quit]",
  },
  k9s: {
    title: "k9s",
    boxed: true,
    columns: [
      [
        { rows: ["Context: [w|home]    Cluster: [w|home]", "K9s Rev: v0.50"] },
        {
          title: "Pods(all)[5]",
          on: true,
          rows: [
            "[a|NAME        READY  STATUS     AGE]",
            "> web-7d9f    1/1    Running    2d",
            "[f|web-x2kq    1/1    Running    2d]",
            "[f|db-0        1/1    Running    9d]",
            "[w|moon-5c8    0/1    Pending    4s]",
            "[e|jobs-91b    0/1    Error      1h]",
          ],
        },
      ],
    ],
    foot: "[a|<pod>]",
  },
  eza: {
    title: "~/projects/sky",
    columns: [
      [
        {
          rows: [
            "[g|❯] eza -l",
            "[a|drwxr-xr-x]    -  12 Dec  [a|src]",
            "[a|drwxr-xr-x]    -  12 Dec  [a|themes]",
            "[g|.rwxr-xr-x]  [n|1.2k]  14 Dec  [g|build.sh]",
            "[m|.rw-r--r--]  [n| 640]  20 Dec  [w|README.md]",
            "[m|.rw-r--r--]  [n| 48k]  21 Dec  [k|moon.png]",
            "[m|.rw-r--r--]  [n| 214]  26 Dec  sky.ts",
            "",
            "[g|❯] eza --tree src",
            "[a|src]",
            "[m|├──] moon.ts",
            "[m|├──] sky.ts",
            "[m|└──] [a|stars]",
            "[m|   └──] comet.ts",
            "",
            "[g|❯] ",
          ],
        },
      ],
    ],
  },
};

const bars = [
  30, 46, 62, 78, 90, 84, 66, 50, 38, 52, 70, 58, 44, 34, 48, 60, 42, 28, 20,
  32, 24, 16,
];

export const hasScene = (id: string) => id === "cava" || id in scenes;

const ink = (line: string, colors: Resolved) =>
  line.split(/(\[\w\|.*?\])/).map((part, i) => {
    const found = part.match(/^\[(\w)\|(.*)\]$/);
    return found ? (
      <span key={i} style={{ color: colors[inks[found[1]]] }}>
        {found[2]}
      </span>
    ) : (
      part
    );
  });

export function AppScene({
  id,
  theme,
  mode,
  colors,
}: {
  id: string;
  theme: Theme;
  mode: Appearance;
  colors: Resolved;
}) {
  const scene = scenes[id];
  return (
    <div className="scene app-scene" style={sceneStyle(theme, mode)}>
      <header>{scene?.title ?? "cava"}</header>
      {scene ? (
        <div className="app-scene-body" data-boxed={scene.boxed}>
          {scene.columns.map((panes, i) => (
            <div key={i}>
              {panes.map((pane, j) => (
                <div
                  key={j}
                  data-on={pane.on}
                  data-plain={!pane.title || undefined}
                >
                  {pane.title && <b>{pane.title}</b>}
                  {pane.rows.map((row, k) => (
                    <p key={k} data-on={row.startsWith("> ") || undefined}>
                      {ink(row.replace(/^> /, ""), colors)}
                    </p>
                  ))}
                </div>
              ))}
            </div>
          ))}
        </div>
      ) : (
        <div className="app-scene-bars">
          {bars.map((height, i) => (
            <i key={i} style={{ height: `${height}%` }} />
          ))}
        </div>
      )}
      {scene?.foot && <footer>{ink(scene.foot, colors)}</footer>}
    </div>
  );
}
