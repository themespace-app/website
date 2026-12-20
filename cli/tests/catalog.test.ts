import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { presets } from "../../web/lib/theme";

const cli = fileURLToPath(new URL("../dist/themespace.mjs", import.meta.url));

test("a catalogue is made from a mix of themes, and made again", async (t) => {
  const home = await mkdtemp(join(tmpdir(), "themespace-test-"));
  const shared = { ...presets[1], id: "shared", name: "Shared one" };
  const asked: string[] = [];
  const server = createServer((request, response) => {
    asked.push(request.url!);
    const found = request.url === "/api/codes/KQMXHTZR";
    response.writeHead(found ? 200 : 404, { "Content-Type": "application/json" });
    response.end(
      JSON.stringify(found ? { code: "KQMXHTZR", access: "code", theme: shared } : {}),
    );
  });
  await new Promise<void>((ready) => server.listen(0, "127.0.0.1", ready));
  const origin = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
  t.after(async () => {
    server.close();
    await rm(home, { recursive: true, force: true });
  });
  const run = (cwd: string, ...args: string[]) =>
    new Promise<{ code: number; out: string }>((done) =>
      execFile(
        process.execPath,
        [cli, "catalog", ...args, "--server", origin],
        { cwd, env: { HOME: home, PATH: "/usr/bin:/bin", TMPDIR: home } },
        (error, stdout, stderr) =>
          done({ code: error ? Number(error.code) : 0, out: stdout + stderr }),
      ),
    );
  const file = join(home, "app/themes.json");
  const read = async () => JSON.parse(await readFile(file, "utf8"));
  await mkdir(join(home, "app"));
  const brand = { ...presets[0], id: "brand", name: "Brand" };
  await writeFile(join(home, "brand.theme.json"), JSON.stringify(brand));

  const made = await run(home, "app/themes.json", "brand.theme.json", "kqmx-htzr", "nord");
  assert.equal(made.code, 0, made.out);
  let catalog = await read();
  assert.deepEqual(catalog.from, ["../brand.theme.json", "kqmx-htzr", "nord"]);
  assert.deepEqual(
    catalog.themes.map((e: { theme: { id: string } }) => e.theme.id),
    ["brand", "shared", "nord"],
  );
  assert.equal(catalog.themes[0].code, undefined);
  assert.equal(catalog.themes[1].code, "KQMXHTZR");
  assert.match(catalog.themes[2].code, /^[B-Z]{5}$/);
  assert.deepEqual(asked, ["/api/codes/KQMXHTZR"], "shipped themes need no network");

  // From another folder, with nothing new and then with a change.
  assert.match((await run(join(home, "app"), "themes.json")).out, /^Nothing changed/);
  shared.name = "Shared two";
  assert.match((await run(home, "app/themes.json")).out, /Shared two is new or changed/);
  catalog = await read();
  assert.equal(catalog.themes[1].theme.name, "Shared two");

  // One that's missing leaves the file as it was, and so does a file that isn't one.
  const missing = await run(home, "app/themes.json", "nord", "BBBB-BBBB");
  assert.equal(missing.code, 1);
  assert.deepEqual(await read(), catalog);
  const wrong = await run(home, "brand.theme.json", "nord");
  assert.match(wrong.out, /isn't a catalogue, so it was left alone/);
  assert.equal(JSON.parse(await readFile(join(home, "brand.theme.json"), "utf8")).name, "Brand");

  const sets = await run(home, "all.json", "themespace", "tinted", "--json");
  assert.equal(sets.code, 0, sets.out);
  assert.ok(JSON.parse(sets.out).themes.length > 400);
});
