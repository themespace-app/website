import { packFor } from "../lib/guide";
import { readTar } from "../lib/plugin-source";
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
  assert.equal(
    bestWay(of("kitty"), { builtIn: true }, ["plugin", "file", "hub"]),
    "plugin",
  );
  assert.equal(
    bestWay(of("kitty"), { builtIn: true }, ["hub", "file", "plugin"]),
    "hub",
  );
  assert.equal(bestWay(of("kitty"), { builtIn: true }), "hub");
  assert.equal(
    bestWay(of("ghostty"), { builtIn: true }, ["plugin", "hub", "file"]),
    "hub",
  );
  assert.equal(bestWay(of("claude"), { builtIn: true }), "hub");
  assert.equal(bestWay(of("css"), { builtIn: true }), "file");
  // A plugin doesn't have someone's own theme.
  assert.equal(
    bestWay(of("claude"), { builtIn: false }, ["plugin", "file", "hub"]),
    "file",
  );
  // Every plugin finds the ones with a code online, but VS Code's.
  const shared = { builtIn: false, code: "BCDFGHJK" };
  for (const app of apps.filter((one) => one.plugin))
    assert.equal(
      bestWay(app, shared, ["plugin", "hub"]),
      app.id === "vscode" ? "hub" : "plugin",
      app.id,
    );
  for (const app of [...apps, ...projects])
    for (const builtIn of [true, false])
      assert.ok(bestWay(app, { builtIn }), app.id);
});

test("the plugins' guide says how to find a shared theme online", () => {
  const shared = { builtIn: false, code: "BCDFGHJK" };
  const made = packFor(presets[0], "plugin", [findApp("neovim")!], [], shared);
  assert.match(String(made[0].content), /paste <code>BCDF-GHJK<\/code>/);
});

test("several apps are in the address, and only ones there are", () => {
  const url = new URL(getPath("studio", ["kitty", "css"]), "https://a.test");
  assert.deepEqual(readPicked(url.searchParams.get("apps")), ["kitty", "css"]);
  assert.deepEqual(readPicked("kitty,nope"), ["kitty"]);
  assert.equal(readPicked(null), undefined);
});

test("a stage's download has a guide for every app, and only real links", () => {
  const theme = { ...presets[0], name: "A <b> & co" },
    of = (...ids: string[]) => ids.map((id) => findApp(id)!);
  const files = packFor(theme, "file", of("ghostty", "kitty"));
  const plugins = packFor(theme, "plugin", of("kitty", "claude"), [
    { path: "kitty/kitty-themespace/themespace.py", content: "" },
  ]);
  for (const pack of [files, plugins]) {
    const guide = String(pack[0].content);
    assert.equal(pack[0].path, "Guide.html");
    assert.ok(!guide.includes("A <b>"));
    for (const [, path] of guide.matchAll(/href="(?!https?:|#)([^"]+)"/g))
      assert.ok(
        pack.some((file) => file.path === path),
        path,
      );
  }
  assert.match(String(files[0].content), /id="ghostty"[^]*id="kitty"/);
  const guide = String(plugins[0].content);
  // What's in the ZIP is copied; the rest is installed from its line.
  assert.ok(guide.includes("<code>kitty/kitty-themespace</code>"));
  assert.ok(!guide.includes("git clone") && guide.includes("/plugin install"));
});

test("a plugin that is cloned can also be copied to the same place", () => {
  for (const { id, plugin } of apps)
    for (const { code, copy } of plugin?.steps ?? [])
      if (/^(git clone (?!--recurse)|curl)/.test(code))
        assert.ok(copy && code.includes(copy.to + copy.name), id);
});

test("a plugin's files are read from GitHub's archive, and stay programs", () => {
  const entry = (name: string, text: string, mode: string, type = "0") => {
    const head = Buffer.alloc(512),
      body = Buffer.alloc(Math.ceil(text.length / 512) * 512);
    head.write(name, 0);
    head.write(mode, 100);
    head.write(text.length.toString(8).padStart(11, "0"), 124);
    head.write(type, 156);
    body.write(text);
    return Buffer.concat([head, body]);
  };
  const tar = Buffer.concat([
    entry("pax_global_header", "52 comment=x\n", "0000666", "g"),
    entry("rofi-main/", "", "0000775", "5"),
    entry("rofi-main/.github/check.yml", "no", "0000664"),
    entry("rofi-main/themespace", "#!/bin/sh\n", "0000775"),
    entry("rofi-main/README.md", "Hi", "0000664"),
    Buffer.alloc(1024),
  ]);
  assert.deepEqual(readTar(tar), [
    {
      path: "themespace",
      base64: Buffer.from("#!/bin/sh\n").toString("base64"),
      run: true,
    },
    { path: "README.md", base64: "SGk=", run: false },
  ]);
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
