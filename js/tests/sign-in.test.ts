import assert from "node:assert/strict";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import test, { after } from "node:test";
import { lookUp, signIn, signOut, type Code, type Login } from "../src/core/online";
import { nord } from "./shared";

type Answer = [status: number, body: object, location?: string];
let answers: Answer[] = [];
let asked: string[] = [];
const server = createServer(async (request, response) => {
  const { authorization = "" } = request.headers;
  let sent = "";
  for await (const part of request) sent += part;
  const { scope } = JSON.parse(sent || "{}") as { scope?: string };
  const app = scope ? `as ${scope}` : "";
  asked.push([request.method, request.url, authorization, app].filter(Boolean).join(" "));
  const [status, body, location] = answers.shift()!;
  response
    .writeHead(status, location ? { Location: location } : {})
    .end(JSON.stringify(body));
}).listen(0, "127.0.0.1");
await new Promise((ready) => server.once("listening", ready));
after(() => server.close());
const address = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
const grant = (page = `${address}/device?user_code=ABCDEFGH`) => ({
  device_code: "d",
  user_code: "ABCDEFGH",
  verification_uri_complete: page,
  expires_in: 600,
  interval: 0,
});
const script = (...next: Answer[]) => {
  answers = next;
  asked = [];
};
const ask = "POST /api/auth/device/code",
  wait = "POST /api/auth/device/token";

test("approving signs in, and the sign-in opens a private code", async () => {
  script(
    [200, grant()],
    [400, { error: "authorization_pending" }],
    [502, {}],
    [200, { access_token: "secret" }],
    [200, { user: { id: "a", displayName: "Ada" } }],
    [200, { code: "KQMXHTZR", theme: nord }],
    [200, { ok: true }],
  );
  let shown: Code | undefined;
  const login = await signIn(`${address}/`, (code) => (shown = code), undefined, "Notebook");
  assert.deepEqual(shown, {
    code: "ABCD-EFGH",
    page: `${address}/device?user_code=ABCDEFGH`,
    address: `${new URL(address).host}/device`,
  });
  assert.deepEqual(login, { server: address, token: "secret", name: "Ada" });
  assert.equal((await lookUp("KQMXHTZR", address, login)).theme.id, nord.id);
  await signOut(login);
  assert.deepEqual(asked, [
    `${ask} as Notebook`,
    wait,
    wait,
    wait,
    "GET /api/session Bearer secret",
    "GET /api/codes/KQMXHTZR Bearer secret",
    "DELETE /api/session Bearer secret",
  ]);
});

test("it says why a sign-in stopped", async () => {
  const stopped = (says: RegExp, ...next: Answer[]) => {
    script(...next);
    return assert.rejects(signIn(address, () => {}), says);
  };
  await stopped(/turned the sign-in down/, [200, grant()], [400, { error: "access_denied" }]);
  await stopped(/run out/, [200, grant()], [400, { error: "expired_token" }]);
  await stopped(/couldn't answer/, [503, {}]);
  for (const page of ["https://evil.example/device", "javascript:alert(1)", "nonsense"])
    await stopped(/can't read/, [200, grant(page)]);
  await assert.rejects(signIn("http://127.0.0.1:1", () => {}), /Couldn't reach/);
});

test("cancelling stops asking", async () => {
  script([200, { ...grant(), interval: 5 }]);
  const stop = new AbortController();
  await assert.rejects(signIn(address, () => setTimeout(() => stop.abort(), 20), stop.signal));
  assert.deepEqual(asked, [ask]);
});

test("a token goes to its own server only, and an ended one is said to have ended", async () => {
  const login: Login = { server: address, token: "secret" };
  script([404, {}], [200, { user: null }], [404, {}], [200, { user: { id: "a" } }], [404, {}]);
  await assert.rejects(lookUp("KQMXHTZR", address, login), { ended: true });
  await assert.rejects(lookUp("KQMXHTZR", address, login), { ended: false });
  const other = { ...login, server: "https://themespace.app" };
  await assert.rejects(lookUp("KQMXHTZR", address, other), { ended: false });
  assert.equal(asked.at(-1), "GET /api/codes/KQMXHTZR");
  script([302, {}, `${address}/elsewhere`]);
  await assert.rejects(lookUp("KQMXHTZR", address, login), /Couldn't reach/);
  assert.equal(asked.length, 1, "never follows a redirect");
});
