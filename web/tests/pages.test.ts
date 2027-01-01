import assert from "node:assert/strict";
import { existsSync, readdirSync } from "node:fs";
import test from "node:test";
import catalog from "../../core/data/catalog.json";
import { exportTargets } from "../../core/lib/targets";
import { presets } from "../../core/lib/theme";
import {
  apps,
  bestWay,
  findApp,
  pluginApps,
  projects,
  themeCount,
  websites,
} from "../lib/apps";
import {
  frameworks,
  groups,
  modesOf,
  newLines,
  stepsFor,
} from "../lib/frameworks";
import { logos } from "../lib/logos";
import {
  getPath,
  navigation,
  readPath,
  readPicked,
  viewPath,
} from "../lib/views";
import { packFor } from "../lib/guide";

test("every app is listed once, with a name and a way to theme it", () => {
  assert.equal(new Set(apps.map((app) => app.id)).size, apps.length);
  for (const app of apps) {
    assert.ok(app.name, app.id);
    assert.ok(app.plugin || app.hub || app.file, app.id);
  }
  assert.equal(findApp(websites), undefined);
});

test("every theme file can be reached from its app, or from Developers", () => {
  assert.deepEqual(
    [
      ...apps.flatMap((app) => app.file ?? []),
      ...projects.map(({ id }) => id),
    ].sort(),
    exportTargets.map((target) => target.id).sort(),
  );
});

test("each plugin has steps that name its own repository", () => {
  for (const { id, plugin } of pluginApps)
    assert.ok(
      plugin!.steps.some(({ code }) =>
        // Yazi's own tool adds the ending to the name.
        code.includes(plugin!.repo.replace(/\.yazi$/, "")),
      ),
      id,
    );
});

test("the front page's number of themes is the real one", () => {
  assert.equal(themeCount, presets.length + catalog.length);
});

test("every logo is a file, and every file a logo", () => {
  const folder = new URL("../public/logos/", import.meta.url);
  assert.deepEqual(
    [...new Set(Object.values(logos).map((logo) => logo.name))].sort(),
    readdirSync(folder)
      .filter((name) => name !== "README.md")
      .sort(),
  );
});

test("every app and framework has a logo", () => {
  for (const { id } of [{ id: websites }, ...apps, ...projects, ...frameworks])
    assert.ok(logos[id], id);
});

test("every framework is listed once, and its steps use ThemeSpace", () => {
  assert.equal(new Set(frameworks.map(({ id }) => id)).size, frameworks.length);
  for (const { id, setup, page } of frameworks)
    assert.ok(
      [...setup, page].some(({ code }) => /theme[-_]?space/i.test(code)),
      id,
    );
});

test("a framework is online only in a mode that says so", () => {
  const code = (steps: ReturnType<typeof stepsFor>) =>
    [steps.add, ...[...steps.setup, steps.page].map((f) => f.code)].join("\n");
  for (const framework of frameworks)
    for (const mode of modesOf(framework)) {
      const said = code(stepsFor(framework, mode)),
        { id } = framework;
      assert.equal(
        /\bonline\b/.test(said),
        mode !== "offline",
        `${id} ${mode}`,
      );
      // Every panel signs in the same way, so there's nothing to choose.
      assert.doesNotMatch(said, /sign-?in\b/i, `${id} ${mode}`);
    }
});

test("only the lines a mode changes are pointed out", () => {
  assert.deepEqual(newLines("a\n\n  <B online />\nc", "a\n\n<B />\n  c"), [2]);
  assert.deepEqual(newLines("a\n\nb"), [0, 1, 2]);
});

test("each page's address opens that page", () => {
  for (const { view } of navigation) {
    assert.deepEqual(readPath(viewPath(view)), { view, id: undefined });
    assert.ok(existsSync(new URL(`../app/${view}/page.tsx`, import.meta.url)));
  }
  assert.deepEqual(readPath(viewPath("home")), { view: "home" });
  assert.deepEqual(readPath(viewPath("apps", "neovim")), {
    view: "apps",
    id: "neovim",
  });
  assert.deepEqual(readPath(viewPath("developers", "next")), {
    view: "developers",
    id: "next",
  });
  assert.deepEqual(readPath(viewPath("theme", "abcd-efgh")), {
    view: "theme",
    id: "abcd-efgh",
  });
});

test("the Apps page for one theme has the theme in its address", () => {
  assert.equal(getPath("studio"), "/apps?theme=studio");
  const url = new URL(getPath("preset-nord", "ghostty"), "https://a.test");
  assert.deepEqual(readPath(url.pathname), { view: "apps", id: "ghostty" });
  assert.equal(url.searchParams.get("theme"), "preset-nord");
});

test("an app is added the preferred way, or the next best it has", () => {
  const of = (id: string) => findApp(id)!;
  assert.equal(bestWay(of("kitty"), true, ["plugin", "file", "hub"]), "plugin");
  assert.equal(bestWay(of("kitty"), true, ["hub", "file", "plugin"]), "hub");
  assert.equal(bestWay(of("kitty"), true), "file");
  assert.equal(bestWay(of("ghostty"), true, ["plugin", "hub", "file"]), "hub");
  assert.equal(bestWay(of("claude"), true), "plugin");
  // A plugin doesn't have someone's own theme.
  assert.equal(bestWay(of("claude"), false, ["plugin", "file", "hub"]), "hub");
  for (const app of [...apps, ...projects])
    for (const builtIn of [true, false])
      assert.ok(bestWay(app, builtIn), app.id);
});

test("several apps are in the address, and only ones there are", () => {
  const url = new URL(getPath("studio", ["kitty", "css"]), "https://a.test");
  assert.deepEqual(readPicked(url.searchParams.get("apps")), ["kitty", "css"]);
  assert.deepEqual(readPicked("kitty,nope"), ["kitty"]);
  assert.equal(readPicked(null), undefined);
});

test("several apps are one download, with a guide for every one", () => {
  const theme = { ...presets[0], name: "A <b> & co" };
  const picks = (
    [
      ["ghostty", "file"],
      ["kitty", "plugin"],
      ["claude", "hub"],
    ] as const
  ).map(([id, way]) => ({ app: findApp(id)!, way }));
  const pack = packFor(theme, picks, true);
  const guide = pack[0].content;
  assert.equal(pack[0].path, "Guide.html");
  assert.ok(pack.slice(1).every(({ path }) => path.startsWith("ghostty/")));
  for (const { app } of picks) assert.ok(guide.includes(`id="${app.id}"`));
  assert.ok(guide.includes("git clone") && !guide.includes("A <b>"));
  // Every file it links to is in the download.
  for (const [, path] of guide.matchAll(/href="(?!https?:|#)([^"]+)"/g))
    assert.ok(
      pack.some((file) => file.path === path),
      path,
    );
  const own = packFor(theme, picks, false);
  assert.ok(own.some(({ path }) => path === "theme.json"));
});

test("frameworks are listed best known first, each in a tab", () => {
  const at = (id: string) => frameworks.findIndex((one) => one.id === id);
  assert.equal(at("react"), 0);
  assert.ok(at("gpui") < at("parcel") && at("egui") < at("parcel"));
  assert.deepEqual(
    new Set(frameworks.map(({ group }) => group)),
    new Set(groups),
  );
  // One that isn't placed would come before React.
  assert.equal(frameworks.length, 36);
});
