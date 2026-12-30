/**
 * Follows the Developers page's steps in the real apps of core's `frameworks/apps`, then
 * picks a theme, in each of its modes. ThemeSpace itself is never asked: npx tsx scripts/check-steps.ts [id…]. Build core's packages first, or name
 * a built one with CORE.
 * The Rust ones are left to core, whose own guides are compiled.
 */
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  frameworks,
  modesOf,
  stepsFor,
  type Framework,
  type Mode,
} from "../lib/frameworks";

const core = join(
  process.env.CORE ?? fileURLToPath(new URL("../../core", import.meta.url)),
  "frameworks",
);
const { freePort, install, listen, pack, readApp, stopAll } = await import(
  join(core, "check.mjs")
);
const { chromium } = createRequire(join(core, "web/package.json"))(
  "playwright-core",
);

const app = `import Settings from "./Settings";
export default function App() {
  return <Settings />;
}`;
const html = (head: string, body: string) =>
  `<!doctype html><html lang="en"><head><meta charset="utf-8" /><title>Notebook</title>${head}</head><body>${body}</body></html>`;
/** What each app has besides the steps, and where its panel is. */
type Rest = {
  at?: string;
  files?: (steps: string[]) => Record<string, string>;
  /** Its own config, where a step says "the rest of your config". */
  config?: string;
  remove?: string[];
  build?: string;
  start?: string;
};
const paged: Rest = { at: "settings" },
  single: Rest = { files: () => ({ "src/App.tsx": app }) },
  preview = "npx vite preview --port $PORT --strictPort";
const rest: Record<string, Rest> = {
  react: single,
  vite: single,
  webpack: single,
  rsbuild: single,
  parcel: single,
  preact: single,
  "create-react-app": {
    files: () => ({
      "src/App.tsx": app,
      "tsconfig.json": `{ "compilerOptions": { "jsx": "react-jsx", "strict": true, "module": "esnext", "moduleResolution": "node", "esModuleInterop": true, "isolatedModules": true, "noEmit": true, "resolveJsonModule": true, "skipLibCheck": true, "lib": ["dom", "esnext"], "target": "es5", "allowJs": true }, "include": ["src"] }`,
    }),
  },
  electron: {
    files: () => ({
      "src/App.jsx": app,
    }),
    build: "npx vite build",
    start: preview,
  },
  next: paged,
  "react-router": {
    at: "settings",
    files: () => ({
      "app/routes.ts": `import { route } from "@react-router/dev/routes";
export default [route("settings", "routes/settings.tsx")];`,
    }),
    remove: ["app/routes/notes.tsx"],
  },
  tanstack: { at: "settings", remove: ["src/routes/index.tsx"] },
  remix: { at: "settings", remove: ["app/routes/_index.tsx"] },
  astro: {
    at: "settings",
    remove: ["src/pages/index.astro", "src/pages/notes.astro"],
  },
  gatsby: { at: "settings/", remove: ["src/app.js"] },
  docusaurus: {
    at: "settings",
    config: `title: "Notebook", url: "https://notebook.example", baseUrl: "/", presets: [["classic", { docs: false, blog: false }]],`,
    remove: ["src/pages/notes.js"],
  },
  waku: {
    at: "settings",
    remove: ["src/pages/index.tsx", "src/providers.tsx"],
  },
  vue: {
    files: () => ({
      "src/App.vue": `<script setup lang="ts">
import Settings from "./Settings.vue";
</script>
<template><Settings /></template>`,
    }),
  },
  nuxt: {
    at: "settings",
    files: () => ({
      "app/app.vue": "<template><NuxtPage /></template>",
      "app/pages/index.vue": "<template><p>Home</p></template>",
    }),
  },
  vitepress: {
    at: "settings",
    config: `title: "Notebook",`,
    remove: ["index.md"],
  },
  ionic: {
    files: () => ({
      "src/router.ts": `import { createRouter, createWebHistory } from "@ionic/vue-router";
import Settings from "./views/Settings.vue";
export default createRouter({ history: createWebHistory(), routes: [{ path: "/", component: Settings }] });`,
    }),
    remove: ["src/Settings.vue", "src/Notes.vue"],
  },
  svelte: {
    files: () => ({
      "src/main.ts": `import { mount } from "svelte";
import App from "./App.svelte";
mount(App, { target: document.getElementById("app")! });`,
    }),
  },
  sveltekit: paged,
  angular: {
    at: "settings",
    files: () => ({
      "src/app/app.routes.ts": `import { Settings } from "./settings";
export const routes = [{ path: "settings", component: Settings }];`,
      "src/main.ts": `import { Component } from "@angular/core";
import { bootstrapApplication } from "@angular/platform-browser";
import { RouterOutlet } from "@angular/router";
import { appConfig } from "./app/app.config";
@Component({ selector: "app-root", imports: [RouterOutlet], template: "<router-outlet />" })
class App {}
bootstrapApplication(App, appConfig);`,
    }),
  },
  solid: single,
  "solid-start": { at: "settings", remove: ["src/routes/index.tsx"] },
  html: {
    at: "settings.html",
    files: ([every, page]) => ({ "settings.html": html(every, page) }),
  },
  lit: {
    files: () => ({
      "index.html": html(
        `<script type="module" src="/main.js"></script><script type="module" src="/settings-page.js"></script>`,
        "<settings-page></settings-page>",
      ),
    }),
  },
  alpine: {
    files: ([, page]) => ({
      "index.html": html(
        `<script type="module" src="/main.js"></script>`,
        `<main x-data="{ page: 'Settings' }">${page}</main>`,
      ),
    }),
  },
  htmx: {
    files: ([head, page]) => ({
      "public/index.html": html(
        `${head}<script src="/htmx/htmx.min.js"></script>`,
        page,
      ),
    }),
  },
  qwik: { at: "settings/", remove: ["src/routes/index.tsx"] },
  ember: {
    at: "settings",
    files: (steps) => ({
      "app/app.js": `import EmberApp from "ember-strict-application-resolver";
${steps[0]}
class App extends EmberApp {
  modules = import.meta.glob("./{router,templates/*}.{js,gjs}", { eager: true });
}
App.create();`,
      "app/router.js": `import EmberRouter from "@ember/routing/router";
export default class Router extends EmberRouter { location = "history"; rootURL = "/"; }
Router.map(function () { this.route("settings"); });`,
      "app/templates/application.gjs": "<template>{{outlet}}</template>",
      "app/templates/index.gjs": "<template><p>Home</p></template>",
    }),
    remove: ["app/templates/notes.gjs"],
  },
  eleventy: {
    at: "settings/",
    remove: ["index.md", "notes.md", "app.js"],
  },
  stencil: {
    files: () => ({
      "src/index.html": html(
        `<link rel="stylesheet" href="/build/notebook.css" /><script type="module" src="/build/notebook.esm.js"></script>`,
        "<settings-page></settings-page>",
      ),
    }),
    remove: ["src/components/notebook-app.tsx"],
  },
  tauri: {
    files: ([, page]) => ({
      "index.html": html(
        `<script type="module" src="/src/main.js"></script>`,
        page,
      ),
    }),
    build: "npx vite build",
    start: preview,
  },
};

const run = (command: string, cwd: string, env = {}) =>
  new Promise<void>((done, failed) => {
    let said = "";
    const child = spawn(command, {
      cwd,
      shell: true,
      env: { ...process.env, ...env },
    });
    for (const out of [child.stdout, child.stderr])
      out.on("data", (text) => (said += text));
    child.on("close", (code) =>
      code ? failed(new Error(`${command}:\n${said.slice(-2000)}`)) : done(),
    );
  });

// Playwright is core's, so its types aren't here.
// eslint-disable-next-line @typescript-eslint/no-explicit-any
async function check(one: Framework, mode: Mode, browser: any) {
  const own = readApp(one.app!),
    mine = rest[one.id],
    folder: string = await install(one.app!);
  const { setup, page: last } = stepsFor(one, mode),
    steps = [...setup, last].filter(({ run }) => !run),
    signsIn = mode === "desktop" || (mode === "online" && !!one.native);
  if (steps.some(({ code }) => code.includes("@tauri-apps/plugin-opener")))
    await run("npm install --no-save @tauri-apps/plugin-opener@2", folder);
  const put = (path: string, code: string) => {
    const file = join(folder, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, code + "\n");
  };
  for (const path of mine.remove ?? []) rmSync(join(folder, path));
  for (const { path, code } of steps) {
    // Not a whole file: `files` puts it where it goes.
    if (path.includes(" ") || path === "index.html" || path === "angular.json")
      continue;
    put(path, code.replace("// …the rest of your config", mine.config ?? ""));
  }
  const files = mine.files?.(steps.map(({ code }) => code)) ?? {};
  for (const [path, code] of Object.entries(files)) put(path, code);
  if (one.id === "angular") {
    const config = readFileSync(join(folder, "angular.json"), "utf8");
    if (!config.includes("@themespace/angular/styles.css"))
      throw new Error("angular.json has no styles");
  }

  const build = mine.build ?? own.build;
  if (build) await run(build, folder, { NODE_ENV: "production" });
  const port = String(await freePort()),
    url = `http://localhost:${port}/${mine.at ?? ""}`;
  const server = spawn(mine.start ?? own.start, {
    cwd: folder,
    shell: true,
    detached: true,
    stdio: "ignore",
    env: { ...process.env, PORT: port, NODE_ENV: "production" },
  });
  const context = await browser.newContext({ colorScheme: "light" });
  try {
    for (let i = 0; ; i++) {
      if (
        await fetch(url).then(
          (r) => r.ok,
          () => false,
        )
      )
        break;
      if (i > 60) throw new Error(`${url} never answered`);
      await new Promise((ready) => setTimeout(ready, 500));
    }
    // A little of ThemeSpace, and of Tauri and Electron, which open the browser.
    const asked: string[] = [];
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    await context.route("https://themespace.app/**", (route: any) => {
      const { pathname } = new URL(route.request().url());
      asked.push(pathname);
      const json = pathname.endsWith("/device/code")
        ? {
            device_code: "a",
            user_code: "ABCD2345",
            verification_uri_complete: "https://themespace.app/device",
            interval: 1,
            expires_in: 60,
          }
        : pathname.endsWith("/device/token")
          ? { access_token: "a" }
          : { user: { displayName: "Ada" }, themes: [], items: [] };
      return route.fulfill({
        json,
        headers: {
          "Access-Control-Allow-Origin": "*",
          "Access-Control-Allow-Headers": "*",
        },
      });
    });
    // As text, since tsx adds helpers to functions that a page doesn't have.
    await context.addInitScript(`
      window.desktop = { openPage: (address) => { window.opened = address; } };
      window.__TAURI_INTERNALS__ = {
        invoke: async (_, { url }) => { window.opened = String(url); },
      };
    `);
    const page = await context.newPage();
    page.setDefaultTimeout(15_000);
    const said: Set<string> = listen(page, own.allow);
    const background = () =>
      page.evaluate(() =>
        document.documentElement.style.getPropertyValue("--background"),
      );
    await page.goto(url);
    await page.locator(".tsp-panel").waitFor();
    await page.waitForTimeout(500);
    const styled = await page
      .locator(".tsp-tile")
      .first()
      .evaluate((el: Element) => getComputedStyle(el).borderRadius !== "0px");
    if (!styled) throw new Error("the panel has no styles");
    const first = await background();
    await page
      .getByRole("button", { name: /^Use .+ for light$/ })
      .nth(1)
      .click();
    await page.waitForTimeout(300);
    const picked = await background();
    if (picked === first) throw new Error("picking a theme changed nothing");
    await page.reload();
    await page.locator(".tsp-panel").waitFor();
    if ((await background()) !== picked) throw new Error("it was forgotten");
    if (steps.some(({ code }) => code.includes("themeScript"))) {
      const early = await context.newPage();
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      await early.route("**/*", (route: any) =>
        route.request().isNavigationRequest()
          ? route.continue()
          : route.abort(),
      );
      await early.goto(url, { waitUntil: "commit" });
      await early.waitForTimeout(500);
      const there = await early.evaluate(() =>
        document.documentElement.style.getPropertyValue("--background"),
      );
      if (there !== picked) throw new Error("the theme isn't there early");
    }
    if (asked.length) throw new Error(`asked for ${asked} by itself`);
    await page.getByRole("button", { name: "Add theme", exact: true }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("button", { name: "Collections" }).click();
    const community = dialog.getByRole("button", { name: /^Community/ });
    if (mode === "offline") {
      await page.waitForTimeout(300);
      if (await community.count()) throw new Error("it's online");
    } else {
      await community.first().click();
      await page.waitForTimeout(500);
      if (!asked.length) throw new Error("Community asked for nothing");
    }
    await dialog.getByRole("button", { name: "Close" }).first().click();
    if (signsIn) {
      await page.getByRole("button", { name: "Account" }).click();
      await page.getByRole("menuitem", { name: /^Sign in to/ }).click();
      await page
        .getByRole("button", { name: "Account" })
        .filter({ hasText: "A" })
        .waitFor();
      const opened = await page.evaluate(
        () => (window as unknown as { opened?: string }).opened,
      );
      if (opened !== "https://themespace.app/device")
        throw new Error(`opened ${opened}`);
    }
    if (said.size) throw new Error([...said].join("\n"));
  } finally {
    await context.close();
    try {
      process.kill(-server.pid!, "SIGKILL");
    } catch {
      // It stopped by itself.
    }
    stopAll(folder);
  }
}

const asked = process.argv.slice(2);
const queue = frameworks.filter(
  ({ id, app }) =>
    // Vite's are React's.
    app && (asked.length ? asked.includes(id) : id !== "vite"),
);
for (const uses of new Set(queue.flatMap(({ app }) => readApp(app!).uses)))
  pack(uses);
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM ?? "/usr/bin/chromium-browser",
});
let failed = 0;
const worker = async () => {
  for (let one; (one = queue.shift());) {
    for (const mode of modesOf(one)) {
      const from = Date.now();
      const wrong = await check(one, mode, browser).then(
        () => "",
        (error) => String(error.message ?? error),
      );
      if (wrong) failed++;
      console.log(
        `${wrong ? "✖" : "✔"} ${one.id} ${mode} (${Math.round((Date.now() - from) / 1000)}s) ${wrong}`,
      );
    }
  }
};
await Promise.all(
  Array.from({ length: Number(process.env.APPS_AT_ONCE ?? 2) }, worker),
);
await browser.close();
console.log(failed ? `${failed} failed` : "All passed");
process.exit(failed ? 1 : 0);
