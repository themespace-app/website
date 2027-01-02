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

const shell = [
  "[g|❯] [f|ls]",
  "[a|src]  [a|themes]  README.md  sky.ts",
  "[g|❯] [f|npm] test",
  "[g|✓] the sky is dark after nine",
  "[g|✓] the moon is up",
  "[e|✗] the comet is up",
  "[g|❯] ",
];
/** Windows side by side, in a window manager. */
const tiles: Omit<Scene, "title"> = {
  columns: [
    [
      {
        title: "sky.ts",
        on: true,
        rows: [code[0], "", ...code.slice(8)],
      },
    ],
    [
      { title: "terminal", rows: ["[g|❯] [f|npm] test", ...shell.slice(4)] },
      { title: "notes", rows: ["Look west, above", "the trees."] },
    ],
  ],
  boxed: true,
  foot: "[a|1]  2  3                 [m|21:04]",
};

const scenes: Record<string, Scene> = {
  blender: {
    title: "lamp.blend - Blender",
    columns: [
      [
        {
          title: "Layout",
          on: true,
          rows: [
            "[m|User Perspective]",
            "",
            "     [a|╱‾‾‾‾‾‾╱│]",
            "    [a|┌──────┐ │]",
            "    [a|│      │ │]",
            "    [a|│      │╱]",
            "    [a|└──────┘]",
            "[e|──────────][g|──────────]",
          ],
        },
      ],
      [
        { title: "Scene", rows: ["Camera", "> Cube", "Light"] },
        { title: "Transform", rows: ["X  0 m", "Y  0 m", "Z  0 m"] },
      ],
    ],
    boxed: true,
    foot: "[a|▶]  Frame 1   [m|Start 1   End 250]",
  },
  gimp: {
    title: "moon.png - GIMP",
    columns: [
      [
        {
          title: "Canvas",
          on: true,
          rows: [
            "",
            "   [w|✦]          [a|☾]",
            "       [f|·]",
            "            [w|✦]",
            "    [f|·]",
            "[g|▁▂▃▂▁▂▃▅▃▂▁▂▃▂▁]",
          ],
        },
      ],
      [
        { title: "Layers", rows: ["> Moon", "Trees", "Sky"] },
        {
          title: "Paintbrush",
          rows: ["Opacity  100", "Size      24", "[m|Hardness  75]"],
        },
      ],
    ],
    boxed: true,
    foot: "[m|px   100%   Moon (12.4 MB)]",
  },
  zotero: {
    title: "Zotero",
    columns: [
      [{ rows: ["> My Library", "Comets", "Maps", "", "[m|Trash]"] }],
      [
        {
          rows: [
            "[m|Title               Creator]",
            "> A year of moons     Ada",
            "Finding comets      Kim",
            "Maps of the sky     Lou",
            "",
            "[m|3 items]",
          ],
        },
      ],
    ],
  },
  texstudio: {
    title: "sky.tex - TeXstudio",
    columns: [
      [
        {
          rows: [
            "[k|\\documentclass]{article}",
            "[k|\\begin]{[f|document]}",
            "[a|\\section{The sky tonight}] [k|\\label]{[g|sky]}",
            "Look west at [n|9], as [k|\\ref]{[g|sky]} says.",
            "[m|% above the trees]",
            "[a|\\[] [n|h = 12] [f|\\sin](t/3) [a|\\]]",
            "[k|\\end]{[f|document]}",
          ],
        },
      ],
    ],
    foot: "[m|Line: 4   Column: 13   UTF-8   Ready]",
  },
  spyder: {
    title: "sky.py - Spyder",
    columns: [
      [
        {
          title: "sky.py",
          on: true,
          rows: [
            "[k|import] math",
            "",
            "[m|# after nine]",
            "[k|def] [f|height](hour):",
            "    [k|return] [n|12] * hour",
            "",
            "[f|print](height([n|2]))",
          ],
        },
      ],
      [
        {
          title: "Console",
          rows: ["[g|In 1:] height([n|2])", "[e|Out 1:] 24", "", "[g|In 2:] "],
        },
      ],
    ],
    boxed: true,
    foot: "[m|Line 4, Col 1   UTF-8   LF]",
  },
  focuswriter: {
    title: "walk.txt - FocusWriter",
    columns: [
      [
        {
          rows: [
            "",
            "    The river was loud that evening, and",
            "    the moon had not yet come up over",
            "    the trees.",
            "",
            "    Ada had drawn a map.",
            "",
          ],
        },
      ],
    ],
    foot: "[m|21 words   84% of daily goal   21:04]",
  },
  kdiff3: {
    title: "sky.ts - KDiff3",
    columns: [
      [
        {
          title: "A: sky.ts",
          on: true,
          rows: [
            "[m|1]  const sky = 21",
            "> 2  show([f|sky])",
            "[m|3]  // west",
            "[m|4]  end()",
          ],
        },
      ],
      [
        {
          title: "B: sky.ts",
          rows: [
            "[m|1]  const sky = 21",
            "> 2  show([g|moon])",
            "[m|3]  // west",
            "[m|4]  end()",
          ],
        },
      ],
    ],
    boxed: true,
    foot: "[m|1 difference   Encoding: UTF-8]",
  },
  gitk: {
    title: "sky: All files - gitk",
    columns: [
      [
        {
          rows: [
            "> ●  main  Merge dark          Ada",
            "[a|│╲] [g|dark]  Darker after nine   Kim",
            "[a|●] [g|│]  Add the comet           Ada",
            "[a|│╱]",
            "[a|●] [w|v1]  Draw the moon          Ada",
          ],
        },
        {
          rows: [
            "[m|--- sky.ts ---]",
            "[e|-show(sky, 20);]",
            "[g|+show(sky, 21);]",
          ],
        },
      ],
    ],
    foot: "[m|Row 1 / 4]",
  },
  hyprlock: {
    title: "hyprlock",
    columns: [
      [
        {
          rows: [
            "",
            "",
            "                 [a|21 : 04]",
            "",
            "        ╭──────────────────────╮",
            "        │       ••••••••       │",
            "        ╰──────────────────────╯",
          ],
        },
      ],
    ],
  },
  fcitx5: {
    title: "Fcitx 5",
    columns: [
      [
        {
          rows: [
            "Look west: [a|☾▏]",
            "",
            "moon",
            "> 1. ☾  Last quarter moon",
            "2. ☽  First quarter moon",
            "3. ○  New moon",
            "4. ●  Full moon",
            "                          [m|‹ ›]",
          ],
        },
      ],
    ],
  },
  "cool-retro-term": {
    title: "cool-retro-term",
    columns: [
      [
        {
          rows: [
            "~/projects/sky $ ls",
            "src  themes  README.md  sky.ts",
            "~/projects/sky $ npm test",
            "the sky is dark after nine  OK",
            "the moon is up              OK",
            "the comet is up             FAILED",
            "~/projects/sky $ █",
          ],
        },
      ],
    ],
  },
  urxvt: { title: "urxvt", columns: [[{ rows: shell }]] },
  guake: {
    title: "Guake",
    columns: [[{ rows: shell }]],
    foot: "[a|ada@home: ~/projects/sky]   [m|+]",
  },
  skim: {
    title: "sk",
    columns: [
      [
        {
          rows: [
            "README.md",
            "maps/[a|sky].json",
            "> src/sky.ts",
            "[g|>]src/[a|sky]line.ts",
            "  [m|3/128                       1/0]",
            "[a|>] sky",
          ],
        },
      ],
    ],
  },
  nnn: {
    title: "nnn",
    columns: [
      [
        {
          rows: [
            "[a|1] [m|2 3 4]  ~/projects/sky",
            "",
            "[a|maps/]",
            "[a|themes/]",
            "> sky.ts",
            "[g|backup.sh*]",
            "[f|now@]",
            "notes.txt",
          ],
        },
      ],
    ],
    foot: "[m|5/8  2027-01-02 21:02  -rw-r--r--  214B]",
  },
  man: {
    title: "man sky",
    columns: [
      [
        {
          rows: [
            "SKY(1)         User Commands        SKY(1)",
            "",
            "[a|NAME]",
            "       sky - say what is up tonight",
            "",
            "[a|SYNOPSIS]",
            "       [a|sky] [[a|-m] [g|hour]]",
            "",
            "[a|OPTIONS]",
            "       [a|-m] [g|hour]",
            "              Show the moon at that [g|hour].",
          ],
        },
      ],
    ],
    foot: "[m|Manual page sky(1) line 1]",
  },
  grep: {
    title: "grep -rn sky",
    columns: [
      [
        {
          rows: [
            "[g|❯] [f|grep] -rn sky",
            "[k|src/sky.ts][m|:][g|3][m|:]const [a|sky] = paint(21);",
            "[k|src/sky.ts][m|:][g|9][m|:]show([a|sky]);",
            "[k|notes.txt][m|:][g|2][m|:]The [a|sky] is dark after nine",
            '[k|maps/west.json][m|:][g|14][m|:]"[a|sky]"',
            "[g|❯] ",
          ],
        },
      ],
    ],
  },
  idle: {
    title: "sky.py - IDLE",
    columns: [
      [
        {
          rows: [
            "[k|import] math",
            "",
            "[m|# How high the comet is]",
            "[k|class] [f|Comet]:",
            "    [k|def] [f|height](self, hour):",
            '        [s|"""In degrees, after nine."""]',
            "        [k|return] [n|12] * math.sin(hour / [n|3])",
            "",
            "[k|print](Comet().height([n|21]))",
          ],
        },
      ],
    ],
    foot: "[m|Ln: 7  Col: 0]",
  },
  ghostwriter: {
    title: "walk.md - ghostwriter",
    columns: [
      [
        {
          title: "walk.md",
          on: true,
          rows: [
            "[a|# Evening walk]",
            "",
            "Bring a [n|**coat**], it",
            "gets cold.",
            "",
            "[m|-] Dessert, for Ada",
            "[m|-] The [s|`telescope`]",
            "",
            "[m|>] [s|Look west.]",
          ],
        },
      ],
      [
        {
          title: "Preview",
          rows: [
            "[a|Evening walk]",
            "",
            "Bring a coat, it",
            "gets cold.",
            "",
            "• Dessert, for Ada",
            "• The [s|telescope]",
            "",
            "[m|│] [s|Look west.]",
          ],
        },
      ],
    ],
    foot: "[m|18 words]",
  },
  halloy: {
    title: "Halloy",
    columns: [
      [{ rows: ["[a|sky.example]", "> #sky", "#maps", "ada"] }],
      [
        {
          title: "#sky",
          on: true,
          rows: [
            "[m|Tonight: the comet]",
            "",
            "[m|21:02] [a|ada]  Look west",
            "[m|21:03] [n|kim]  Coats on",
            "[m|21:03] [w|lou]  [f|sky.example]",
            "[m|21:04 ⟶ sam joined]",
          ],
        },
      ],
    ],
    boxed: true,
    foot: "[m|Send message...]",
  },
  powershell: {
    title: "pwsh",
    columns: [
      [
        {
          rows: [
            "PS ~/sky> [f|Get-ChildItem] [m|-File]",
            "",
            "[a|UnixMode     LastWriteTime   Size Name]",
            "[a|--------     -------------   ---- ----]",
            "-rw-r--r--  1/2/2027 21:02    214 sky.ts",
            "-rwxr-xr-x  1/2/2027 20:40     90 [g|backup.sh]",
            "",
            "PS ~/sky> [k|if] ([w|$late]) { [f|Write-Host] [s|'Look west'] }",
            "Look west",
            "PS ~/sky> [f|git] [m|status]",
          ],
        },
      ],
    ],
  },
  "oh-my-posh": {
    title: "zsh",
    columns: [
      [
        {
          rows: [
            "[a|~/projects/sky] [w|main*]",
            "[g|❯] npm test",
            "[g|✓] the moon is up",
            "[e|✗] the comet is up",
            "",
            "[a|~/projects/sky] [w|main*]",
            "[e|❯] cd maps",
            "",
            "[a|~/projects/sky/maps] [w|main*]",
            "[g|❯] ",
          ],
        },
      ],
    ],
  },
  lnav: {
    title: "lnav sky.log",
    columns: [
      [
        {
          rows: [
            "[a|sky.log]   [m|LOG   3 of 6]",
            "21:02:11 [f|INFO]  Looking west",
            "21:02:40 [f|INFO]  Moon found at [n|31] degrees",
            "> 21:03:05 WARN  Clouds from [s|the sea]",
            "[e|21:03:52 ERROR Comet lost]",
            "21:04:10 [f|INFO]  Trying again in [n|5] s",
            "21:04:15 [f|INFO]  Comet found",
          ],
        },
      ],
    ],
    foot: "[a|L3]  50%   [e|1 error]  [w|1 warning]   [m|?:View Help]",
  },
  "process-compose": {
    title: "process-compose",
    columns: [
      [
        {
          title: "Processes",
          on: true,
          rows: [
            "[a|PID    NAME      STATUS     AGE]",
            "> 4102   web       Running    12m",
            "4108   worker    Running    12m",
            "[g|4090   migrate   Completed  12m]",
            "[m|-      mail      Pending    -]",
          ],
        },
        {
          title: "web",
          rows: [
            "[m|21:04] [f|GET] /tonight [g|200]",
            "[m|21:04] [f|GET] /map [g|200]",
          ],
        },
      ],
    ],
    boxed: true,
    foot: "[a|F4] Full  [a|F7] Start  [a|F9] Stop  [a|F10] Quit",
  },
  lxterminal: {
    title: "ada@home: ~/projects/sky",
    columns: [[{ rows: ["[m|File   Edit   Tabs   Help]", "", ...shell] }]],
  },
  openscad: {
    title: "lamp.scad - OpenSCAD",
    columns: [
      [
        {
          title: "Editor",
          on: true,
          rows: [
            "[k|difference]() {",
            "  [f|cube]([n|20]);",
            "  [f|translate]([[n|3], [n|3], [n|3]])",
            "    [f|cube]([[n|14], [n|20], [n|14]]);",
            "}",
            "[m|// a box for the lamp]",
          ],
        },
      ],
      [
        {
          title: "3D view",
          rows: [
            "",
            "   [a|╱‾‾‾‾‾‾╱│]",
            "  [a|┌──────┐ │]",
            "  [a|│] [n|┌──┐] [a|│ │]",
            "  [a|│] [n|└──┘] [a|│╱]",
            "  [a|└──────┘]",
          ],
        },
      ],
    ],
    boxed: true,
    foot: "[m|Viewport: distance = 140.00]",
  },
  kicad: {
    title: "moon-lamp - KiCad",
    columns: [
      [
        {
          title: "Board",
          on: true,
          rows: [
            "[w|┌──────────────────┐]",
            "[w|│] [e|●━━━━━━┓]   ┌────┐[w|│]",
            "[w|│]        [e|┗━━●]│ U1 │[w|│]",
            "[w|│] [f|●━━━━━━━━━●]│    │[w|│]",
            "[w|│]   R1  [g|▪▪]  └────┘[w|│]",
            "[w|└──────────────────┘]",
          ],
        },
      ],
      [
        {
          title: "Layers",
          rows: [
            "[e|■] F.Cu",
            "[f|■] B.Cu",
            "> ■ F.Silkscreen",
            "[g|■] F.Mask",
            "[w|■] Edge.Cuts",
          ],
        },
      ],
    ],
    boxed: true,
    foot: "[m|Pads 24   Vias 3   Nets 9   Unrouted 0]",
  },
  krita: {
    title: "moon.kra - Krita",
    columns: [
      [
        {
          rows: [
            "[m|File  Edit  Layer]",
            "",
            "  [w|✦]        [a|☾]",
            "      [f|·]",
            "           [w|✦]",
            "   [f|·]",
            "[g|▁▂▃▂▁▂▃▅▃▂▁▂▃]",
          ],
        },
      ],
      [
        {
          title: "Layers",
          on: true,
          rows: ["> Moon      100%", "Trees      100%", "Sky        100%"],
        },
        { title: "Brushes", rows: ["Ink", "Pencil", "Wet paint"] },
      ],
    ],
    boxed: true,
    foot: "[m|2048 x 1536   RGB/Alpha   100%]",
  },
  copyq: {
    title: "CopyQ",
    columns: [
      [
        {
          rows: [
            "[m|File  Edit  Item  Tabs  Help]",
            "",
            "> 1  Look west, above the trees",
            "[m|2]  sky.example/tonight",
            "[m|3]  Half past nine, by the river",
            "[m|4]  const sky = paint(21);",
            "[m|5]  Return the books",
          ],
        },
      ],
    ],
    foot: "[a|comet]   [m|Find]",
  },
  foliate: {
    title: "River songs - Foliate",
    columns: [
      [{ rows: ["The bridge", "> Night walk", "Half past six", "Dusk"] }],
      [
        {
          rows: [
            "Night walk",
            "",
            "The river was loud that",
            "evening, and the moon had",
            "not yet come up over the",
            "trees. Ada had drawn [f|a map].",
            "",
            "[m|Loc. 42 of 310]",
          ],
        },
      ],
    ],
  },
  sioyek: {
    title: "sioyek - sky-guide.pdf",
    columns: [
      [
        {
          rows: [
            "[a|2. Finding the comet]",
            "",
            "Wait until the last light is gone, then",
            "look west, above the trees. It moves a",
            "little every night, as [f|figure 3] shows.",
            "",
            "> look west",
            "[m|Search: 2 results]",
          ],
        },
      ],
    ],
    foot: "Page 12 / 48   [m|Finding the comet]",
  },
  imv: {
    title: "imv - [1/3] moon.png",
    columns: [
      [
        {
          rows: [
            "",
            "     [w|✦]               [f|·]",
            "                [a|☾]",
            "  [f|·]                       [w|✦]",
            "           [w|✦]",
            "                    [f|·]",
            "[g|▁▂▃▂▁▁▂▃▅▃▂▁▁▂▃▂▁▂▃▅▆▅▃▂▁▂▃▂▁▁▂▃▂▁]",
          ],
        },
      ],
    ],
    foot: "[1/3] [1920x1080] [100%] moon.png",
  },
  mangohud: {
    title: "MangoHud",
    columns: [
      [
        {
          rows: [
            "[g|GPU]      41%   58°C",
            "[f|CPU]      23%   61°C",
            "[n|VRAM]    3.1 GiB",
            "[w|RAM]     8.4 GiB",
            "[a|Vulkan]  [g|144] FPS   6.9 ms",
            "",
            "Frametime",
            "[g|▁▁▂▁▁▁▂▁▁▃▁▁▁▂▁▁▁▂▁▁]",
          ],
        },
      ],
    ],
  },
  swayosd: {
    title: "SwayOSD",
    columns: [
      [
        {
          rows: [
            "",
            "",
            "  ♪   [a|━━━━━━━━━━━━]────────   60%",
            "",
            "",
            "  ☀   [a|━━━━━━━━━━━━━━━━]────   80%",
          ],
        },
      ],
    ],
  },
  openbox: {
    title: "sky.ts",
    columns: [
      [{ title: "sky.ts", on: true, rows: [code[0], "", ...code.slice(8)] }],
      [
        {
          title: "Openbox",
          rows: ["> Terminal", "Files", "Web browser", "", "[m|Log out]"],
        },
      ],
    ],
    boxed: true,
  },
  sniffnet: {
    title: "Sniffnet",
    columns: [
      [
        {
          title: "Traffic rate",
          on: true,
          rows: [
            "[a|▁▂▄▆█▇▅▃▂▃▅▆▄▂]",
            "[n|▁▁▂▃▃▂▂▁▁▂▂▃▂▁]",
            "",
            "[a|■] Incoming  42 MB",
            "[n|■] Outgoing   6 MB",
          ],
        },
      ],
      [
        {
          title: "Hosts",
          rows: [
            "> sky.example",
            "maps.example",
            "[w|★] music.example",
            "",
            "[m|3 of 18]",
          ],
        },
      ],
    ],
    boxed: true,
    foot: "[m|enp2s0   no filters   21:04]",
  },
  kakoune: {
    title: "kak sky.ts",
    columns: [[{ rows: numbered }]],
    foot: "sky.ts 1:1   [a|1 sel]   [m|client0@sky]",
  },
  qutebrowser: {
    title: "Sky tonight - qutebrowser",
    columns: [
      [
        {
          rows: [
            "1: Sky tonight   [m|2: Moon   3: Map]",
            "",
            ":open sky",
            "> Sky guide     sky.example/guide",
            "Sky tonight   sky.example/tonight",
            "Skylines      lines.example",
          ],
        },
      ],
    ],
    foot: "[g|https://sky.example/tonight]   [m|top  1/3]",
  },
  ranger: {
    title: "ranger",
    columns: [
      [{ rows: ["> [a|projects]", "pictures", "music"] }],
      [
        {
          rows: [
            "[a|src]           2",
            "[a|themes]        5",
            "> sky.ts    214 B",
            "[g|build.sh]   90 B",
            "[w|moon.png]   48 K",
          ],
        },
      ],
    ],
    foot: "[a|-rw-r--r--] ada  Jan  2 21:02   3/5",
  },
  television: {
    title: "tv files",
    columns: [
      [
        {
          title: "Results",
          on: true,
          rows: [
            "sky",
            "",
            "> src/[a|sky].ts",
            "maps/[a|sky].json",
            "[a|sky]line.md",
          ],
        },
      ],
      [{ title: "src/sky.ts", rows: [code[0], "", code[8], code[9]] }],
    ],
    boxed: true,
    foot: "[a|files]   [m|3 / 128]",
  },
  tig: {
    title: "tig",
    columns: [
      [
        {
          rows: [
            "> 21:02 Ada  o (main) Darker after nine",
            "[n|20:40] Kim  o [w|<v1.2>] Draw the moon",
            "[n|19:12] Ada  o Add the comet",
            "[n|18:30] Kim  o Start with the stars",
          ],
        },
      ],
    ],
    foot: "[a|(main) 8f2c1d0 - commit 1 of 4     100%]",
  },
  dircolors: {
    title: "ls -l",
    columns: [
      [
        {
          rows: [
            "[g|❯] [f|ls] -l",
            "drwxr-xr-x  ada  Jan  2  [a|maps]",
            "lrwxrwxrwx  ada  Jan  2  [f|now] -> [a|maps]",
            "-rwxr-xr-x  ada  Jan  2  [g|backup.sh]",
            "-rw-r--r--  ada  Jan  1  notes.txt",
            "-rw-r--r--  ada  Jan  1  [n|moon.png]",
            "-rw-r--r--  ada  Dec 31  [e|photos.zip]",
            "[g|❯] ",
          ],
        },
      ],
    ],
  },
  glow: {
    title: "glow walk.md",
    columns: [
      [
        {
          rows: [
            "> Evening walk",
            "",
            "Bring a coat, it gets cold by the river.",
            "",
            "[a|## What to bring]",
            "",
            "• Dessert, for Ada",
            "• The telescope",
            "",
            "[m|│ Look west, above the trees.]",
            "",
            "See the [f|map] at [f|sky.example/map]",
          ],
        },
      ],
    ],
  },
  presenterm: {
    title: "presenterm sky.md",
    columns: [
      [
        {
          rows: [
            "",
            "            [a|The sky tonight]",
            "",
            "[f|▓▓▓ What is up]",
            "",
            "• The comet, from half past nine",
            "• The moon, until ten",
            "",
            "[m|▍ Look west, above the trees.]",
          ],
        },
      ],
    ],
    foot: "                              [m|2 / 9]",
  },
  taskwarrior: {
    title: "task next",
    columns: [
      [
        {
          rows: [
            "[a|ID  Due   Description             Urg]",
            "> 2         Draw the moon           11.2",
            "[e|1   -1d   Return the books        9.8]",
            "[w|4   1d    Bring dessert           6.1]",
            "3   5d    Charge the telescope    4.0",
            "[m|5         Sort the photos         1.8]",
            "",
            "[m|5 tasks]",
          ],
        },
      ],
    ],
  },
  aerc: {
    title: "aerc",
    columns: [
      [{ rows: ["> INBOX  2", "Archive", "Drafts", "Sent"] }],
      [
        {
          rows: [
            "> Ada       Dessert is on us",
            "[a|Sky club  The comet tonight]",
            "[m|Kim       Re: The bridge]",
            "[w|Library   Two books are due]",
          ],
        },
      ],
    ],
    foot: "[m|home | INBOX  4 messages, 2 unread]",
  },
  newsboat: {
    title: "newsboat",
    columns: [
      [
        {
          rows: [
            "[a|Newsboat - Articles in 'Sky club']",
            "",
            "> 1 N  Jan 02  The comet tonight",
            "2 N  Jan 01  Where to look in January",
            "[m|3    Dec 28  A year of moons]",
            "[m|4    Dec 21  The longest night]",
          ],
        },
      ],
    ],
    foot: "[a|q]:Quit  [a|ENTER]:Open  [a|s]:Save  [a|r]:Reload",
  },
  ncspot: {
    title: "ncspot",
    columns: [
      [
        {
          rows: [
            "[a|Queue]   [m|Search   Library]",
            "",
            "> ▶ Night walk      The Lanterns  3:20",
            "Half past six     The Lanterns  2:58",
            "Dusk              Ada & Kim     4:11",
          ],
        },
      ],
    ],
    foot: "[a|━━━━━━━━━━]──────────   Night walk   1:42",
  },
  rmpc: {
    title: "rmpc",
    columns: [
      [
        {
          title: "Night walk",
          rows: [
            "The Lanterns - River songs",
            "[a|━━━━━━━━━━]────────── 1:42/3:20",
          ],
        },
        {
          title: "Queue",
          on: true,
          rows: [
            "> The Lanterns   Night walk      3:20",
            "The Lanterns   Half past six   2:58",
            "Ada & Kim      Dusk            4:11",
          ],
        },
      ],
    ],
    boxed: true,
  },
  cmus: {
    title: "cmus",
    columns: [
      [
        {
          title: "Artist",
          rows: ["> The Lanterns", "[f|River songs]", "Ada & Kim"],
        },
      ],
      [
        {
          title: "Track",
          on: true,
          rows: [
            "> 01 Night walk   03:20",
            "02 Half past six 02:58",
            "03 The bridge   02:41",
          ],
        },
      ],
    ],
    boxed: true,
    foot: "[a|>] 01:42 / 03:20 - 10:12   [m|artist from library]",
  },
  wofi: {
    title: "Wofi",
    columns: [
      [
        {
          on: true,
          rows: ["sky", "", "> Sky Guide", "Skylines", "Night Sky"],
        },
      ],
    ],
    boxed: true,
  },
  polybar: {
    title: "Polybar",
    columns: [
      [
        {
          rows: [
            "[a|I]  II  [m|III]  [m|·]  sky.ts",
            "",
            "[a|RAM] 41%  [a|CPU] 7%  [m|·]  [a|us]  [m|·]  21:04",
          ],
        },
      ],
    ],
  },
  bspwm: { ...tiles, title: "bspwm" },
  swaylock: {
    title: "swaylock",
    columns: [
      [
        {
          rows: [
            "",
            "",
            "",
            "                 [a|╭────────╮]",
            "                 [a|│]  21:04 [a|│]",
            "                 [a|│]  ••••  [a|│]",
            "                 [a|╰────────╯]",
          ],
        },
      ],
    ],
  },
  qt6ct: {
    title: "Qt6 Settings",
    columns: [
      [
        {
          title: "Appearance",
          on: true,
          rows: [
            "Style         Fusion",
            "Color scheme  [a|This theme]",
            "Dialogs       Default",
            "",
            "[m|Preview]",
            "> Chosen row",
            "A row",
            "[m|A row that is off]",
          ],
        },
      ],
    ],
    boxed: true,
    foot: "[a|OK]   Cancel   Apply",
  },
  mpv: {
    title: "comet.mkv - mpv",
    columns: [
      [
        {
          rows: [
            "Look west",
            "",
            "",
            "",
            "",
            "comet.mkv",
            "[a|▶]  01:42  [a|━━━━━━━━]──────────  -03:20",
          ],
        },
      ],
    ],
  },
  kate: {
    title: "sky.ts — Kate",
    columns: [[{ rows: numbered }]],
    foot: "[m|1:1   INSERT   Soft Tabs: 2   UTF-8]",
  },
  coteditor: {
    title: "sky.ts",
    columns: [[{ rows: numbered }]],
    foot: "[m|Lines: 10   Characters: 214]",
  },
  qtcreator: {
    title: "sky.ts - Qt Creator",
    columns: [[{ rows: numbered }]],
    foot: "[m|1 Issues   2 Search Results   3 Output]",
  },
  "gnome-builder": {
    title: "Builder",
    columns: [[{ rows: numbered }]],
    foot: "[m|Ln 1, Col 1   Spaces: 2   TypeScript]",
  },
  mousepad: {
    title: "sky.ts - Mousepad",
    columns: [[{ rows: numbered }]],
    foot: "[m|TypeScript   Line: 1 Column: 0]",
  },
  xed: {
    title: "sky.ts",
    columns: [[{ rows: numbered }]],
    foot: "[m|TypeScript   Spaces: 2   Ln 1, Col 1]",
  },
  godot: {
    title: "sky.gd - sky - Godot Engine",
    columns: [
      [{ rows: ["> sky.gd", "moon.gd", "", "[m|Methods]", "_ready", "paint"] }],
      [
        {
          rows: [
            "[m| 1]  [k|extends] [f|Node2D]",
            "[m| 2]",
            "[m| 3]  [a|@export] [k|var] hour := [n|21]",
            "[m| 4]",
            "[m| 5]  [k|func] [f|_ready]():",
            "[m| 6]      [m|# Darker after nine]",
            "[m| 7]      [k|if] hour > [n|20]:",
            '[m| 8]          [f|print]([s|"Dusk"])',
          ],
        },
      ],
    ],
    foot: "Output   Debugger   Audio   Animation",
  },
  terminator: {
    title: "ada@home: ~/projects/sky",
    columns: [
      [
        {
          title: "~/projects/sky",
          on: true,
          rows: [
            "[g|❯] [f|ls]",
            "[a|src]  sky.ts",
            "[g|❯] [f|npm] test",
            "[g|✓] the moon is up",
            "[e|✗] the comet is up",
            "[g|❯]",
          ],
        },
      ],
      [
        { title: "~/projects/web", rows: ["[g|ready] on 3000"] },
        { title: "~", rows: ["[g|❯] [f|cat] notes", "Look west."] },
      ],
    ],
    boxed: true,
  },
  qterminal: {
    title: "QTerminal",
    columns: [[{ rows: ["[a|Shell No. 1]   [m|Shell No. 2]", "", ...shell] }]],
  },
  tabby: {
    title: "Tabby",
    columns: [[{ rows: ["[a|1  sky]   [m|2  web]   [m|+]", "", ...shell] }]],
  },
  putty: {
    title: "sky.example - PuTTY",
    columns: [
      [
        {
          rows: [
            "login as: ada",
            "ada@sky.example's password:",
            "Last login: Sat Jan  2 21:02",
            "[g|ada@sky]:[a|~]$ ls",
            "[a|maps]  [a|photos]  notes.txt  [g|backup.sh]",
            "[g|ada@sky]:[a|~]$ tail -2 notes.txt",
            "The comet is up at half past nine.",
            "Look west.",
            "[g|ada@sky]:[a|~]$ ",
          ],
        },
      ],
    ],
  },
  "microsoft-edge": {
    title: "Sky tonight",
    columns: [
      [
        {
          rows: [
            "[a|Sky tonight  ×]   [m|Moon  ×]   [m|+]",
            "",
            "←  →  ⟳   [m|sky.example/tonight]",
            "",
            "[m|Favorites:]  Sky   Moon   Weather",
          ],
        },
        { rows: ["New tab", "", "[m|Search the web]"] },
      ],
    ],
    boxed: true,
  },
  mutt: {
    title: "mutt",
    columns: [
      [
        {
          rows: [
            "> 1 N  Jan 02  Ada       Dessert is on us",
            "[a|2 N  Jan 02  Sky club  The comet tonight]",
            "3    Jan 01  Kim       Re: The bridge",
            "[w|4 !  Dec 31  Library   Two books are due]",
          ],
        },
      ],
    ],
    foot: "---Mutt: =inbox [Msgs:4 New:2]---",
  },
  typora: {
    title: "walk.md - Typora",
    columns: [
      [{ rows: ["Files", "> walk.md", "stars.md", "recipes.md"] }],
      [
        {
          rows: [
            "[a|Evening walk]",
            "",
            "Bring a coat, it gets cold",
            "by the river. See the [a|map].",
            "",
            "[m|▎ Look west, above the trees.]",
            "",
            "[g|☑] Ada brings dessert",
            "☐ Kim brings the telescope",
          ],
        },
      ],
    ],
    foot: "[m|32 words]",
  },
  alfred: {
    title: "Alfred",
    columns: [
      [
        {
          on: true,
          rows: [
            "sky",
            "",
            "> Sky Guide               ↩",
            "sky.ts                  ⌘2",
            "  [m|~/projects/sky]",
            "Search for 'sky'        ⌘3",
          ],
        },
      ],
    ],
    boxed: true,
  },
  "sumatra-pdf": {
    title: "stars.pdf - SumatraPDF",
    columns: [
      [
        {
          title: "Bookmarks",
          rows: ["> Evening", "Planets", "Comets", "Maps"],
        },
      ],
      [
        {
          title: "stars.pdf",
          on: true,
          rows: [
            "Page: 3 / 48",
            "",
            ...letter.slice(0, 1),
            "",
            "The comet should be up",
            "around half past nine.",
            "Look west.",
          ],
        },
      ],
    ],
    boxed: true,
  },
  calibre: {
    title: "calibre",
    columns: [
      [
        {
          rows: [
            "Authors  [m|12]",
            "Languages  [m|3]",
            "Series  [m|5]",
            "Tags  [m|21]",
          ],
        },
      ],
      [
        {
          rows: [
            "[a|Title              Author]",
            "> The Night Sky      A. Lind",
            "Comets             K. Oduya",
            "River Walks        M. Sato",
            "Bread and Salt     T. Berg",
          ],
        },
      ],
    ],
    foot: "[m|4 books, 1 selected]",
  },
  obs: {
    title: "OBS Studio",
    columns: [
      [
        { title: "Scenes", rows: ["> Telescope", "Talking", "Be right back"] },
        { title: "Sources", rows: ["Camera", "Star map", "Microphone"] },
      ],
      [
        {
          title: "Audio Mixer",
          rows: [
            "Microphone      [m|-12.4 dB]",
            "[g|━━━━━━━━━━][w|━━━]────",
            "Desktop         [m|-20.1 dB]",
            "[g|━━━━━━━]──────────",
          ],
        },
        {
          title: "Controls",
          rows: ["Start Streaming", "Start Recording", "Settings"],
        },
      ],
    ],
    boxed: true,
    foot: "[m|CPU: 1.2%   30.00 / 30.00 FPS]",
  },
  prismlauncher: {
    title: "Prism Launcher",
    columns: [
      [
        {
          title: "Instances",
          on: true,
          rows: ["> Sky islands", "With friends", "Building", "[m|Old world]"],
        },
      ],
      [
        {
          title: "Sky islands",
          rows: ["Launch", "Edit", "Folder", "", "[m|Played 21 h]"],
        },
      ],
    ],
    boxed: true,
  },
  textmate: {
    title: "sky.ts",
    columns: [
      [{ rows: ["sky", "> sky.ts", "moon.ts", "README.md"] }],
      [{ rows: numbered }],
    ],
    foot: "[m|Line: 1   TypeScript   Soft Tabs: 2]",
  },
  geany: {
    title: "sky.ts - Geany",
    columns: [
      [
        {
          title: "Symbols",
          rows: ["Functions", "  [a|paint]", "Variables", "  [a|sky]"],
        },
      ],
      [{ title: "sky.ts", on: true, rows: numbered }],
    ],
    foot: "[m|line: 1 / 10   col: 0   INS   SP   UTF-8   TypeScript]",
  },
  rio: {
    title: "~/projects/sky",
    columns: [[{ rows: ["[a|1 sky]   [m|2 web]", "", ...shell] }]],
  },
  mintty: {
    title: "~/projects/sky",
    columns: [
      [
        {
          rows: [
            "[g|ada@home] [n|MINGW64] [w|~/projects/sky] [a|(main)]",
            "$ ls",
            "[a|src/]  [a|themes/]  README.md  sky.ts",
            "",
            "[g|ada@home] [n|MINGW64] [w|~/projects/sky] [a|(main)]",
            "$ git status -s",
            " [e|M] sky.ts",
            "",
            "[g|ada@home] [n|MINGW64] [w|~/projects/sky] [a|(main)]",
            "$ ",
          ],
        },
      ],
    ],
  },
  nushell: {
    title: "nu",
    columns: [
      [
        {
          rows: [
            "[g|~/projects/sky]> [f|ls] [a||] [f|where] size [a|>] [n|1kb]",
            "[m|╭───┬───────────┬──────┬─────────╮]",
            "[m|│] # [m|│]   [g|name]    [m|│] [g|type] [m|│]  [g|size]   [m|│]",
            "[m|├───┼───────────┼──────┼─────────┤]",
            "[m|│] 0 [m|│] README.md [m|│] file [m|│] [n|2.1 kB]  [m|│]",
            "[m|│] 1 [m|│] sky.ts    [m|│] file [m|│] [n|4.8 kB]  [m|│]",
            "[m|╰───┴───────────┴──────┴─────────╯]",
            "[g|~/projects/sky]> [f|echo] [s|'clear']",
            "clear",
          ],
        },
      ],
    ],
  },
  "zsh-syntax-highlighting": {
    title: "zsh",
    columns: [
      [
        {
          rows: [
            "% [f|ls] [n|-l] src",
            "moon.ts  sky.ts  stars",
            "% [k|if] [f|test] [n|-d] stars; [k|then] [f|echo] [s|'clear']; [k|fi]",
            "clear",
            "% [e|gti] status",
            "zsh: command not found: gti",
            '% [f|git] commit [n|-m] [s|"Darker after nine"]',
          ],
        },
      ],
    ],
  },
  superfile: {
    title: "superfile",
    columns: [
      [{ title: "Places", rows: ["Home", "[a|Projects]", "Music"] }],
      [
        {
          title: "sky",
          on: true,
          rows: ["[a|src]", "[a|themes]", "> sky.ts", "moon.ts", "README.md"],
        },
        {
          title: "Metadata",
          rows: ["Name  sky.ts", "Size  [n|4.8 kB]", "Date  Sat 21:02"],
        },
      ],
    ],
    boxed: true,
  },
  broot: {
    title: "broot",
    columns: [
      [
        {
          rows: [
            "~/projects/sky",
            "[m|├──][a|src]",
            "[m|│  ├──]moon.ts",
            "[m|│  └──]sky.ts",
            "[m|├──][a|tests]",
            "[m|│  └──]sky.test.ts",
            "[m|├──][a|themes]",
            "[m|│  └──4 unlisted]",
            "> └──README.md",
          ],
        },
      ],
    ],
    foot: "Hit [a|enter] to open, [a|?] for help",
  },
  "midnight-commander": {
    title: "mc [ada@home]:~/projects/sky",
    columns: [
      [
        {
          title: "~/projects/sky",
          on: true,
          rows: [
            "/..",
            "[a|/src]",
            "[a|/themes]",
            "> sky.ts",
            "moon.ts",
            "README.md",
          ],
        },
      ],
      [
        {
          title: "~/Pictures",
          rows: ["/..", "[a|/comet]", "[a|/moon]", "night.png", "dusk.png"],
        },
      ],
    ],
    boxed: true,
    foot: "1[a|Help]  3[a|View]  4[a|Edit]  5[a|Copy]  6[a|Move]  8[a|Delete]  10[a|Quit]",
  },
  atuin: {
    title: "atuin",
    columns: [
      [
        {
          rows: [
            "[a|Atuin]                 [m|<esc>: exit, <tab>: edit]",
            "",
            "[g|12ms]   [m|4d ago]  npm run build",
            "[g|48s]    [m|2d ago]  npm test",
            "[e|3ms]    [m|1d ago]  gti status",
            "[g|9ms]    [m|3h ago]  git status",
            "> 21ms   2m ago  git commit -m Darker",
          ],
        },
        { on: true, rows: ["[ GLOBAL ] git"] },
      ],
    ],
    boxed: true,
  },
  bottom: {
    title: "btm",
    columns: [
      [
        {
          title: "CPU",
          on: true,
          rows: [
            "[a|      ╭╮    ╭─╮]",
            "[a|  ╭───╯╰────╯ ╰──]",
            "[n|──╯]",
            "AVG  [a|18%]",
          ],
        },
        {
          title: "Network",
          rows: ["RX: [g|4.2 MB/s]", "TX: [a|310 KB/s]"],
        },
      ],
      [
        {
          title: "Memory",
          rows: ["RAM: [a|42%]  6.6/15.5 GB", "SWP: [w|3%]   0.1/4.0 GB"],
        },
        {
          title: "Processes",
          rows: [
            "[a|PID    Name      CPU%]",
            "> 2114   node       9.1",
            "1873   firefox    4.0",
            "1101   zsh        0.1",
          ],
        },
      ],
    ],
    boxed: true,
  },
  "gh-dash": {
    title: "gh dash",
    columns: [
      [
        {
          title: "My pull requests",
          on: true,
          rows: [
            "> #42  Darker after nine      ✓",
            "#40  Show the comet         [g|✓]",
            "#38  Count the stars        [e|✗]",
            "[m|#31  Draft: a moon map      -]",
          ],
        },
        {
          title: "#42  Darker after nine",
          rows: [
            "[g|Open]  [m|main ← darker]   [g|+12] [e|-4]",
            "",
            "The sky stayed at dusk until midnight.",
          ],
        },
      ],
    ],
    boxed: true,
  },
  lsd: {
    title: "lsd -l --tree",
    columns: [
      [
        {
          rows: [
            "[g|r][w|w][e|x]  [w|ada]  [m|staff]     [m|-]   [g|21:04]  [a|sky]",
            "[g|r][w|w][e|x]  [w|ada]  [m|staff]     [m|-]   [g|21:04]  [m|├──] [a|src]",
            "[g|r][w|w][m|-]  [w|ada]  [m|staff]  [n|4.8 KB]  [g|21:02]  [m|│  ├──] sky.ts",
            "[g|r][w|w][m|-]  [w|ada]  [m|staff]  [n|1.2 KB]  [a|Fri]    [m|│  └──] moon.ts",
            "[g|r][w|w][e|x]  [w|ada]  [m|staff]  [w|82 KB]   [a|Thu]    [m|├──] build.sh",
            "[g|r][w|w][m|-]  [w|ada]  [m|staff]  [n|2.1 KB]  [m|2 May]  [m|└──] README.md",
          ],
        },
      ],
    ],
  },
  posting: {
    title: "Posting",
    columns: [
      [
        {
          title: "Collection",
          rows: [
            "sky",
            "> GET  tonight",
            "GET  moon",
            "[w|POST] watch",
            "[e|DEL]  watch",
          ],
        },
      ],
      [
        { title: "Request", rows: ["[g|GET] https://sky.example/tonight"] },
        {
          title: "Response  200 OK",
          on: true,
          rows: [
            "{",
            '  [a|"dusk"]: [s|"20:41"],',
            '  [a|"comet"]: [k|true],',
            '  [a|"stars"]: [n|4812]',
            "}",
          ],
        },
      ],
    ],
    boxed: true,
    foot: "[a|^j] Send  [a|^s] Save  [a|^p] Commands",
  },
  neomutt: {
    title: "neomutt",
    columns: [
      [
        {
          rows: [
            "> 1 N  Sat  Ada       Dessert is on us",
            "[a|2 N  Sat  Sky club  The comet tonight]",
            "3    Fri  Kim       Re: The bridge",
            "[w|4 !  Thu  Library   Two books are due]",
            "",
            "",
            "[m|From:] [a|Ada]",
            "[m|Subject:] [a|Dessert is on us]",
            "",
            ...letter.slice(7),
          ],
        },
      ],
    ],
    foot: "---NeoMutt: Inbox [Msgs:14 New:2]---",
  },
  "spotify-player": {
    title: "spotify_player",
    columns: [
      [
        {
          title: "Playback",
          rows: [
            "[a|▶ Night walk]",
            "The Lanterns",
            "[m|River songs]",
            "[a|━━━━━━━━━━]────────── 1:42/3:20",
          ],
        },
        {
          title: "Library",
          on: true,
          rows: [
            "> Night walk     The Lanterns   3:20",
            "Half past six   The Lanterns   2:58",
            "Dusk            Ada & Kim      4:11",
          ],
        },
      ],
    ],
    boxed: true,
  },
  fuzzel: {
    title: "Fuzzel",
    columns: [
      [
        {
          on: true,
          rows: [
            "[a|>] fi",
            "",
            "> Firefox",
            "[a|Fi]les",
            "[a|Fi]sh",
            "Con[a|fi]guration",
          ],
        },
      ],
    ],
    boxed: true,
  },
  mako: {
    title: "mako",
    columns: [
      [
        {
          title: "Battery is low",
          on: true,
          rows: ["[e|5% left. Plug it in soon.]"],
        },
        { title: "Ada", rows: ["Dessert is on us, right?"] },
        { title: "Volume", rows: ["[m|42%]"] },
      ],
    ],
    boxed: true,
  },
  swaync: {
    title: "Notifications",
    columns: [
      [
        {
          rows: [
            "Notifications          [a|Clear All]",
            "Do Not Disturb               [m|off]",
          ],
        },
        { title: "Ada", rows: ["Dessert is on us, right?", "[m|2 min ago]"] },
        {
          title: "Battery is low",
          rows: ["5% left. Plug it in soon.", "[m|Now]"],
        },
      ],
    ],
    boxed: true,
  },
  "notepad-plus-plus": {
    title: "sky.ts - Notepad++",
    columns: [[{ rows: ["[a|sky.ts]   [m|moon.ts]", "", ...numbered] }]],
    foot: "[m|TypeScript file   length : 214   Ln : 1   Col : 1]",
  },
  xcode: {
    title: "sky — Sky.swift",
    columns: [
      [
        {
          rows: ["sky", "  [a|Sky.swift]", "  Moon.swift", "  Assets", "Tests"],
        },
      ],
      [
        {
          rows: [
            "[m|// Colors for the evening]",
            "[k|import] SwiftUI",
            "",
            "[k|struct] [n|Sky]: [n|View] {",
            "  [k|let] hour: [n|Int]",
            "",
            "  [k|var] body: [k|some] [n|View] {",
            '    [f|Text]([s|"Good evening"])',
            "      .[f|opacity](hour > [n|20] ? [n|1] : [n|0])",
            "  }",
            "}",
          ],
        },
      ],
    ],
  },
  emacs: {
    title: "sky.ts - GNU Emacs",
    columns: [[{ rows: [...code, "", "", "", ""] }]],
    foot: "-:--- [a|sky.ts]   All   L1   (TypeScript)",
  },
  codex: {
    title: "codex",
    columns: [
      [
        {
          rows: [
            "[a|>_] OpenAI Codex",
            "[m|directory: ~/projects/sky]",
            "",
            "[m|›] make the sky darker after nine",
            "",
            "[m|•] Edited sky.ts [g|(+1] [e|-1)]",
            "[e|  5 -  if (hour > 20) return dusk;]",
            "[g|  5 +  if (hour > 21) return night;]",
            "",
            "[m|•] The sky is darker after nine now.",
          ],
        },
        { on: true, rows: ["› [m|Ask Codex to do anything]"] },
      ],
    ],
  },
  pi: {
    title: "pi",
    columns: [
      [
        {
          rows: [
            "[a|pi]",
            "",
            "make the sky darker after nine",
            "",
            "edit [a|sky.ts]",
            "[e|-5   if (hour > 20) return dusk;]",
            "[g|+5   if (hour > 21) return night;]",
            "",
            "The sky is darker after nine now.",
          ],
        },
        { on: true, rows: ["[a|▏]"] },
      ],
    ],
    foot: "[m|~/projects/sky (main)]",
  },
  fzf: {
    title: "~/projects/sky",
    columns: [
      [
        {
          rows: [
            "[a|❯] sky",
            "[m|  4/18 ─────────────]",
            "> src/[a|sky].ts",
            "  src/night-[a|sky].ts",
            "  tests/[a|sky].test.ts",
            "  art/[a|sky].png",
          ],
        },
      ],
      [{ title: "src/sky.ts", rows: code }],
    ],
    boxed: true,
  },
  delta: {
    title: "git diff",
    columns: [
      [
        {
          rows: [
            "[a|sky.ts]",
            "[m|────────────────────────────────]",
            "[m| 3 ⋮  3 │]",
            "[m| 4 ⋮  4 │][k|export function] [f|paint](hour: [f|number]) {",
            "[e| 5 ⋮    │  if (hour > 20) return dusk;]",
            "[g|   ⋮  5 │  if (hour > 21) return night;]",
            '[m| 6 ⋮  6 │]  [k|return] [s|"#fbf1c7"];',
            "[m| 7 ⋮  7 │]}",
            "",
            "[a|moon.ts]",
            "[m|────────────────────────────────]",
            "[g|   ⋮  1 │export const moon = true;]",
          ],
        },
      ],
    ],
  },
  fish: {
    title: "fish",
    columns: [
      [
        {
          rows: [
            "[g|ada]@[a|home] [f|~/p/sky]> [f|ls] [n|-l] src",
            "moon.ts  sky.ts  stars",
            "[g|ada]@[a|home] [f|~/p/sky]> [k|if] [f|test] [n|-d] stars; [f|echo] [s|'clear']; [k|end]",
            "clear",
            "[g|ada]@[a|home] [f|~/p/sky]> [e|gti] status",
            "[m|fish: Unknown command: gti]",
            "[g|ada]@[a|home] [f|~/p/sky]> [f|git] com[m|mit -m 'Darker']",
          ],
        },
      ],
    ],
  },
  "xfce4-terminal": {
    title: "Terminal - ~/projects/sky",
    columns: [[{ rows: shell }]],
  },
  tilix: {
    title: "Tilix: ~/projects/sky",
    columns: [
      [{ title: "1: sky", on: true, rows: shell }],
      [
        {
          title: "2: web",
          rows: ["[g|ready] on port 3000", "[m|GET /moon 404]"],
        },
        { title: "3: notes", rows: ["[g|❯] [f|cat] notes", "Look west."] },
      ],
    ],
    boxed: true,
  },
  telegram: {
    title: "Telegram",
    columns: [
      [
        {
          rows: [
            "> Ada",
            "Saved Messages",
            "Sky watchers   [a|3]",
            "Moon club",
          ],
        },
      ],
      [
        {
          rows: [
            "[a|Ada]",
            "Is the comet up yet?        [m|21:02]",
            "",
            "[m|You]",
            "Yes, just above the trees   [m|21:04 ✓✓]",
            "",
            "[a|Ada]",
            "Coming out now              [m|21:05]",
          ],
        },
        { on: true, rows: ["[m|Write a message...]"] },
      ],
    ],
  },
  dunst: {
    title: "Dunst",
    columns: [
      [
        { title: "Volume", rows: ["[m|42%]"] },
        {
          title: "Ada",
          rows: ["Dessert is on us, right?", "[m|Messages, now]"],
        },
        {
          title: "Battery is low",
          on: true,
          rows: ["[e|5% left. Plug it in soon.]"],
        },
      ],
    ],
    boxed: true,
  },
  sway: { ...tiles, title: "Sway" },
  i3: { ...tiles, title: "i3" },
  zathura: {
    title: "stars.pdf",
    columns: [[{ rows: letter }]],
    foot: "stars.pdf                    [m|3/48]",
  },
  qbittorrent: {
    title: "qBittorrent",
    columns: [
      [
        {
          title: "Status",
          rows: ["> All (4)", "Downloading (1)", "Seeding (2)", "Stopped (1)"],
        },
      ],
      [
        {
          title: "Transfers",
          rows: [
            "> fedora-44.iso      62%  Downloading",
            "[a|debian-13.iso     100%  Seeding]",
            "[a|night-sky-maps    100%  Seeding]",
            "[m|moon-photos        8%  Stopped]",
          ],
        },
      ],
    ],
    foot: "[m|DHT: 312 nodes     ↓ 4.2 MiB/s   ↑ 1.1 MiB/s]",
  },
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
