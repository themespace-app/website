import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import Database from "better-sqlite3";
import { Buffer } from "node:buffer";
import { setTimeout as delay } from "node:timers/promises";
import { presets } from "@core/theme";
import { starterPacks } from "@core/fonts";
import { cpSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// An isolated local Worker and database keep test publications out of the preview.
const origin = "http://127.0.0.1:5180";
const production = process.argv.includes("--production");
const temporaryData = production
  ? mkdtempSync(join(tmpdir(), "themespace-api-"))
  : undefined;
// Run the artifact outside this repository so missing packaged dependencies
// cannot accidentally resolve from the development node_modules directory.
const productionApp = temporaryData ? join(temporaryData, "app") : undefined;
if (productionApp)
  cpSync("dist/standalone", productionApp, { recursive: true });
const server = spawn(
  process.execPath,
  production
    ? [join(productionApp!, "scripts/start-production.mjs")]
    : [
        "node_modules/vite/bin/vite.js",
        "--port",
        "5180",
        "--strictPort",
        "--host",
        "127.0.0.1",
      ],
  {
    ...(productionApp ? { cwd: productionApp } : {}),
    env: {
      ...process.env,
      THEMESPACE_TEST: "1",
      // Let these past the dev server's own guard, so the routes' guard is what's tested.
      THEMESPACE_DEV_ORIGINS:
        "0a1b2c3d-0000-4000-8000-000000000000,abc.evil.example,abcdef,unrelated.example,null",
      CLOUDFLARE_LOAD_DEV_VARS_FROM_DOT_ENV: "false",
      BETTER_AUTH_SECRET: Buffer.from(randomBytes(32)).toString("base64"),
      ...(production
        ? {
            NODE_ENV: "production",
            PORT: "5180",
            HOST: "127.0.0.1",
            DATABASE_PATH: join(temporaryData!, "themespace.sqlite"),
            BETTER_AUTH_URL: origin,
            SITE_URL: origin,
          }
        : {}),
    },
    detached: true,
    stdio: ["ignore", "pipe", "pipe"],
  },
);
let output = "",
  started = false;
server.stdout.on("data", (chunk) => {
  output = (output + chunk).slice(-20_000);
  if (String(chunk).includes("http://127.0.0.1:5180")) started = true;
});
server.stderr.on("data", (chunk) => {
  output = (output + chunk).slice(-20_000);
});
const source = {
  ...structuredClone(presets[2]),
  id: "test-" + crypto.randomUUID(),
  // Its own name, because the Worker's local database outlives a run.
  name: "API verification fixture " + crypto.randomUUID(),
};
async function json(response: Response) {
  return (await response.json()) as Record<string, unknown>;
}
const email = `themespace-${crypto.randomUUID()}@example.invalid`;
const password = Buffer.from(randomBytes(24)).toString("base64url");
const authHeaders = {
  "Content-Type": "application/json",
  Origin: origin,
  "CF-Connecting-IP": "192.0.2.10",
};
function cookies(response: Response) {
  return response.headers
    .getSetCookie()
    .map((value) => value.split(";")[0])
    .join("; ");
}
async function authRequest(
  path: string,
  body: unknown,
  extra: Record<string, string> = {},
) {
  return fetch(origin + "/api/auth/" + path, {
    method: "POST",
    headers: {
      ...authHeaders,
      ...extra,
      ...(production
        ? {
            "X-Real-IP":
              extra["CF-Connecting-IP"] || authHeaders["CF-Connecting-IP"],
          }
        : {}),
    },
    body: JSON.stringify(body),
  });
}
try {
  const deadline = Date.now() + 240_000;
  while (!started && Date.now() < deadline && server.exitCode === null)
    await delay(250);
  assert.ok(started, output);
  let response = await fetch(origin + "/api/session");
  const face = await fetch(origin + "/typefaces/lora-latin-wght-normal.woff2");
  assert.equal(face.status, 200, "Typefaces are served by the site itself");
  assert.equal(
    Buffer.from(await face.arrayBuffer())
      .subarray(0, 4)
      .toString(),
    "wOF2",
  );
  assert.equal(response.status, 200);
  assert.equal((await json(response)).user, null);
  for (const [path, method] of [
    ["/api/draft", "GET"],
    ["/api/draft", "PUT"],
    ["/api/themes", "POST"],
  ]) {
    response = await fetch(origin + path, {
      method,
      ...(method !== "GET" ? { body: JSON.stringify(source) } : {}),
    });
    assert.equal(response.status, 401, path);
  }
  response = await fetch(origin + "/api/draft", {
    headers: {
      "oai-authenticated-user-id": "spoofed",
      "oai-authenticated-user-email": "test@example.invalid",
    },
  });
  assert.equal(
    response.status,
    401,
    "Identity headers must never authenticate an account",
  );
  response = await fetch(origin + "/api/draft", {
    headers: {
      Cookie: "__sites_local_auth=1; themespace.session_token=forged",
    },
  });
  assert.equal(
    response.status,
    401,
    "A development identity or forged cookie cannot access drafts",
  );
  response = await authRequest(
    "sign-up/email",
    { name: "API Tester", email, password },
    { Origin: "https://unrelated.example" },
  );
  assert.equal(response.status, 403, "Sign-up rejects untrusted origins");
  response = await authRequest("sign-up/email", {
    name: "API Tester",
    email,
    password: "short",
  });
  assert.equal(response.status, 400, "Better Auth enforces password length");
  response = await authRequest("sign-up/email", {
    name: "API Tester",
    email,
    password,
  });
  assert.equal(response.status, 200, await response.clone().text());
  const cookie = cookies(response);
  assert.match(cookie, /themespace.session_token=/);
  assert.match(response.headers.get("set-cookie")!, /httponly/i);
  assert.match(response.headers.get("set-cookie")!, /samesite=lax/i);
  response = await fetch(origin + "/api/session", {
    headers: { Cookie: cookie },
  });
  const account = (await json(response)).user as {
    id: string;
    displayName: string;
    email: string;
    emailVerified: boolean;
  };
  assert.equal(account.email, email);
  assert.equal(account.displayName, "API Tester");
  assert.equal(account.emailVerified, false);
  assert.ok(!("token" in account) && !("password" in account));
  const headers = {
    "Content-Type": "application/json",
    Cookie: cookie,
    Origin: origin,
    "X-ThemeSpace-Owner": account.id,
  };
  response = await fetch(origin + "/api/draft", {
    method: "PUT",
    headers: { ...headers, "X-ThemeSpace-Owner": "another-account" },
    body: JSON.stringify(source),
  });
  assert.equal(
    response.status,
    409,
    "A stale tab cannot save after the account changes",
  );
  response = await fetch(origin + "/api/draft", {
    method: "PUT",
    headers: { ...headers, Origin: "https://unrelated.example" },
    body: JSON.stringify(source),
  });
  assert.equal(response.status, 403);
  response = await fetch(origin + "/api/draft", {
    method: "PUT",
    headers,
    body: JSON.stringify({ ...source, targets: ["not-supported"] }),
  });
  assert.equal(response.status, 400);
  response = await fetch(origin + "/api/draft", {
    method: "PUT",
    headers,
    body: "x".repeat(65_537),
  });
  assert.equal(response.status, 413);
  response = await fetch(origin + "/api/draft", {
    method: "PUT",
    headers,
    body: JSON.stringify(source),
  });
  assert.equal(response.status, 200);
  response = await fetch(origin + "/api/draft?owner_id=someone-else", {
    headers,
  });
  const saved = await json(response);
  assert.deepEqual(saved.theme, source);
  assert.match(response.headers.get("cache-control") ?? "", /no-store/);
  const versions = await Promise.all(
    Array.from({ length: 4 }, async (_, i) => {
      const r = await fetch(origin + "/api/themes", {
        method: "POST",
        headers,
        body: JSON.stringify({ ...source, description: `Edit ${i}` }),
      });
      assert.equal(r.status, 201);
      return (await json(r)) as {
        id: string;
        version: number;
        theme: typeof source;
      };
    }),
  );
  assert.deepEqual(versions.map((v) => v.version).sort(), [1, 2, 3, 4]);
  const first = versions.find((v) => v.version === 1)!,
    newest = versions.find((v) => v.version === 4)!;
  response = await fetch(origin + "/api/themes", {
    method: "POST",
    headers,
    body: JSON.stringify(newest.theme),
  });
  assert.equal(
    (await json(response)).version,
    4,
    "Publishing the same theme again adds no version",
  );
  const edited = structuredClone(source);
  edited.modes.dark!.accent = "#ff0000";
  response = await fetch(origin + "/api/draft", {
    method: "PUT",
    headers,
    body: JSON.stringify(edited),
  });
  assert.equal(response.status, 200);
  response = await fetch(origin + "/api/themes/" + first.id);
  assert.deepEqual(
    (await json(response)).theme,
    first.theme,
    "Published snapshots remain immutable",
  );
  response = await fetch(origin + "/api/themes");
  const catalog = await json(response);
  const entries = (
    catalog.themes as { id: string; theme: typeof source; code: string }[]
  ).filter((item) => item.theme.id === source.id);
  assert.deepEqual(
    entries.map((item) => item.id),
    [newest.id],
    "Explore lists the newest version",
  );
  const listed = entries[0];
  assert.match(listed.code, /^[B-DF-HJ-NP-TV-Z]{8}$/);
  // A code opens the theme, for anyone as it's public, however it's typed.
  const spaced = `${listed.code.slice(0, 4)}-${listed.code.slice(4)}`;
  response = await fetch(origin + "/api/codes/" + spaced.toLowerCase());
  assert.deepEqual(await json(response), {
    code: listed.code,
    theme: newest.theme,
    access: "public",
    mine: false,
  });
  for (const missing of ["BBBBB", "nope"])
    assert.equal(
      (await fetch(origin + "/api/codes/" + missing)).status,
      404,
      missing,
    );
  const search = async (q: string) =>
    (
      (await json(
        await fetch(origin + "/api/themes?q=" + encodeURIComponent(q)),
      )) as { themes: unknown[] }
    ).themes.length;
  assert.equal(await search(source.name.toUpperCase()), 1);
  assert.equal(await search("%"), 0, "Wildcards are plain text");
  // Plugins find it too, by its name or its code, and by what ThemeSpace calls its own.
  const forPlugins = async (q: string) => {
    const r = await fetch(
      origin + "/api/plugins/neovim/themes?q=" + encodeURIComponent(q),
    );
    assert.equal(r.status, 200);
    return ((await json(r)).themes as { id: string; name: string }[]).map(
      ({ id }) => id,
    );
  };
  assert.deepEqual(await forPlugins(source.name), [listed.code]);
  assert.deepEqual(await forPlugins(spaced), [listed.code]);
  assert.ok((await forPlugins("nord")).includes("nord"));
  const recent = await forPlugins("");
  assert.ok(recent.includes(listed.code) && !recent.includes("nord"));
  assert.equal(
    (await fetch(origin + "/api/plugins/nope/themes")).status,
    404,
    "An app without a plugin",
  );
  // Font packs publish like themes: versioned, and never changed afterwards.
  const pack = starterPacks[0];
  for (const [init, status] of [
    [{ body: JSON.stringify(pack) }, 401],
    [
      {
        headers: { ...headers, Origin: "https://unrelated.example" },
        body: JSON.stringify(pack),
      },
      403,
    ],
    [
      {
        headers: {
          ...headers,
          Origin: "chrome-extension://abcdef",
          "X-ThemeSpace-Companion": "1",
        },
        body: JSON.stringify(pack),
      },
      403,
    ],
    [
      { headers, body: JSON.stringify({ ...pack, fonts: { body: "x;}*{}" } }) },
      400,
    ],
    [{ headers, body: JSON.stringify(pack) }, 201],
    [{ headers, body: JSON.stringify(pack) }, 201],
  ] as [RequestInit, number][]) {
    response = await fetch(origin + "/api/fonts", { method: "POST", ...init });
    assert.equal(response.status, status, await response.clone().text());
  }
  assert.equal((await json(response)).version, 2);
  response = await fetch(origin + "/api/fonts");
  assert.ok(((await json(response)).packs as unknown[]).length >= 2);

  // The library: private, revision-checked, and open to the Companion only.
  const itemURL = `${origin}/api/library/fonts/${pack.id}`;
  const companion = {
    ...headers,
    Origin: "moz-extension://0a1b2c3d-0000-4000-8000-000000000000",
    "X-ThemeSpace-Companion": "1",
  };
  const put = (
    revision: number | null,
    with_: Record<string, string>,
    item: unknown = pack,
  ) =>
    fetch(itemURL, {
      method: "PUT",
      headers: with_,
      body: JSON.stringify({ item, revision }),
    });
  response = await fetch(itemURL, {
    method: "PUT",
    body: JSON.stringify({ item: pack, revision: null }),
  });
  assert.equal(response.status, 401);
  response = await fetch(origin + "/api/library");
  assert.equal(response.status, 401);
  const { "X-ThemeSpace-Companion": _header, ...noHeader } = companion;
  const { "X-ThemeSpace-Owner": _owner, ...noOwner } = companion;
  const { Cookie: _cookie, ...noCookie } = companion;
  for (const [given, status] of [
    [
      {
        ...headers,
        Origin: "https://unrelated.example",
        "X-ThemeSpace-Companion": "1",
      },
      403,
    ],
    [{ ...headers, Origin: "null" }, 403],
    [{ ...companion, Origin: "chrome-extension://abc.evil.example" }, 403],
    [noHeader, 403],
    [noOwner, 403],
    [noCookie, 401],
    [{ ...companion, "X-ThemeSpace-Owner": "another-account" }, 409],
  ] as [Record<string, string>, number][]) {
    response = await put(null, given);
    assert.equal(response.status, status, JSON.stringify(given.Origin));
  }
  response = await put(null, companion);
  assert.equal(response.status, 200, await response.clone().text());
  const revision = (await json(response)).revision as number;
  assert.equal(
    (await put(null, companion)).status,
    409,
    "Creating never overwrites",
  );
  assert.equal(
    (await put(revision - 1, headers)).status,
    409,
    "A stale revision never overwrites",
  );
  assert.equal(
    (await put(revision, headers, { ...pack, id: "other" })).status,
    400,
  );
  response = await put(revision, headers, { ...pack, name: "Renamed" });
  assert.equal((await json(response)).revision, revision + 1);
  response = await fetch(origin + "/api/library", { headers });
  assert.deepEqual((await json(response)).items, [
    {
      kind: "fonts",
      id: pack.id,
      item: { ...pack, name: "Renamed" },
      revision: revision + 1,
    },
  ]);
  response = await fetch(origin + "/api/draft", {
    method: "PUT",
    headers: companion,
    body: JSON.stringify(source),
  });
  assert.equal(response.status, 403, "The Companion still can't write drafts");
  response = await fetch(origin + "/api/themes", {
    method: "POST",
    headers: companion,
    body: JSON.stringify(source),
  });
  assert.equal(response.status, 403, "The Companion still can't publish");
  response = await fetch(`${itemURL}?revision=${revision}`, {
    method: "DELETE",
    headers: companion,
  });
  assert.equal(response.status, 409);
  response = await fetch(`${itemURL}?revision=${revision + 1}`, {
    method: "DELETE",
    headers: companion,
  });
  assert.equal(response.status, 200);
  response = await put(null, companion);
  assert.ok(
    ((await json(response)).revision as number) > revision + 1,
    "Revisions never repeat",
  );
  response = await fetch(origin + "/api/library/theme/../x", {
    method: "PUT",
    headers,
    body: "{}",
  });
  assert.notEqual(response.status, 200);
  // Favorites: the account's own, and only what every device could show.
  const star = (id: string, method = "PUT", with_: HeadersInit = headers) =>
    fetch(`${origin}/api/favorites/${id}`, { method, headers: with_ });
  const starred = async (with_: HeadersInit = headers) =>
    (await json(await fetch(origin + "/api/favorites", { headers: with_ })))
      .favorites;
  assert.equal((await fetch(origin + "/api/favorites")).status, 401);
  assert.equal((await star("preset-nord", "PUT", {})).status, 401);
  assert.equal(
    (
      await star("preset-nord", "PUT", {
        ...headers,
        Origin: "https://unrelated.example",
      })
    ).status,
    403,
  );
  assert.equal((await star("own-mine")).status, 404);
  for (const id of ["preset-nord", "KQMXHTZR", "preset-nord"]) {
    assert.equal((await star(id)).status, 200);
    // They're ordered by the clock.
    await new Promise((done) => setTimeout(done, 5));
  }
  assert.deepEqual(await starred(), ["KQMXHTZR", "preset-nord"]);
  assert.equal((await star("KQMXHTZR", "DELETE")).status, 200);
  assert.deepEqual(await starred(), ["preset-nord"]);
  response = await fetch(origin + "/api/themes/absent-theme");
  assert.equal(response.status, 404);
  response = await authRequest(
    "sign-up/email",
    { name: "Other account", email: `other-${email}`, password },
    { "CF-Connecting-IP": "192.0.2.20" },
  );
  assert.equal(response.status, 200, await response.clone().text());
  const otherCookie = cookies(response);
  response = await fetch(origin + "/api/draft?owner_id=" + account.id, {
    headers: { Cookie: otherCookie },
  });
  assert.equal(
    (await json(response)).theme,
    null,
    "Accounts cannot read another user's private draft",
  );
  response = await fetch(origin + "/api/library", {
    headers: { Cookie: otherCookie },
  });
  assert.deepEqual((await json(response)).items, [], "Libraries are private");
  assert.deepEqual(await starred({ Cookie: otherCookie }), []);

  // Signing a device in with a code: the CLI asks, a person approves here.
  type Code = { device_code: string; user_code: string };
  const askToSignIn = async (client = "themespace-cli", scope?: string) =>
    authRequest("device/code", { client_id: client, scope }, { Origin: "" });
  const collect = (code: Code, client = "themespace-cli") =>
    authRequest("device/token", {
      grant_type: "urn:ietf:params:oauth:grant-type:device_code",
      device_code: code.device_code,
      client_id: client,
    });
  const decide = (code: Code, action: "approve" | "deny", with_ = cookie) =>
    authRequest(
      "device/" + action,
      { userCode: code.user_code },
      { Cookie: with_ },
    );
  const open = (code: Code, with_: string) =>
    fetch(`${origin}/api/auth/device?user_code=${code.user_code}`, {
      headers: { Cookie: with_ },
    });
  assert.equal((await askToSignIn("someone-else")).status, 400);
  assert.equal((await askToSignIn("themespace-panel")).status, 200);
  response = await askToSignIn();
  assert.equal(response.status, 200, await response.clone().text());
  const code = (await json(response)) as Code & { verification_uri: string };
  assert.equal(code.verification_uri, origin + "/device");
  assert.equal(
    (await json(await collect(code))).error,
    "authorization_pending",
  );
  assert.notEqual((await decide(code, "approve", "")).status, 200);
  assert.equal((await open(code, cookie)).status, 200);
  assert.equal(
    (await decide(code, "approve", otherCookie)).status,
    403,
    "Only the account that opened the code can approve it",
  );
  response = await authRequest(
    "device/approve",
    { userCode: code.user_code },
    { Cookie: cookie, Origin: "https://unrelated.example" },
  );
  assert.equal(response.status, 403, "Another site can't approve a code");
  assert.equal((await decide(code, "approve")).status, 200);
  await delay(5_100);
  response = await collect(code);
  assert.equal(response.status, 200, await response.clone().text());
  assert.equal(response.headers.get("set-auth-token"), null);
  const token = (await json(response)).access_token as string;
  await delay(5_100);
  assert.equal((await collect(code)).status, 400, "A code works once");
  const device = { Authorization: `Bearer ${token}` };
  response = await fetch(origin + "/api/session", { headers: device });
  assert.deepEqual(
    Object.keys((await json(response)).user as object),
    ["id", "displayName"],
    "A device isn't told the email address",
  );
  response = await fetch(origin + "/api/library", { headers: device });
  assert.equal(response.status, 200);
  assert.equal(((await json(response)).items as unknown[]).length, 1);
  for (const [path, init] of [
    [
      itemURL,
      { method: "PUT", body: JSON.stringify({ item: pack, revision: null }) },
    ],
    [itemURL + "?revision=1", { method: "DELETE" }],
    [origin + "/api/draft", {}],
    [origin + "/api/draft", { method: "PUT", body: JSON.stringify(source) }],
    [origin + "/api/themes", { method: "POST", body: JSON.stringify(source) }],
    [
      origin + "/api/auth/update-user",
      { method: "POST", body: JSON.stringify({ name: "Taken over" }) },
    ],
  ] as [string, RequestInit][]) {
    for (const credentials of [
      device,
      { Cookie: `themespace.session_token=${token}` },
    ]) {
      response = await fetch(path, {
        ...init,
        headers: { "Content-Type": "application/json", ...credentials },
      });
      assert.ok(
        [401, 403].includes(response.status),
        `A device's token can't ${init.method ?? "GET"} ${path}: ${response.status}`,
      );
    }
  }
  // The hub's sign-in is the only one that saves themes, and it only does that.
  const hubCode = (await json(await askToSignIn("themespace-hub"))) as Code;
  assert.equal((await open(hubCode, cookie)).status, 200);
  assert.equal((await decide(hubCode, "approve")).status, 200);
  assert.equal(
    (await collect(hubCode, "themespace-panel")).status,
    400,
    "Another app can't collect the hub's sign-in",
  );
  await delay(5_100);
  const hub = {
    Authorization: `Bearer ${(await json(await collect(hubCode, "themespace-hub"))).access_token as string}`,
  };
  const hubTheme = {
    ...structuredClone(source),
    id: "hub-" + crypto.randomUUID(),
  };
  const hubSaves = (
    revision: number | null,
    path = "theme/" + hubTheme.id,
    item: unknown = hubTheme,
    more = {},
  ) =>
    fetch(`${origin}/api/library/${path}`, {
      method: "PUT",
      headers: { "Content-Type": "application/json", ...hub, ...more },
      body: JSON.stringify({ item, revision }),
    });
  response = await hubSaves(null);
  assert.equal(response.status, 200, await response.clone().text());
  const hubRevision = (await json(response)).revision as number;
  assert.equal(
    (await hubSaves(null)).status,
    409,
    "It never saves over blindly",
  );
  assert.equal((await hubSaves(hubRevision)).status, 200);
  assert.equal(
    (
      (await json(await fetch(origin + "/api/library", { headers: hub })))
        .items as { id: string; sharing?: { access: string } }[]
    ).find((item) => item.id === hubTheme.id)?.sharing?.access,
    "private",
  );
  assert.equal(
    (await hubSaves(null, "fonts/" + pack.id, pack)).status,
    403,
    "The hub saves themes, not fonts",
  );
  assert.equal(
    (
      await hubSaves(null, undefined, undefined, {
        Origin: "https://evil.example",
      })
    ).status,
    403,
    "Not from a web page",
  );
  for (const [path, init] of [
    [
      `/api/library/theme/${hubTheme.id}?revision=${hubRevision + 1}`,
      { method: "DELETE" },
    ],
    ["/api/apps", {}],
    ["/api/draft", {}],
    ["/api/draft", { method: "PUT", body: JSON.stringify(source) }],
    ["/api/themes", { method: "POST", body: JSON.stringify(source) }],
  ] as [string, RequestInit][]) {
    response = await fetch(origin + path, {
      ...init,
      headers: { "Content-Type": "application/json", ...hub },
    });
    assert.ok(
      [401, 403].includes(response.status),
      `The hub can't ${init.method ?? "GET"} ${path}: ${response.status}`,
    );
  }
  response = await fetch(
    `${origin}/api/library/theme/${hubTheme.id}?revision=${hubRevision + 1}`,
    { method: "DELETE", headers },
  );
  assert.equal(response.status, 200, await response.clone().text());
  // Every signed-in app is listed for its owner, who can sign one out.
  const signApp = async (scope?: string) => {
    const asked = (await json(
      await askToSignIn("themespace-panel", scope),
    )) as Code;
    assert.equal((await open(asked, cookie)).status, 200);
    assert.equal((await decide(asked, "approve")).status, 200);
    const got = await json(await collect(asked, "themespace-panel"));
    return { Authorization: `Bearer ${got.access_token as string}` };
  };
  const apps = async (with_ = cookie) =>
    (
      (await json(
        await fetch(origin + "/api/apps", { headers: { Cookie: with_ } }),
      )) as { apps: { id: string; name: string; usedAt: number }[] }
    ).apps;
  const notebook = await signApp(" Note\u202ebook\n" + "x".repeat(80));
  const unnamed = await signApp();
  const signedIn = await apps();
  assert.deepEqual(signedIn.map((app) => app.name).sort(), [
    "An app",
    "Note book " + "x".repeat(50),
    "The ThemeSpace hub",
    "The themespace command",
  ]);
  assert.ok(
    signedIn.every((app) => Math.abs(Date.now() - app.usedAt) < 60_000),
  );
  assert.ok(!JSON.stringify(signedIn).includes(token), "No token is listed");
  assert.deepEqual(await apps(otherCookie), [], "Only the owner sees them");
  assert.equal((await fetch(origin + "/api/apps")).status, 401);
  response = await fetch(origin + "/api/apps", { headers: notebook });
  assert.equal(response.status, 401, "An app can't list the others");
  const notebookId = signedIn.find((app) => app.name.startsWith("Note"))!.id;
  const endApp = (with_: Record<string, string>) =>
    fetch(`${origin}/api/apps/${notebookId}`, {
      method: "DELETE",
      headers: with_,
    });
  const appWorks = async (with_: Record<string, string>) =>
    (await fetch(origin + "/api/library", { headers: with_ })).status;
  await endApp({ Cookie: otherCookie });
  assert.equal((await endApp(unnamed)).status, 401);
  response = await endApp({ Cookie: cookie, Origin: "https://evil.example" });
  assert.equal(response.status, 403);
  assert.equal(await appWorks(notebook), 200, "Only its owner signs it out");
  assert.equal((await endApp({ Cookie: cookie })).status, 200);
  assert.equal(await appWorks(notebook), 401);
  assert.equal(await appWorks(unnamed), 200, "The others stay signed in");
  if (production) {
    const db = new Database(join(temporaryData!, "themespace.sqlite"));
    const days = (where: string) =>
      (
        db
          .prepare(
            `SELECT (expires_at - ?) / 86400000.0 AS days FROM auth_session WHERE ${where}`,
          )
          .all(Date.now()) as { days: number }[]
      ).map((row) => Math.round(row.days));
    assert.ok(days("app IS NOT NULL").every((left) => left === 90));
    assert.ok(days("app IS NULL").every((left) => left === 7));
    // Using an app keeps it, and says when; one left alone too long is out.
    const appToken = unnamed.Authorization.slice(7);
    const set = (expires: number) =>
      db
        .prepare(
          "UPDATE auth_session SET expires_at = ?, updated_at = 1 WHERE token = ?",
        )
        .run(expires, appToken);
    set(Date.now() + 86_400_000);
    assert.equal(await appWorks(unnamed), 200);
    assert.deepEqual(days(`token = '${appToken}' AND updated_at > 1`), [90]);
    set(Date.now() - 1);
    assert.equal(await appWorks(unnamed), 401);
    assert.equal((await apps()).length, 2, "The command and the hub are left");
    const browser = db
      .prepare("SELECT token FROM auth_session WHERE app IS NULL")
      .get() as { token: string };
    db.close();
    assert.equal(
      await appWorks({ Authorization: `Bearer ${browser.token}` }),
      401,
      "A browser's session isn't an app's token",
    );
  }
  // A saved theme's code opens it for its owner; sharing decides who else.
  const mine = {
    ...structuredClone(source),
    id: "mine-" + crypto.randomUUID(),
    name: "Mine " + crypto.randomUUID(),
  };
  let savedRevision: number | null = null;
  const saveMine = async (description: string) => {
    const r = await fetch(`${origin}/api/library/theme/${mine.id}`, {
      method: "PUT",
      headers,
      body: JSON.stringify({
        item: { ...mine, description },
        revision: savedRevision,
      }),
    });
    assert.equal(r.status, 200, await r.clone().text());
    savedRevision = (await json(r)).revision as number;
  };
  const sharing = async () =>
    (
      (await json(await fetch(origin + "/api/library", { headers }))).items as {
        id: string;
        sharing: { code: string; access: string; changed: boolean };
      }[]
    ).find((i) => i.id === mine.id)!.sharing;
  const setAccess = (
    access: string,
    with_: Record<string, string> = headers,
    id = mine.id,
  ) =>
    fetch(`${origin}/api/sharing/${id}`, {
      method: "PUT",
      headers: with_,
      body: JSON.stringify({ access }),
    });
  const other = { Cookie: otherCookie };
  await saveMine("One");
  const { code: myCode, access, changed } = await sharing();
  assert.deepEqual([access, changed], ["private", false]);
  const opened = async (with_: Record<string, string> = {}) => {
    const r = await fetch(origin + "/api/codes/" + myCode, { headers: with_ });
    const data = (await json(r)) as {
      theme?: { description: string };
      error?: string;
    };
    return data.theme?.description ?? r.status;
  };
  const pageStatus = async (path: string, with_: Record<string, string> = {}) =>
    (await fetch(origin + path, { headers: with_ })).status;
  assert.equal(await opened({ Cookie: cookie }), "One");
  assert.equal(
    await opened(device),
    "One",
    "A signed-in device can use it too",
  );
  assert.equal(await opened(), 404);
  assert.equal(await opened(other), 404, "A code isn't permission");
  // Apps on other sites may read what anyone can, refusals too, and no more.
  // The development server has its own rules for origins, so only the
  // production build is asked from another site.
  const elsewhere: HeadersInit = production
    ? { Origin: "https://app.example" }
    : {};
  for (const [path, allowed] of [
    ["/api/themes", "*"],
    ["/api/codes/" + myCode, "*"],
    ["/api/themes/not-one", "*"],
    ["/api/library", null],
  ] as const) {
    const r: Response = await fetch(origin + path, { headers: elsewhere });
    assert.equal(r.headers.get("Access-Control-Allow-Origin"), allowed, path);
    assert.equal(r.headers.get("Access-Control-Allow-Credentials"), null);
  }
  const theirs = await fetch(origin + "/api/library", {
    headers: { ...elsewhere, ...device },
  });
  assert.equal(theirs.status, 200);
  assert.equal(theirs.headers.get("Access-Control-Allow-Origin"), "*");
  // A desktop app's page may sign in and use its token, and nothing else.
  if (production)
    for (const [path, method, allowed] of [
      ["/api/auth/device/code", "POST", true],
      ["/api/auth/device/token", "POST", true],
      ["/api/session", "DELETE", true],
      ["/api/codes/" + myCode, "GET", true],
      ["/api/auth/device/approve", "POST", false],
      ["/api/auth/sign-in/email", "POST", false],
      ["/api/library", "GET", true],
      ["/api/library/theme/" + mine.id, "PUT", false],
      ["/api/sharing/" + mine.id, "PUT", false],
      ["/api/draft", "PUT", false],
    ] as const) {
      const r: Response = await fetch(origin + path, {
        method: "OPTIONS",
        headers: {
          Origin: "tauri://localhost",
          "Access-Control-Request-Method": method,
          "Access-Control-Request-Headers": "authorization",
        },
      });
      const names = r.headers.get("Access-Control-Allow-Headers") ?? "";
      assert.equal(
        r.headers.get("Access-Control-Allow-Origin"),
        allowed ? "*" : null,
        path,
      );
      assert.doesNotMatch(names, /x-themespace|\*/i, path);
    }
  assert.equal(await pageStatus("/themes/" + myCode, { Cookie: cookie }), 200);
  assert.equal(await pageStatus("/themes/" + myCode), 404);
  // An app's window shows a private theme to its owner only, and always says
  // which site asked.
  const handOver = async (
    with_: Record<string, string>,
    to = "https://app.example",
  ) =>
    (
      await fetch(`${origin}/open/${myCode}?to=${encodeURIComponent(to)}`, {
        headers: with_,
      })
    ).text();
  const owners = await handOver({ Cookie: cookie });
  assert.ok(owners.includes(mine.name) && owners.includes("app.example"));
  for (const page of [
    await handOver({}),
    await handOver(other),
    await handOver(device),
    await handOver({ Cookie: cookie }, "*"),
    await handOver({ Cookie: cookie }, "javascript:alert(1)"),
    await handOver({ Cookie: cookie }, "https://app.example/path"),
  ])
    assert.ok(!page.includes(mine.name));
  const refusal = async (code: string) =>
    (await fetch(origin + "/api/codes/" + code)).text();
  assert.equal(
    await refusal(myCode),
    await refusal("BBBBB"),
    "A private code looks like one nobody has",
  );
  // Plugins sign nobody in, so even its owner's finds nothing there.
  for (const q of [mine.name, myCode])
    assert.deepEqual(await forPlugins(q), [], "A private theme in a plugin");
  // Only the owner, from the site, can change it.
  assert.equal((await setAccess("public", {})).status, 401);
  assert.equal((await setAccess("public", device)).status, 401);
  assert.equal(
    (await setAccess("public", { ...headers, Origin: "https://evil.example" }))
      .status,
    403,
  );
  assert.equal((await setAccess("public", other)).status, 404);
  assert.equal((await setAccess("everyone")).status, 400);
  assert.equal((await setAccess("code", headers, "absent")).status, 404);
  // Anyone with the code: edits wait until they're shared, and it isn't listed.
  response = await setAccess("code");
  assert.deepEqual(await json(response), {
    code: myCode,
    access: "code",
    changed: false,
  });
  assert.equal(await opened(), "One");
  assert.equal(await search(mine.name), 0);
  assert.deepEqual(await forPlugins(mine.name), []);
  assert.deepEqual(await forPlugins(myCode), [myCode]);
  await saveMine("Two");
  assert.equal(await opened(), "One");
  assert.equal((await sharing()).changed, true);
  await setAccess("code");
  assert.equal(await opened(), "Two");
  // Public: on Explore, until it's private again.
  await setAccess("public");
  assert.equal(await search(mine.name), 1);
  const publicId = (
    (await json(
      await fetch(origin + "/api/themes?q=" + encodeURIComponent(mine.name)),
    )) as { themes: { id: string; code: string }[] }
  ).themes[0];
  assert.equal(publicId.code, myCode, "The code stays the same");
  assert.equal(await pageStatus("/api/themes/" + publicId.id), 200);
  await setAccess("private");
  assert.equal(await search(mine.name), 0);
  assert.deepEqual(await forPlugins(mine.name), []);
  for (const path of ["/api/themes/", "/themes/"])
    assert.equal(await pageStatus(path + publicId.id), 404, path);
  assert.equal(await opened(), 404);
  assert.equal(await opened({ Cookie: cookie }), "Two");
  // Deleting a shared theme closes it; saving it again brings its code back.
  await setAccess("public");
  assert.equal(await opened(), "Two");
  response = await fetch(
    `${origin}/api/library/theme/${mine.id}?revision=${savedRevision}`,
    { method: "DELETE", headers },
  );
  assert.equal(response.status, 200);
  assert.equal(await opened(), 404);
  assert.equal(await opened({ Cookie: cookie }), 404);
  assert.equal(await search(mine.name), 0);
  savedRevision = null;
  await saveMine("Three");
  assert.deepEqual(await sharing(), {
    code: myCode,
    access: "private",
    changed: false,
  });
  // Trying codes one after another is slowed down, for that address only.
  const guess = async (address: string, code = "BBBBB") =>
    (
      await fetch(origin + "/api/codes/" + code, {
        headers: { "CF-Connecting-IP": address, "X-Real-IP": address },
      })
    ).status;
  const guesses = [];
  for (let i = 0; i < 31; i++) guesses.push(await guess("192.0.2.50"));
  assert.equal(guesses[29], 404);
  assert.equal(guesses[30], 429);
  assert.equal(await guess("192.0.2.51"), 404);
  response = await fetch(origin + "/api/library", {
    headers: { Cookie: cookie, Authorization: "Bearer wrong" },
  });
  assert.equal(
    response.status,
    401,
    "A bad token never falls back to a cookie",
  );
  response = await fetch(origin + "/api/session", {
    method: "DELETE",
    headers: device,
  });
  assert.equal(response.status, 200);
  response = await fetch(origin + "/api/library", { headers: device });
  assert.equal(response.status, 401, "Signing out ends the token");
  response = await fetch(origin + "/api/session", {
    headers: { Cookie: cookie },
  });
  assert.ok((await json(response)).user, "and leaves the browser signed in");
  const refused = (await json(await askToSignIn())) as Code;
  assert.equal((await open(refused, cookie)).status, 200);
  assert.equal((await decide(refused, "deny")).status, 200);
  assert.equal((await json(await collect(refused))).error, "access_denied");
  if (production) {
    const late = (await json(await askToSignIn())) as Code;
    const db = new Database(join(temporaryData!, "themespace.sqlite"));
    db.prepare(
      "UPDATE auth_device_code SET expires_at = 1 WHERE user_code = ?",
    ).run(late.user_code);
    db.close();
    assert.equal((await json(await collect(late))).error, "expired_token");
  }
  response = await authRequest(
    "update-user",
    { name: "Renamed tester" },
    { Cookie: cookie },
  );
  assert.equal(response.status, 200);
  response = await fetch(origin + "/api/session", {
    headers: { Cookie: cookie },
  });
  assert.equal(
    ((await json(response)).user as { displayName: string }).displayName,
    "Renamed tester",
  );
  response = await authRequest("sign-in/email", {
    email,
    password: "incorrect-password",
  });
  assert.equal(response.status, 401);
  response = await authRequest("sign-in/email", { email, password });
  assert.equal(response.status, 200, await response.clone().text());
  const secondSession = cookies(response);
  response = await authRequest(
    "change-password",
    {
      currentPassword: "incorrect-password",
      newPassword: password + "new",
      revokeOtherSessions: true,
    },
    { Cookie: cookie },
  );
  assert.equal(response.status, 400);
  response = await authRequest(
    "change-password",
    {
      currentPassword: password,
      newPassword: password + "new",
      revokeOtherSessions: true,
    },
    { Cookie: cookie },
  );
  assert.equal(response.status, 200, await response.clone().text());
  const changedCookie = cookies(response) || cookie;
  response = await fetch(origin + "/api/draft", {
    headers: { Cookie: secondSession },
  });
  assert.equal(
    response.status,
    401,
    "Changing a password revokes other sessions",
  );
  response = await authRequest(
    "sign-out",
    {},
    { Cookie: changedCookie, Origin: "https://unrelated.example" },
  );
  assert.equal(response.status, 403);
  response = await authRequest("sign-out", {}, { Cookie: changedCookie });
  assert.equal(response.status, 200);
  response = await fetch(origin + "/api/draft", {
    headers: { Cookie: changedCookie },
  });
  assert.equal(
    response.status,
    401,
    "Signed-out cookies cannot access private drafts",
  );
  response = await authRequest(
    "sign-in/email",
    { email, password },
    { "CF-Connecting-IP": "192.0.2.30" },
  );
  assert.equal(response.status, 401, "The old password no longer works");
  response = await authRequest(
    "sign-in/email",
    { email, password: password + "new" },
    { "CF-Connecting-IP": "192.0.2.30" },
  );
  assert.equal(response.status, 200);
  response = await fetch(origin + "/api/draft", {
    headers: { Cookie: cookies(response) },
  });
  assert.deepEqual(
    (await json(response)).theme,
    edited,
    "The private draft survives sign-out and sign-in",
  );
  const throttled = [];
  for (let attempt = 0; attempt < 5; attempt++) {
    response = await authRequest(
      "sign-in/email",
      { email, password: "wrong-password" },
      { "CF-Connecting-IP": "192.0.2.40" },
    );
    throttled.push(response.status);
  }
  assert.ok(
    throttled.includes(429),
    "Repeated sign-in attempts are rate limited",
  );
  for (const [path, title] of [
    ["/", "ThemeSpace — One theme. Yours everywhere."],
    ["/themes/preset-comfy", "Comfy — ThemeSpace"],
    ["/themes/" + first.id, source.name + " — ThemeSpace"],
  ]) {
    response = await fetch(origin + path);
    assert.equal(response.status, 200, path);
    const html = await response.text();
    assert.ok(html.includes(`<title>${title}</title>`), path + " title");
    if (path === "/") {
      assert.ok(
        html.includes(
          `property="og:image" content="${production ? origin : "http://localhost:5173"}/og.png"`,
        ),
      );
      assert.match(html, /name="twitter:image"/);
    } else {
      assert.ok(html.includes(`property="og:title" content="${title}"`));
      assert.ok(html.includes(`name="twitter:title" content="${title}"`));
      assert.doesNotMatch(html, /<meta[^>]+(?:og:image|twitter:image)/);
    }
  }
  for (const path of [
    "/explore",
    "/studio",
    "/fonts",
    "/apps",
    "/apps/neovim",
    "/hub",
    "/developers",
    "/developers/next",
    "/developers/faq",
    "/panel",
    "/logos/neovim.svg",
    "/settings",
    "/components",
    "/privacy",
    "/account",
    "/account/sign-in",
    "/account/sign-up",
    "/og.png",
    "/favicon.png",
  ])
    assert.equal((await fetch(origin + path)).status, 200, path);
  response = await fetch(origin + "/integrations", { redirect: "manual" });
  assert.equal(response.status, 308);
  assert.equal(
    new URL(response.headers.get("location")!, origin).pathname,
    "/apps",
  );
  for (const path of [
    "/apps/nothing",
    "/developers/nothing",
    "/account/forgot-password",
  ])
    assert.equal((await fetch(origin + path)).status, 404, path);
  console.log(
    "API checks passed: Better Auth sign-up/sign-in, cookie sessions, profile/password changes, revocation, rate limits, account isolation, draft ownership, publication, and page metadata.",
  );
} catch (error) {
  console.error(output);
  throw error;
} finally {
  if (server.pid) {
    try {
      process.kill(-server.pid, "SIGTERM");
    } catch {}
  }
  if (temporaryData) rmSync(temporaryData, { recursive: true, force: true });
}
