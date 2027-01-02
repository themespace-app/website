export const managers = ["npm", "pnpm", "yarn", "bun"] as const;
export type Manager = (typeof managers)[number];

const add = { pnpm: "pnpm add", yarn: "yarn add", bun: "bun add" },
  run = { pnpm: "pnpm exec", yarn: "yarn", bun: "bunx" };
const addLine = /^npm install (?=\S)/gm,
  runLine = /^npx (?=\S)/gm;

/** Whether it has something each of them says its own way. */
export const hasManagers = (code: string) =>
  code.search(addLine) >= 0 || code.search(runLine) >= 0;
/** The same steps for another one. Building a package from its source stays npm. */
export const withManager = (code: string, manager: Manager) =>
  manager === "npm"
    ? code
    : code
        .replace(addLine, `${add[manager]} `)
        .replace(runLine, `${run[manager]} `);
