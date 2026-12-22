import assert from "node:assert/strict";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import test, { after } from "node:test";
import { explore, lookUp, lookUpPublished, savedThemes } from "../src/core/online";
import { nord } from "./shared";

let answer: [status: number, body: string] = [200, ""];
const asked: string[] = [];
const server = createServer((request, response) => {
  asked.push(request.url!);
  response.writeHead(answer[0], { "Content-Type": "application/json" }).end(answer[1]);
}).listen(0, "127.0.0.1");
await new Promise((ready) => server.once("listening", ready));
after(() => server.close());
const address = `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
const entry = { code: "KQMXHTZR", theme: nord };

test("a code is looked up, and a missing one explained", async () => {
  answer = [200, JSON.stringify(entry)];
  assert.deepEqual(await lookUp("KQMXHTZR", address), entry);
  assert.deepEqual(asked, ["/api/codes/KQMXHTZR"]);
  answer = [404, "{}"];
  await assert.rejects(lookUp("KQMXHTZR", address), {
    message: "No shared theme has the code KQMX-HTZR.",
  });
  answer = [429, "{}"];
  await assert.rejects(lookUp("KQMXHTZR", address), /Try again in a minute/);
  answer = [200, "<html>"];
  await assert.rejects(lookUp("KQMXHTZR", address), /can't read/);
  await assert.rejects(lookUp("KQMXHTZR", "http://127.0.0.1:1"), /Couldn't reach/);
});

test("Explore keeps what it can read", async () => {
  answer = [200, JSON.stringify({ themes: [{ code: "SHJLK", theme: {} }, entry, null] })];
  assert.deepEqual(await explore(" a&b ", address), [entry]);
  assert.equal(asked.at(-1), "/api/themes?q=a%26b");
  answer = [200, "{}"];
  await assert.rejects(explore("", address), /can't read/);
});

test("a link to a published theme is looked up by its ID", async () => {
  answer = [200, JSON.stringify(entry)];
  assert.deepEqual(await lookUpPublished("a-b", address), entry);
  assert.equal(asked.at(-1), "/api/themes/a-b");
  answer = [404, "{}"];
  await assert.rejects(lookUpPublished("a-b", address), /isn't public anymore/);
});

test("an account's themes say which are private", async () => {
  const login = { server: address, token: "t" };
  const sharing = (access: string) => ({ code: "KQMXHTZR", access });
  const items = [
    { kind: "theme", item: nord, sharing: sharing("private") },
    { kind: "theme", item: nord, sharing: sharing("public") },
    { kind: "font", item: {}, sharing: sharing("public") },
    { kind: "theme", item: {}, sharing: sharing("public") },
  ];
  answer = [200, JSON.stringify({ items })];
  assert.deepEqual(await savedThemes(login), [{ ...entry, private: true }, entry]);
  answer = [401, "{}"];
  assert.equal(await savedThemes(login), null, "the sign-in ended");
  answer = [503, "{}"];
  await assert.rejects(savedThemes(login), /Try again in a minute/);
});
