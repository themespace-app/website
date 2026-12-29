/*
 * What the hub page's desktop does, without its looks. The rules are the
 * hub's own (themespace-app/hub, slice 14): grouping, looks and picks made
 * inside an app save at once; a theme picked in the hub waits to be accepted.
 */
export type Group = { id: number; apps: string[]; theme: string };
/** `away` is what the apps the hub doesn't have wear. */
type Board = { groups: Group[]; away: Record<string, string> };
export type Kind = "start" | "theme" | "together" | "apart" | "look";
type Step = Board & {
  kind: Kind;
  apps: string[];
  text: string;
  theme?: string;
};
export type Demo = {
  /** Oldest first. `at` is the one the desktop shows. */
  steps: Step[];
  at: number;
  /** Themes that show but aren't saved, by group. */
  waiting: Record<number, string>;
};

const away = { ghostty: "nord", vesktop: "orchid", btop: "rose-pine" };
/** Already has a step to undo, so History isn't empty. */
export const start: Demo = {
  steps: [
    {
      kind: "start",
      apps: [],
      text: "Start",
      groups: [
        { id: 1, apps: ["neovim"], theme: "tokyo-night" },
        { id: 2, apps: ["obsidian"], theme: "comfy" },
      ],
      away,
    },
    {
      kind: "together",
      apps: ["obsidian"],
      text: "joined Neovim",
      groups: [{ id: 1, apps: ["neovim", "obsidian"], theme: "tokyo-night" }],
      away,
    },
  ],
  at: 1,
  waiting: {},
};
export const looks: { name: string; sets: Omit<Group, "id">[] }[] = [
  {
    name: "Work",
    sets: [
      { apps: ["neovim", "ghostty", "btop"], theme: "nord" },
      { apps: ["obsidian", "vesktop"], theme: "comfy" },
    ],
  },
  {
    name: "Evening",
    sets: [
      {
        apps: ["neovim", "obsidian", "ghostty", "vesktop", "btop"],
        theme: "rose-pine",
      },
    ],
  },
  {
    name: "Weekend",
    sets: [
      { apps: ["neovim", "ghostty", "btop"], theme: "synthwave-84" },
      { apps: ["obsidian", "vesktop"], theme: "catppuccin" },
    ],
  },
];

export const board = (demo: Demo): Step => demo.steps[demo.at];
export const groupOf = (demo: Demo, app: string) =>
  board(demo).groups.find((group) => group.apps.includes(app));
export const groupTheme = (demo: Demo, group: Group) =>
  demo.waiting[group.id] ?? group.theme;
export function worn(demo: Demo, app: string) {
  const group = groupOf(demo, app);
  return group ? groupTheme(demo, group) : board(demo).away[app];
}

/** A new step takes the place of the ones that were undone. */
function save(demo: Demo, step: Step): Demo {
  return {
    steps: [...demo.steps.slice(0, demo.at + 1), step],
    at: demo.at + 1,
    waiting: Object.fromEntries(
      Object.entries(demo.waiting).filter(([id]) =>
        step.groups.some((group) => group.id === Number(id)),
      ),
    ),
  };
}
const nextId = (groups: Group[]) =>
  Math.max(0, ...groups.map((group) => group.id)) + 1;

/** Puts an app in a group, or on its own. An app from outside is added first. */
export function move(
  demo: Demo,
  app: string,
  to: number | undefined,
  names: (apps: string[]) => string,
): Demo {
  const { groups, away } = board(demo),
    from = groupOf(demo, app),
    target = groups.find((group) => group.id === to);
  if (from && (from === target || (!target && from.apps.length === 1)))
    return demo;
  const { [app]: own, ...others } = away;
  const rest = groups
    .map((group) => ({
      ...group,
      apps:
        group === target
          ? [...group.apps, app]
          : group.apps.filter((other) => other !== app),
    }))
    .filter((group) => group.apps.length);
  return save(demo, {
    kind: target || !from ? "together" : "apart",
    apps: [app],
    text: target
      ? `joined ${names(target.apps)}`
      : from
        ? `left ${names(from.apps.filter((other) => other !== app))}`
        : "added",
    away: others,
    groups: target
      ? rest
      : [
          ...rest,
          { id: nextId(groups), apps: [app], theme: from?.theme ?? own },
        ],
  });
}

/** Shows a theme on a group. It isn't saved until it's accepted. */
export function pick(demo: Demo, group: Group, theme: string): Demo {
  const { [group.id]: _, ...waiting } = demo.waiting;
  return {
    ...demo,
    waiting:
      theme === group.theme ? waiting : { ...waiting, [group.id]: theme },
  };
}
export const reject = (demo: Demo): Demo => ({ ...demo, waiting: {} });
export const accept = (demo: Demo): Demo =>
  board(demo)
    .groups.filter((group) => demo.waiting[group.id])
    .reduce((now, group) => wear(now, group, demo.waiting[group.id]), demo);
/** Saves a theme for a group, as picking one inside an app does. */
export function wear(demo: Demo, group: Group, theme: string): Demo {
  const { [group.id]: _, ...waiting } = demo.waiting;
  if (theme === group.theme) return { ...demo, waiting };
  const { groups, away } = board(demo);
  return save(
    { ...demo, waiting },
    {
      kind: "theme",
      apps: group.apps,
      text: "",
      theme,
      away,
      groups: groups.map((g) => (g.id === group.id ? { ...g, theme } : g)),
    },
  );
}

/** A look's groups, of the apps the hub has. It never adds one. */
const lookGroups = (demo: Demo, look: (typeof looks)[number]) =>
  look.sets
    .map((set) => ({ ...set, apps: set.apps.filter((a) => groupOf(demo, a)) }))
    .filter((set) => set.apps.length);
const same = (sets: Omit<Group, "id">[]) =>
  sets
    .map(({ apps, theme }) => `${theme}:${apps.toSorted().join()}`)
    .toSorted()
    .join("|");
export const lookIsOn = (demo: Demo, look: (typeof looks)[number]) =>
  !Object.keys(demo.waiting).length &&
  same(lookGroups(demo, look)) === same(board(demo).groups);
export function putOn(demo: Demo, look: (typeof looks)[number]): Demo {
  if (lookIsOn(demo, look)) return demo;
  const { groups, away } = board(demo);
  const first = nextId(groups);
  const made = lookGroups(demo, look).map((set, i) => ({
    ...set,
    id: first + i,
  }));
  return save(demo, {
    kind: "look",
    apps: made.flatMap((group) => group.apps),
    text: `Put on ${look.name}`,
    away,
    groups: made,
  });
}

/** To any step, before or after. */
export const goTo = (demo: Demo, at: number): Demo => ({
  ...demo,
  at: Math.max(0, Math.min(demo.steps.length - 1, at)),
  waiting: {},
});
