import { github } from "./apps";

/** A file to add to. `code` is all of it, or the part that matters. */
export type File = {
  path: string;
  code: string;
  /** Something to run, not a file. */
  run?: true;
};
/** `desktop` is online too, for a page inside a desktop app, which opens a browser its own way. */
export type Mode = "offline" | "online" | "desktop";
export type Framework = {
  id: string;
  name: string;
  group: string;
  package: keyof typeof packages;
  /** The versions it's been tried in. */
  works: string;
  /** Its app in core's `frameworks/apps`, which proves the steps. */
  app?: string;
  /** Set up once, for the whole app. */
  setup: File[];
  /** Puts the panel on a page. */
  page: File;
  note?: string;
  /** For the ones people put inside a desktop app: `page` with how it opens a browser there. */
  desktop?: string;
  /** Only ever a desktop app, so being online includes signing in. */
  native?: { setup: File[]; page: File };
};

export const core = `${github}core`;
/** Builds a package into a file in the home folder. The thin ones need `web` built first. */
const built = (name: string, folder: string, thin = false, from = "") => ({
  name: `@themespace/${name}`,
  folder,
  get: [
    `git clone ${core}`,
    ...(thin
      ? ["cd core/frameworks/web && npm ci && npm run build", `cd ../${name}`]
      : [`cd core/${folder}`]),
    "npm ci && npm run build",
    `npm pack ${from}--pack-destination ~`,
  ].join("\n"),
  /** Adds what was built to someone's own project. */
  add: `npm install ~/themespace-${name}-0.1.0.tgz`,
  online: "",
});
const cargo = (name: string) => ({
  name,
  folder: `rust/${name}`,
  get: "",
  add: `[dependencies.${name}]\ngit = "${core}"`,
  online: `[dependencies.${name}]\ngit = "${core}"\nfeatures = ["online"]`,
});
/** None is on npm or crates.io yet, so each is built from its source. */
export const packages = {
  react: built("react", "js"),
  vue: built("vue", "frameworks/vue", true),
  svelte: built("svelte", "frameworks/svelte", true),
  angular: built("angular", "frameworks/angular", true, "./dist "),
  solid: built("solid", "frameworks/solid", true),
  web: built("web", "frameworks/web"),
  egui: cargo("themespace-egui"),
  gpui: cargo("themespace-gpui"),
};

const head = "<script dangerouslySetInnerHTML={{ __html: themeScript() }} />";
const reactPage = (path: string, name = "Page"): File => ({
  path,
  code: `import { AppearancePanel } from "@themespace/react";

export default function ${name}() {
  return <AppearancePanel />;
}`,
});
const opener = `import { openUrl } from "@tauri-apps/plugin-opener";
`;
/** What puts a Tauri app's panel in the hub. The panel finds it by itself. */
const tauriHub: File[] = [
  {
    path: "connect it to the hub",
    run: true,
    code: `cd src-tauri && cargo add tauri-plugin-themespace --git ${core}`,
  },
  {
    path: "src-tauri/src/lib.rs",
    code: `tauri::Builder::default()
    .plugin(tauri_plugin_themespace::init())`,
  },
  {
    path: "src-tauri/capabilities/default.json",
    code: `"permissions": ["core:default", "themespace:default"]`,
  },
];
const electronHub = `import { connect } from "@themespace/electron";

// Before you open a window.
connect({ name: "Notebook" });`;
/** React's and Solid's are the same but for the package. */
const jsxDesktop = (kit: string, open = "openUrl", from = opener) =>
  `${from}import { AppearancePanel } from "@themespace/${kit}";

export default function Settings() {
  return (
    <AppearancePanel
      online
      appName="Notebook"
      openPage={${open}}
    />
  );
}`;
const reactApp = (
  path = "src/main.tsx",
): Pick<Framework, "setup" | "page" | "desktop"> => ({
  desktop: jsxDesktop("react"),
  setup: [
    {
      path,
      code: `import { createRoot } from "react-dom/client";
import { ThemeSpaceProvider } from "@themespace/react";
import "@themespace/react/styles.css";
import App from "./App";

createRoot(document.getElementById("root")${path.endsWith("jsx") ? "" : "!"}).render(
  <ThemeSpaceProvider>
    <App />
  </ThemeSpaceProvider>,
);`,
    },
  ],
  page: reactPage(
    `src/Settings${path.slice(path.lastIndexOf("."))}`,
    "Settings",
  ),
});
/** React Router took this file over from Remix. */
const reactRouterRoot = (from: string): File => ({
  path: "app/root.tsx",
  code: `import { Links, Meta, Outlet, Scripts } from "${from}";
import { ThemeSpaceProvider } from "@themespace/react";
import { themeScript } from "@themespace/react/core";
import "@themespace/react/styles.css";

export function Layout({ children }: React.PropsWithChildren) {
  return (
    <html lang="en" suppressHydrationWarning>
      <head>
        ${head}
        <Meta />
        <Links />
      </head>
      <body>
        {children}
        <Scripts />
      </body>
    </html>
  );
}

export default function App() {
  return (
    <ThemeSpaceProvider>
      <Outlet />
    </ThemeSpaceProvider>
  );
}`,
});
const vuePage = (path: string): File => ({
  path,
  code: `<script setup lang="ts">
import { AppearancePanel } from "@themespace/vue";
</script>

<template>
  <AppearancePanel />
</template>`,
});
const vueMain = `import { createApp } from "vue";
import { themeSpacePlugin } from "@themespace/vue";
import "@themespace/vue/styles.css";
import App from "./App.vue";
`;
const solidPage = (path: string): File => ({
  path,
  code: `import { AppearancePanel } from "@themespace/solid";

export default function Settings() {
  return <AppearancePanel />;
}`,
});
const element = "<themespace-panel></themespace-panel>";
const webMain = `import { createThemeSpace } from "@themespace/web";
import "@themespace/web/element";
import "@themespace/web/styles.css";

createThemeSpace();`;

const all: Framework[] = [
  {
    id: "react",
    name: "React",
    group: "React",
    package: "react",
    works: "React 18 and 19",
    app: "vite-8-react-19",
    ...reactApp(),
  },
  {
    id: "next",
    name: "Next.js",
    group: "React",
    package: "react",
    works: "Next.js 12 to 16",
    app: "next-16-app",
    setup: [
      {
        path: "app/layout.tsx",
        code: `import { ThemeSpaceProvider } from "@themespace/react";
import { themeScript } from "@themespace/react/core";
import "@themespace/react/styles.css";

export default function Layout({ children }: React.PropsWithChildren) {
  return (
    <html lang="en" suppressHydrationWarning>
      <head>
        ${head}
      </head>
      <body>
        <ThemeSpaceProvider>{children}</ThemeSpaceProvider>
      </body>
    </html>
  );
}`,
      },
    ],
    page: reactPage("app/settings/page.tsx"),
    note: "With the Pages Router, the provider goes in pages/_app.tsx and the script in pages/_document.tsx.",
  },
  {
    id: "vite",
    name: "Vite",
    group: "React",
    package: "react",
    works: "Vite 8",
    app: "vite-8-react-19",
    ...reactApp(),
    note: "These steps are for React. Vue, Svelte, Solid and Lit work with Vite too, and have their own.",
  },
  {
    id: "react-router",
    name: "React Router",
    group: "React",
    package: "react",
    works: "React Router 8",
    app: "react-router-8",
    setup: [reactRouterRoot("react-router")],
    page: reactPage("app/routes/settings.tsx"),
  },
  {
    id: "tanstack",
    name: "TanStack Start",
    group: "React",
    package: "react",
    works: "TanStack Start 1",
    app: "tanstack-start-1",
    setup: [
      {
        path: "src/routes/__root.tsx",
        code: `import {
  createRootRoute,
  HeadContent,
  Outlet,
  Scripts,
} from "@tanstack/react-router";
import { ThemeSpaceProvider } from "@themespace/react";
import { themeScript } from "@themespace/react/core";
import css from "@themespace/react/styles.css?url";

const Root = () => (
  <html lang="en" suppressHydrationWarning>
    <head>
      ${head}
      <HeadContent />
    </head>
    <body>
      <ThemeSpaceProvider>
        <Outlet />
      </ThemeSpaceProvider>
      <Scripts />
    </body>
  </html>
);

export const Route = createRootRoute({
  head: () => ({ links: [{ rel: "stylesheet", href: css }] }),
  component: Root,
});`,
      },
    ],
    page: {
      path: "src/routes/settings.tsx",
      code: `import { createFileRoute } from "@tanstack/react-router";
import { AppearancePanel } from "@themespace/react";

export const Route = createFileRoute("/settings")({
  component: () => <AppearancePanel />,
});`,
    },
  },
  {
    id: "remix",
    name: "Remix",
    group: "React",
    package: "react",
    works: "Remix 2",
    app: "remix-2",
    setup: [reactRouterRoot("@remix-run/react")],
    page: reactPage("app/routes/settings.tsx"),
  },
  {
    id: "astro",
    name: "Astro",
    group: "React",
    package: "react",
    works: "Astro 7, with its React integration",
    app: "astro-7",
    setup: [
      {
        path: "src/layouts/Layout.astro",
        code: `---
import { ClientRouter } from "astro:transitions";
import { themeScript } from "@themespace/react/core";
import "@themespace/react/styles.css";
import Theme from "../components/Theme";
const { settings = false } = Astro.props;
---
<html lang="en">
  <head>
    <script is:inline set:html={themeScript()} />
    <ClientRouter />
  </head>
  <body>
    <slot />
    <Theme client:load transition:persist settings={settings} />
  </body>
</html>`,
      },
      {
        path: "src/components/Theme.tsx",
        code: `import { AppearancePanel, ThemeSpaceProvider } from "@themespace/react";

export default function Theme({ settings }: { settings: boolean }) {
  return (
    <ThemeSpaceProvider>
      {settings && <AppearancePanel />}
    </ThemeSpaceProvider>
  );
}`,
      },
    ],
    page: {
      path: "src/pages/settings.astro",
      code: `---
import Layout from "../layouts/Layout.astro";
---
<Layout settings />`,
    },
    note: "transition:persist keeps the theme editor open while someone goes from page to page.",
  },
  {
    id: "gatsby",
    name: "Gatsby",
    group: "React",
    package: "react",
    works: "Gatsby 5",
    app: "gatsby-5",
    setup: [
      {
        path: "gatsby-browser.js",
        code: `import * as React from "react";
import { ThemeSpaceProvider } from "@themespace/react";
import "@themespace/react/styles.css";

export const wrapRootElement = ({ element }) => (
  <ThemeSpaceProvider>{element}</ThemeSpaceProvider>
);`,
      },
      {
        path: "gatsby-ssr.js",
        code: `import * as React from "react";
import { ThemeSpaceProvider } from "@themespace/react";
import { themeScript } from "@themespace/react/core";

export const wrapRootElement = ({ element }) => (
  <ThemeSpaceProvider>{element}</ThemeSpaceProvider>
);

export const onRenderBody = ({ setHeadComponents }) =>
  setHeadComponents([
    <script key="theme" dangerouslySetInnerHTML={{ __html: themeScript() }} />,
  ]);`,
      },
    ],
    page: {
      path: "src/pages/settings.js",
      code: `import * as React from "react";
import { AppearancePanel } from "@themespace/react";

export default function Page() {
  return <AppearancePanel />;
}`,
    },
  },
  {
    id: "docusaurus",
    name: "Docusaurus",
    group: "React",
    package: "react",
    works: "Docusaurus 3",
    app: "docusaurus-3",
    setup: [
      {
        path: "src/theme/Root.js",
        code: `import React from "react";
import { ThemeSpaceProvider } from "@themespace/react";
import "@themespace/react/styles.css";

export default function Root({ children }) {
  return <ThemeSpaceProvider>{children}</ThemeSpaceProvider>;
}`,
      },
      {
        path: "docusaurus.config.js",
        code: `import { themeScript } from "@themespace/react/core";

export default {
  // …the rest of your config
  headTags: [
    { tagName: "script", attributes: {}, innerHTML: themeScript() },
  ],
  themeConfig: { colorMode: { disableSwitch: true } },
};`,
      },
    ],
    page: {
      path: "src/pages/settings.js",
      code: `import React from "react";
import Layout from "@theme/Layout";
import { AppearancePanel } from "@themespace/react";

export default function Page() {
  return (
    <Layout title="Settings">
      <AppearancePanel />
    </Layout>
  );
}`,
    },
    note: "Docusaurus has its own light and dark switch. This turns it off, so there's only one.",
  },
  {
    id: "waku",
    name: "Waku",
    group: "React",
    package: "react",
    works: "Waku 1",
    app: "waku-1",
    setup: [
      {
        path: "src/pages/_root.tsx",
        code: `import { themeScript } from "@themespace/react/core";
import "@themespace/react/styles.css";

export default function Root({ children }: React.PropsWithChildren) {
  return (
    <html lang="en" suppressHydrationWarning>
      <head>
        ${head}
      </head>
      <body>{children}</body>
    </html>
  );
}`,
      },
      {
        path: "src/pages/_layout.tsx",
        code: `import { ThemeSpaceProvider } from "@themespace/react";

export default function Layout({ children }: React.PropsWithChildren) {
  return <ThemeSpaceProvider>{children}</ThemeSpaceProvider>;
}`,
      },
    ],
    page: reactPage("src/pages/settings.tsx"),
  },
  {
    id: "preact",
    name: "Preact",
    group: "React",
    package: "react",
    works: "Preact 11, with its Vite preset",
    app: "vite-8-preact",
    setup: [
      {
        path: "src/main.tsx",
        code: `import { render } from "preact";
import { ThemeSpaceProvider } from "@themespace/react";
import "@themespace/react/styles.css";
import App from "./App";

render(
  <ThemeSpaceProvider>
    <App />
  </ThemeSpaceProvider>,
  document.getElementById("root")!,
);`,
      },
    ],
    page: reactPage("src/Settings.tsx", "Settings"),
    desktop: jsxDesktop("react"),
  },
  {
    id: "webpack",
    name: "webpack",
    group: "React",
    package: "react",
    works: "webpack 5",
    app: "webpack-5",
    ...reactApp(),
    note: "webpack needs css-loader and style-loader to import a stylesheet.",
  },
  {
    id: "rsbuild",
    name: "Rsbuild",
    group: "React",
    package: "react",
    works: "Rsbuild 2",
    app: "rsbuild-2",
    ...reactApp(),
  },
  {
    id: "parcel",
    name: "Parcel",
    group: "React",
    package: "react",
    works: "Parcel 2",
    app: "parcel-2",
    ...reactApp(),
  },
  {
    id: "create-react-app",
    name: "Create React App",
    group: "React",
    package: "react",
    works: "Create React App 5",
    app: "create-react-app-5",
    ...reactApp("src/index.tsx"),
  },
  {
    id: "vue",
    name: "Vue",
    group: "Vue",
    package: "vue",
    works: "Vue 3.5",
    app: "vite-vue-3",
    setup: [
      {
        path: "src/main.ts",
        code: `${vueMain}
createApp(App).use(themeSpacePlugin()).mount("#app");`,
      },
    ],
    page: vuePage("src/Settings.vue"),
    desktop: `<script setup lang="ts">
${opener}import { AppearancePanel } from "@themespace/vue";
</script>

<template>
  <AppearancePanel
    online
    app-name="Notebook"
    :open-page="openUrl"
  />
</template>`,
  },
  {
    id: "nuxt",
    name: "Nuxt",
    group: "Vue",
    package: "vue",
    works: "Nuxt 3 and 4",
    app: "nuxt-4",
    setup: [
      {
        path: "nuxt.config.ts",
        code: `import { themeScript } from "@themespace/vue/core";

export default defineNuxtConfig({
  css: ["@themespace/vue/styles.css"],
  app: { head: { script: [{ innerHTML: themeScript() }] } },
});`,
      },
      {
        path: "app/plugins/themespace.ts",
        code: `import { themeSpacePlugin } from "@themespace/vue";

export default defineNuxtPlugin(({ vueApp }) => {
  vueApp.use(themeSpacePlugin());
});`,
      },
    ],
    page: vuePage("app/pages/settings.vue"),
    note: "Nuxt 3 has no app folder: use plugins and pages.",
  },
  {
    id: "vitepress",
    name: "VitePress",
    group: "Vue",
    package: "vue",
    works: "VitePress 1",
    app: "vitepress",
    setup: [
      {
        path: ".vitepress/theme/index.ts",
        code: `import { themeSpacePlugin } from "@themespace/vue";
import "@themespace/vue/styles.css";
import DefaultTheme from "vitepress/theme";

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.use(themeSpacePlugin());
  },
};`,
      },
      {
        path: ".vitepress/config.ts",
        code: `import { themeScript } from "@themespace/vue/core";
import { defineConfig } from "vitepress";

export default defineConfig({
  // …the rest of your config
  appearance: false,
  head: [["script", {}, themeScript()]],
});`,
      },
    ],
    page: {
      path: "settings.md",
      code: `<script setup lang="ts">
import { AppearancePanel } from "@themespace/vue";
</script>

<AppearancePanel />`,
    },
    note: "VitePress has its own light and dark switch. This turns it off, so there's only one.",
  },
  {
    id: "ionic",
    name: "Ionic",
    group: "Vue",
    package: "vue",
    works: "Ionic 9 with Vue",
    app: "ionic-vue",
    setup: [
      {
        path: "src/main.ts",
        code: `import { IonicVue } from "@ionic/vue";
import "@ionic/vue/css/core.css";
${vueMain}import router from "./router";

const app = createApp(App)
  .use(IonicVue)
  .use(router)
  .use(themeSpacePlugin());
router.isReady().then(() => app.mount("#app"));`,
      },
    ],
    page: {
      path: "src/views/Settings.vue",
      code: `<script setup lang="ts">
import { IonContent, IonPage } from "@ionic/vue";
import { AppearancePanel } from "@themespace/vue";
</script>

<template>
  <ion-page>
    <ion-content>
      <AppearancePanel />
    </ion-content>
  </ion-page>
</template>`,
    },
    note: 'Ionic keeps old pages alive. Leave the settings page with router-direction="root", or its panel stays behind the next one.',
  },
  {
    id: "svelte",
    name: "Svelte",
    group: "Svelte",
    package: "svelte",
    works: "Svelte 5",
    app: "vite-svelte-5",
    setup: [
      {
        path: "src/App.svelte",
        code: `<script lang="ts">
  import { setupThemeSpace } from "@themespace/svelte";
  import "@themespace/svelte/styles.css";
  import Settings from "./Settings.svelte";

  setupThemeSpace();
</script>

<Settings />`,
      },
    ],
    page: {
      path: "src/Settings.svelte",
      code: `<script lang="ts">
  import { AppearancePanel } from "@themespace/svelte";
</script>

<AppearancePanel />`,
    },
    desktop: `<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { AppearancePanel } from "@themespace/svelte";
</script>

<AppearancePanel
  online
  appName="Notebook"
  openPage={openUrl}
/>`,
  },
  {
    id: "sveltekit",
    name: "SvelteKit",
    group: "Svelte",
    package: "svelte",
    works: "SvelteKit 3",
    app: "sveltekit-3",
    setup: [
      {
        path: "src/routes/+layout.svelte",
        code: `<script lang="ts">
  import type { Snippet } from "svelte";
  import { setupThemeSpace } from "@themespace/svelte";
  import { themeScript } from "@themespace/svelte/core";
  import "@themespace/svelte/styles.css";

  const { children }: { children: Snippet } = $props();
  setupThemeSpace();
</script>

<svelte:head>
  {@html \`<script>\${themeScript()}</script>\`}
</svelte:head>

{@render children()}`,
      },
    ],
    page: {
      path: "src/routes/settings/+page.svelte",
      code: `<script lang="ts">
  import { AppearancePanel } from "@themespace/svelte";
</script>

<AppearancePanel />`,
    },
  },
  {
    id: "angular",
    name: "Angular",
    group: "Angular",
    package: "angular",
    works: "Angular 20 and 22",
    app: "angular-22",
    setup: [
      {
        path: "angular.json",
        code: `"styles": [
  "@themespace/angular/styles.css",
  "src/styles.css"
]`,
      },
      {
        path: "src/app/app.config.ts",
        code: `import { ApplicationConfig } from "@angular/core";
import { provideRouter } from "@angular/router";
import { provideThemeSpace } from "@themespace/angular";
import { routes } from "./app.routes";

export const appConfig: ApplicationConfig = {
  providers: [provideRouter(routes), provideThemeSpace()],
};`,
      },
    ],
    page: {
      path: "src/app/settings.ts",
      code: `import { Component } from "@angular/core";
import { AppearancePanel } from "@themespace/angular";

@Component({
  selector: "app-settings",
  imports: [AppearancePanel],
  template: \`<themespace-appearance-panel />\`,
})
export class Settings {}`,
    },
    note: "It's the same when a server draws your pages. There's nothing to add.",
    desktop: `import { Component } from "@angular/core";
${opener}import { AppearancePanel } from "@themespace/angular";

@Component({
  selector: "app-settings",
  imports: [AppearancePanel],
  template: \`
    <themespace-appearance-panel
      online
      appName="Notebook"
      [openPage]="openPage"
    />
  \`,
})
export class Settings {
  openPage = openUrl;
}`,
  },
  {
    id: "solid",
    name: "Solid",
    group: "Solid",
    package: "solid",
    works: "Solid 1.9 and 2",
    app: "vite-solid-2",
    setup: [
      {
        path: "src/main.tsx",
        code: `import { render } from "@solidjs/web";
import { ThemeSpaceProvider } from "@themespace/solid";
import "@themespace/solid/styles.css";
import App from "./App";

render(
  () => (
    <ThemeSpaceProvider>
      <App />
    </ThemeSpaceProvider>
  ),
  document.getElementById("root")!,
);`,
      },
    ],
    page: solidPage("src/Settings.tsx"),
    note: "In Solid 1, render comes from solid-js/web.",
    desktop: jsxDesktop("solid"),
  },
  {
    id: "solid-start",
    name: "SolidStart",
    group: "Solid",
    package: "solid",
    works: "SolidStart 2",
    app: "solid-start",
    setup: [
      {
        path: "src/app.tsx",
        code: `import { Router } from "@solidjs/router";
import { FileRoutes } from "@solidjs/start/router";
import { Suspense } from "solid-js";
import { ThemeSpaceProvider } from "@themespace/solid";
import "@themespace/solid/styles.css";

export default function App() {
  return (
    <ThemeSpaceProvider>
      <Router root={(props) => <Suspense>{props.children}</Suspense>}>
        <FileRoutes />
      </Router>
    </ThemeSpaceProvider>
  );
}`,
      },
      {
        path: "src/entry-server.tsx",
        code: `import { createHandler, StartServer } from "@solidjs/start/server";
import { themeScript } from "@themespace/solid/core";

export default createHandler(() => (
  <StartServer
    document={({ assets, children, scripts }) => (
      <html lang="en">
        <head>
          <script innerHTML={themeScript()} />
          {assets}
        </head>
        <body>
          <div id="app">{children}</div>
          {scripts}
        </body>
      </html>
    )}
  />
));`,
      },
    ],
    page: solidPage("src/routes/settings.tsx"),
  },
  {
    id: "html",
    name: "HTML",
    group: "Any web page",
    package: "web",
    works: "a page that has no framework and no build",
    app: "plain-html",
    setup: [
      {
        path: "every page",
        code: `<link
  rel="stylesheet"
  href="/node_modules/@themespace/web/dist/styles.css"
/>
<script type="module">
  import { createThemeSpace } from "/node_modules/@themespace/web/dist/index.js";
  import "/node_modules/@themespace/web/dist/element.js";

  createThemeSpace();
</script>`,
      },
    ],
    page: { path: "settings.html", code: element },
  },
  {
    id: "lit",
    name: "Lit",
    group: "Any web page",
    package: "web",
    works: "Lit 3 with Vite",
    app: "lit",
    setup: [{ path: "main.js", code: webMain }],
    page: {
      path: "settings-page.js",
      code: `import { html, LitElement, unsafeCSS } from "lit";
import styles from "@themespace/web/styles.css?inline";

class SettingsPage extends LitElement {
  static styles = unsafeCSS(styles);
  render() {
    return html\`${element}\`;
  }
}
customElements.define("settings-page", SettingsPage);`,
    },
    note: "The page's styles don't reach into a Lit component, so it brings the panel's own.",
  },
  {
    id: "alpine",
    name: "Alpine.js",
    group: "Any web page",
    package: "web",
    works: "Alpine.js 3",
    app: "alpine",
    setup: [
      {
        path: "main.js",
        code: `import Alpine from "alpinejs";
${webMain}
Alpine.start();`,
      },
    ],
    page: {
      path: "index.html",
      code: `<template x-if="page === 'Settings'">
  ${element}
</template>`,
    },
  },
  {
    id: "htmx",
    name: "htmx",
    group: "Any web page",
    package: "web",
    works: "htmx 2",
    app: "htmx",
    setup: [
      {
        path: "every page's <head>",
        code: `<link rel="stylesheet" href="/themespace/styles.css" />
<script type="module">
  import { createThemeSpace } from "/themespace/index.js";
  import "/themespace/element.js";

  createThemeSpace();
</script>`,
      },
    ],
    page: { path: "your settings page", code: element },
    note: "Serve node_modules/@themespace/web/dist at /themespace.",
  },
  {
    id: "qwik",
    name: "Qwik",
    group: "Any web page",
    package: "web",
    works: "Qwik 1",
    app: "qwik",
    setup: [
      {
        path: "src/root.tsx",
        code: `import { component$ } from "@builder.io/qwik";
import { QwikCityProvider, RouterOutlet } from "@builder.io/qwik-city";
import { themeScript } from "@themespace/web/core";
import "@themespace/web/styles.css";

export default component$(() => (
  <QwikCityProvider>
    <head>
      <script dangerouslySetInnerHTML={themeScript()} />
    </head>
    <body>
      <RouterOutlet />
    </body>
  </QwikCityProvider>
));`,
      },
      {
        path: "src/routes/layout.tsx",
        code: `import { component$, Slot, useVisibleTask$ } from "@builder.io/qwik";

export default component$(() => {
  useVisibleTask$(
    async ({ cleanup }) => {
      const { createThemeSpace } = await import("@themespace/web");
      await import("@themespace/web/element");
      const space = createThemeSpace();
      cleanup(() => space.destroy());
    },
    { strategy: "document-ready" },
  );
  return <Slot />;
});`,
      },
    ],
    page: {
      path: "src/routes/settings/index.tsx",
      code: `import { component$ } from "@builder.io/qwik";

export default component$(() => (
  <themespace-panel class="tsp-host" />
));`,
    },
  },
  {
    id: "ember",
    name: "Ember",
    group: "Any web page",
    package: "web",
    works: "Ember 7 with Vite",
    app: "ember",
    setup: [
      {
        path: "app/app.js",
        code: `${webMain}`,
      },
    ],
    page: {
      path: "app/templates/settings.gjs",
      code: `<template>
  ${element}
</template>`,
    },
    note: 'Add this.route("settings") to app/router.js.',
  },
  {
    id: "eleventy",
    name: "Eleventy",
    group: "Any web page",
    package: "web",
    works: "Eleventy 3",
    app: "eleventy",
    setup: [
      {
        path: "eleventy.config.js",
        code: `import { themeScript } from "@themespace/web/core";

export default function (config) {
  config.addGlobalData("themeScript", themeScript());
  config.addPassthroughCopy({
    "node_modules/@themespace/web/dist/*.{js,css}": "themespace",
  });
}`,
      },
      {
        path: "_includes/page.njk",
        code: `<head>
  <script>{{ themeScript | safe }}</script>
  <link rel="stylesheet" href="/themespace/styles.css" />
  <script type="module">
    import { createThemeSpace } from "/themespace/index.js";
    import "/themespace/element.js";

    createThemeSpace();
  </script>
</head>
<body>{{ content | safe }}</body>`,
      },
    ],
    page: {
      path: "settings.md",
      code: `---
layout: page.njk
---

${element}`,
    },
    note: "With Turbo or another page swapper, the theme editor stays open from page to page.",
  },
  {
    id: "stencil",
    name: "Stencil",
    group: "Any web page",
    package: "web",
    works: "Stencil 4",
    app: "stencil",
    setup: [
      {
        path: "src/app.css",
        code: `@import "~@themespace/web/dist/styles.css";`,
      },
    ],
    page: {
      path: "src/components/settings-page.tsx",
      code: `import { Component, h } from "@stencil/core";
import { createThemeSpace } from "@themespace/web";
import "@themespace/web/element";

createThemeSpace();

@Component({ tag: "settings-page" })
export class SettingsPage {
  render() {
    return ${element};
  }
}`,
    },
    note: "Name src/app.css as globalStyle in stencil.config.ts.",
  },
  {
    id: "electron",
    name: "Electron",
    group: "Desktop",
    package: "react",
    works: "Electron 45 and React",
    app: "electron",
    ...reactApp("src/main.jsx"),
    setup: [
      ...reactApp("src/main.jsx").setup,
      {
        path: "connect it to the hub",
        run: true,
        code: `# In the core folder you cloned. This part needs Rust.
cd frameworks/electron && npm run build && npm pack --pack-destination ~
# In your project
npm install ~/themespace-electron-0.1.0.tgz`,
      },
      { path: "main.js", code: electronHub },
    ],
    native: {
      setup: [
        {
          path: "main.js",
          code: `import { ipcMain, shell } from "electron";
${electronHub}

// The page can ask for any address, so only ThemeSpace's own open.
ipcMain.handle("open-page", (_, address) => {
  if (new URL(address).origin === "https://themespace.app")
    return shell.openExternal(address);
});`,
        },
        {
          path: "preload.cjs",
          code: `// Name this file as webPreferences.preload in your BrowserWindow.
const { contextBridge, ipcRenderer } = require("electron");

contextBridge.exposeInMainWorld("desktop", {
  openPage: (address) => void ipcRenderer.invoke("open-page", address),
});`,
        },
      ],
      page: {
        path: "src/Settings.jsx",
        code: jsxDesktop("react", "window.desktop.openPage", ""),
      },
    },
  },
  {
    id: "tauri",
    name: "Tauri",
    group: "Desktop",
    package: "web",
    works: "Tauri 2, without a framework",
    app: "tauri-2",
    setup: [{ path: "src/main.js", code: webMain }, ...tauriHub],
    page: { path: "index.html", code: element },
    note: "If your Tauri app uses React, Vue, Svelte, Angular or Solid, follow that one's steps instead.",
    native: {
      setup: [
        {
          path: "let it open a browser",
          run: true,
          code: "npx tauri add opener",
        },
        {
          path: "src/main.js",
          code: `import { openUrl } from "@tauri-apps/plugin-opener";
${webMain}
document.querySelector("themespace-panel").openPage = openUrl;`,
        },
      ],
      page: {
        path: "index.html",
        code: `<themespace-panel
  online
  app-name="Notebook"
></themespace-panel>`,
      },
    },
  },
  {
    id: "egui",
    name: "egui",
    group: "Desktop",
    package: "egui",
    works: "egui 0.38",
    setup: [
      {
        path: "where your app starts",
        code: `use themespace_egui::{AppearancePanel, apply, themespace::Settings};

// Save and load \`settings\` with serde.
apply(ctx, &settings);
let mut panel = AppearancePanel::default();`,
      },
      {
        path: "every frame, after your pages",
        code: `if panel.show_editor(ui, &mut settings) {
    // Save \`settings\`.
}`,
      },
    ],
    page: {
      path: "your settings page",
      code: `if panel.show(ui, &mut settings) {
    // It's already on screen. Save \`settings\`.
}`,
    },
    native: {
      setup: [
        {
          path: "where your app starts",
          code: `use themespace_egui::{AppearancePanel, apply, themespace::Settings};

// Save and load \`settings\` with serde.
apply(ctx, &settings);
let mut panel = AppearancePanel::default();
panel.app_name = "Notebook".into();`,
        },
      ],
      page: {
        path: "your settings page",
        code: `if panel.show(ui, &mut settings) {
    // It's already on screen. Save \`settings\`.
}`,
      },
    },
  },
  {
    id: "gpui",
    name: "GPUI",
    group: "Desktop",
    package: "gpui",
    works: "GPUI with gpui-kit 1",
    setup: [
      {
        path: "where your app starts",
        code: `gpui_kit::init(cx);
themespace_gpui::apply(saved.unwrap_or_default(), cx);

// Once for each window, so "System" follows the computer:
themespace_gpui::follow_system(window, cx);`,
      },
      {
        path: "where your window's view starts",
        code: `use themespace_gpui::{AppearancePanel, Changed};

let panel = cx.new(|cx| AppearancePanel::new(window, cx));
cx.subscribe(&panel, |_, _: &Changed, cx| {
    // It's already on screen. Save it.
    let _settings = themespace_gpui::settings(cx);
})
.detach();`,
      },
      {
        path: "that view, after your pages",
        code: `.child(AppearancePanel::over_every_page(&panel, window, cx))`,
      },
    ],
    page: { path: "your settings page", code: `.child(panel.clone())` },
    native: {
      setup: [
        {
          path: "where your window's view starts",
          code: `use themespace_gpui::{AppearancePanel, Changed};

let panel = cx.new(|cx| AppearancePanel::new(window, cx));
panel.update(cx, |panel, _| panel.app_name = "Notebook".into());
cx.subscribe(&panel, |_, _: &Changed, cx| {
    // It's already on screen. Save it.
    let _settings = themespace_gpui::settings(cx);
})
.detach();`,
        },
      ],
      page: { path: "your settings page", code: `.child(panel.clone())` },
    },
  },
];
/**
 * Best known first, by how much each is used. Placed by hand: download counts are
 * mostly other packages', and crates.io's can't be compared with npm's.
 */
const order = [
  ["react", "next", "vite", "vue", "angular", "svelte", "electron", "tauri"],
  ["nuxt", "astro", "sveltekit", "react-router", "tanstack", "solid"],
  ["html", "egui", "gpui", "remix", "preact", "lit", "docusaurus", "webpack"],
  ["ionic", "alpine", "htmx", "vitepress", "create-react-app", "gatsby"],
  ["qwik", "solid-start", "ember", "eleventy", "rsbuild", "stencil", "waku"],
  ["parcel"],
].flat();
export const frameworks = all.toSorted(
  (a, b) => order.indexOf(a.id) - order.indexOf(b.id),
);
/** The kinds, in the same way. */
export const groups = [
  "React",
  "Vue",
  "Angular",
  "Svelte",
  "Solid",
  "Any web page",
  "Desktop",
];
export const findFramework = (id?: string) =>
  frameworks.find((framework) => framework.id === id);

export const modesOf = ({ desktop, native }: Framework): Mode[] =>
  desktop && !native ? ["offline", "online", "desktop"] : ["offline", "online"];

const turnedOn = (file: File): File => ({
  ...file,
  code: file.code.replace(
    /<(AppearancePanel|themespace-appearance-panel|themespace-panel)(?=[ >])/g,
    "<$1 online",
  ),
});
/** What to add, set up and show, for one way to use the panel. */
export function stepsFor(framework: Framework, mode: Mode) {
  const { setup, page, desktop, native } = framework,
    kit = packages[framework.package];
  if (mode === "offline") return { add: kit.add, setup, page };
  if (native) {
    // A step it has already is changed where it is; the others come first.
    const changed = new Map(native.setup.map((file) => [file.path, file]));
    const own = setup.map((file) => {
      const mine = changed.get(file.path);
      changed.delete(file.path);
      return mine ?? file;
    });
    return {
      add: kit.online || kit.add,
      setup: [...changed.values(), ...own],
      page: native.page,
    };
  }
  if (mode === "desktop" && desktop)
    return {
      add: kit.add,
      setup: [
        {
          path: "let it open a browser",
          run: true as const,
          code: "npx tauri add opener",
        },
        ...setup,
        ...tauriHub,
      ],
      page: { ...page, code: desktop },
    };
  return { add: kit.add, setup: setup.map(turnedOn), page: turnedOn(page) };
}
/** The lines of a step that another mode's version of it doesn't have. */
export const newLines = (code: string, before = "") => {
  const had = new Set(before.split("\n").map((line) => line.trim())),
    lines = code.split("\n").map((line) => line.trim()),
    isNew = (line?: string) => !!line && !had.has(line);
  // An empty line between two new ones is part of them.
  return lines.flatMap((line, i) =>
    isNew(line) || (!line && isNew(lines[i - 1]) && isNew(lines[i + 1]))
      ? [i]
      : [],
  );
};
