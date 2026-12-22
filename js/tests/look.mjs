/**
 * Drives the built panel in Chromium, as someone would, and saves pictures:
 *   npm run look -- <folder>
 */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync } from "node:fs";
import { createServer } from "node:http";
import { chromium } from "playwright-core";
import { presets } from "../../web/lib/theme.ts";

const folder = process.argv[2] ?? "look";
mkdirSync(folder, { recursive: true });
const published = ["Harbour", "Lantern"].map((name, i) => ({
  code: ["KQMXHTZR", "KQMXHTZS"][i],
  theme: { ...structuredClone(presets[i ? 11 : 7]), id: name.toLowerCase(), name, author: "Ada" },
}));
const secret = { code: "BCDFGHJK", theme: { ...structuredClone(presets[8]), id: "secret", name: "Secret", author: "Ada" } };
const publishedId = "0b9f2c4e-1111-4222-8333-444455556666";
let broken = false,
  approve = false,
  asks = 0;
const asked = [];
const site = createServer((request, response) => {
  asked.push(request.url);
  const url = new URL(request.url, "http://x");
  const send = (status, body) =>
    response
      .writeHead(status, { "Access-Control-Allow-Origin": "*", "Content-Type": "application/json" })
      .end(JSON.stringify(body));
  const signedIn = request.headers.authorization === "Bearer secret";
  if (broken) return send(503, {});
  // Stands in for the page where an owner hands over a private theme.
  if (url.pathname === "/open/BCDFGHJK") {
    const give = `opener.postMessage(${JSON.stringify({ type: "themespace:theme", ...secret })},${JSON.stringify(url.searchParams.get("to"))});window.close()`;
    return response
      .writeHead(200, { "Content-Type": "text/html" })
      .end(`<button onclick='${give}'>Send</button><button onclick="window.close()">Cancel</button>`);
  }
  // Signing in with a code, for desktop apps. The second ask is answered yes.
  const apps = { "Access-Control-Allow-Origin": "*", "Access-Control-Allow-Headers": "Authorization, Content-Type", "Access-Control-Allow-Methods": "GET, POST, DELETE" };
  if (request.method === "OPTIONS") return response.writeHead(204, apps).end();
  if (url.pathname === "/api/auth/device/code") {
    asks = 0;
    return send(200, { device_code: "d", user_code: "WDJBMJHT", verification_uri_complete: `http://${request.headers.host}/device?user_code=WDJBMJHT`, expires_in: 600, interval: 1 });
  }
  if (url.pathname === "/api/auth/device/token")
    return approve && ++asks > 1 ? send(200, { access_token: "secret" }) : send(400, { error: "authorization_pending" });
  if (url.pathname === "/api/session") return send(200, { user: { id: "a", displayName: "Ada Lovelace" }, ok: true });
  if (url.pathname === "/api/library")
    return signedIn ? send(200, { items: [{ kind: "theme", item: secret.theme, sharing: { code: secret.code, access: "private" } }] }) : send(401, {});
  if (url.pathname === "/api/codes/BCDFGHJK" && signedIn) return send(200, { ...secret, access: "private" });
  if (url.pathname === `/api/themes/${publishedId}`) return send(200, published[1]);
  const found = published.find((p) => url.pathname.endsWith(p.code));
  if (url.pathname === "/api/themes")
    return setTimeout(() => send(200, { themes: published.filter((p) => p.theme.name.toLowerCase().includes(url.searchParams.get("q") ?? "")) }), 400);
  return found ? send(200, found) : send(404, {});
}).listen(0, "127.0.0.1");
const demo = spawn(process.execPath, ["demo/serve.mjs"], { env: { ...process.env, PORT: "0" }, stdio: ["ignore", "pipe", "inherit"] });
const address = await new Promise((ready) => demo.stdout.once("data", (text) => ready(String(text).trim())));
const browser = await chromium.launch({ executablePath: process.env.CHROMIUM ?? "/usr/bin/chromium-browser" });
const server = `http://127.0.0.1:${site.address().port}`;

try {
  for (const [scheme, width] of [["light", 1100], ["dark", 1100], ["light", 375], ["dark", 375]]) {
    const context = await browser.newContext({ viewport: { width, height: 800 }, colorScheme: scheme, hasTouch: true });
    await context.grantPermissions(["clipboard-read", "clipboard-write"]);
    const page = await context.newPage();
    page.setDefaultTimeout(6000);
    const errors = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    page.on("console", (m) => m.type() === "error" && !/503|40[014]/.test(m.text()) && errors.push(m.text()));
    let shots = 0;
    const shot = async (name, whole = false) => {
      await page.waitForTimeout(350);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 0, `${name} is too wide`);
      await page.screenshot({ path: `${folder}/${scheme}-${width}-${String(++shots).padStart(2, "0")}-${name}.png`, fullPage: whole });
    };
    const button = (name) => page.getByRole("button", { name, exact: true });
    const item = (name) => page.getByRole("menuitem", { name, exact: true });
    const says = (text) => page.getByRole("status").filter({ hasText: text }).first().waitFor();
    const variable = (name) => page.evaluate((n) => getComputedStyle(document.documentElement).getPropertyValue(n).trim(), name);
    const focused = () => page.evaluate(() => document.activeElement.getAttribute("aria-label") ?? document.activeElement.textContent.trim());
    const pasted = () => page.evaluate(() => navigator.clipboard.readText());
    const go = async (name) => page.getByRole("navigation").getByRole("button", { name, exact: true }).click();
    const box = (locator) => locator.boundingBox();
    const near = (a, b, why) => assert.ok(Math.abs(a - b) <= 1, `${why}: ${a}, not ${b}`);
    const themeCode = page.getByLabel("Theme code or link");
    const wait = (ms = 350) => page.waitForTimeout(ms);
    /** Nothing in a scrolling or clipped box is cut off by the window. */
    const inWindow = async (locator, why) => {
      const b = await box(locator);
      assert.ok(b.x >= 0 && b.y >= 0 && b.x + b.width <= width && b.y + b.height <= 800, `${why} is outside the window: ${JSON.stringify(b)}`);
    };

    // ---- An app as it is without choosing anything: offline.
    asked.length = 0;
    await page.goto(`${address}/?server=${server}`);
    await go("Appearance").catch(() => {});
    await button("Add theme").waitFor();
    assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), scheme);
    assert.equal(await page.getByLabel("Contrast").isVisible(), false, "Interface is closed");
    await shot("main", true);

    // A circle changes one half, a card both.
    await button("Use Afterglow for dark").click();
    await button("Use Tideline for light").click();
    await page.getByText("Interface", { exact: true }).click();
    await page.getByLabel("Contrast").fill("120");
    await button("Reset contrast").waitFor();
    await shot("interface", true);
    const worn = await variable("--background");
    await page.reload();
    assert.equal(await variable("--background"), worn, "it's remembered");
    const early = await context.newPage();
    await early.route("**/app.js", (route) => route.abort());
    await early.goto(address);
    assert.equal(await early.evaluate(() => document.documentElement.style.getPropertyValue("--background")), worn, "before the app runs");
    // Another tab follows.
    await early.unroute("**/app.js");
    await early.goto(address);
    await page.getByRole("radio", { name: scheme === "dark" ? "Light" : "Dark" }).check();
    await early.waitForFunction((was) => document.documentElement.dataset.theme !== was, scheme);
    await page.getByRole("radio", { name: "System" }).check();
    await early.close();

    // Sharing, from the keyboard. There's no link to copy offline.
    await button("Share Matcha").focus();
    await page.keyboard.press("Enter");
    await item("Copy theme code").waitFor();
    assert.equal(await item("Copy link").count(), 0);
    await shot("share");
    await page.keyboard.press("Escape");
    assert.equal(await item("Copy as JSON").isVisible(), false);
    assert.equal(await focused(), "Share Matcha");
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => document.activeElement.textContent === "Copy theme code");
    await page.keyboard.press("Enter");
    await says("Copied TSQMT");
    assert.equal(await pasted(), "TSQMT");

    // ---- Making one: in the corner, over every page.
    await button("Create theme").click();
    const editor = page.getByRole("dialog", { name: "Create theme" });
    await editor.waitFor();
    assert.equal(await focused(), "Create theme");
    const corner = await box(editor);
    near(corner.x + corner.width, width - 16 - (await page.evaluate(() => innerWidth - document.documentElement.clientWidth)), "its right edge");
    near(corner.y + corner.height, 784, "its bottom edge");
    await shot("editor");
    await page.getByLabel("Name").fill("");
    await button("Save theme").click();
    await says("Give the theme a name.");
    await shot("editor-problem");
    await page.getByLabel("Name").fill("My blossom");
    assert.equal(await page.getByText("Give the theme a name.").count(), 0, "the problem is gone once it's fixed");
    const saved = await page.evaluate(() => localStorage.themespace);
    await page.getByLabel("Accent code").fill("#d6336c");
    assert.equal(await variable("--ts-accent"), "#d6336c", "the app wears it");
    assert.equal(await page.evaluate(() => localStorage.themespace), saved, "and nothing is saved");
    await page.getByRole("switch", { name: "Advanced" }).check();
    await page.getByLabel("Keywords code").waitFor();
    await shot("editor-advanced");
    // It stays as the person looks around the app.
    await go("Notes");
    await page.getByRole("heading", { name: "Book club" }).waitFor();
    assert.equal(await page.getByLabel("Name").inputValue(), "My blossom");

    // Dragging stays in the window.
    const bar = await box(editor.getByRole("heading", { name: "Create theme" }));
    await page.mouse.move(bar.x + 20, bar.y + 10);
    await page.mouse.down();
    await page.mouse.move(bar.x - 180, bar.y - 60, { steps: 4 });
    await page.mouse.up();
    if (width > 600) near((await box(editor)).x, corner.x - 200, "dragged");
    await page.mouse.move(bar.x, bar.y);
    await inWindow(editor, "the dragged editor");
    await shot("dragged");

    // Minimized, it's a circle in the corner, wherever the editor was.
    await button("Minimize").click();
    const brush = button("Open theme editor");
    await brush.waitFor();
    await page.mouse.move(5, 790);
    await wait();
    const pill = page.locator(".tsp-pill");
    let at = await box(pill);
    near(at.height, 56, "the circle");
    near(at.y + at.height, 784, "its bottom");
    assert.equal(await editor.count(), 0, "the editor is out of reach");
    assert.equal(await variable("--ts-accent"), "#d6336c");
    await page.keyboard.press("Shift+Tab");
    await page.evaluate(() => document.activeElement.blur());
    await wait();
    await shot("circle");
    // The pointer stretches it, and names the button under it.
    await brush.hover();
    await wait();
    at = await box(pill);
    near(at.height, 56 + 14 + 32 * 4, "stretched");
    near(at.y + at.height, 784, "its bottom stays");
    await button("Expand").hover();
    assert.deepEqual(await page.locator(".tsp-tag").allTextContents(), ["Expand"]);
    const [tag, spot] = [await box(page.locator(".tsp-tag")), await box(button("Expand"))];
    near(tag.y + tag.height / 2, spot.y + spot.height / 2, "the name is beside its button");
    await shot("pill-hover");
    await page.mouse.move(5, 790);
    await wait(500);
    near((await box(pill)).height, 56, "it settles");
    // A tap stretches it, and one elsewhere settles it.
    const middle = await box(brush);
    const tap = (x, y) => page.touchscreen.tap(x, y);
    await tap(middle.x + 28, middle.y + 28);
    await wait();
    near((await box(pill)).height, 198, "tapped");
    assert.equal(await page.locator(".tsp-tag").count(), 4);
    await shot("pill-tap");
    await tap(20, 780);
    await wait(500);
    near((await box(pill)).height, 56, "tapped away");
    await tap(middle.x + 28, middle.y + 28);
    await wait();
    await tap(middle.x + 28, middle.y + 28);
    await editor.waitFor();
    // The keyboard reaches every button.
    await button("Minimize").focus();
    await page.keyboard.press("Enter");
    await brush.waitFor();
    assert.equal(await focused(), "Open theme editor");
    await page.keyboard.press("Tab");
    assert.equal(await focused(), "Open");
    await shot("pill-keyboard");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Enter");

    // Over the whole window.
    await page.getByText("Weekly notes").waitFor();
    assert.equal(await focused(), "Create theme");
    const full = await box(editor);
    assert.ok(full.x <= 0 && full.y <= 0 && full.width >= width - 16 && full.height >= 799, "it covers the app");
    await shot("full");
    await button("Save theme").focus();
    await page.keyboard.press("Tab");
    assert.equal(await focused(), "Inspect", "the keyboard stays in it");

    // Pointing at the app finds a color.
    await button("Inspect").click();
    await page.getByText("Click something to find its color").waitFor();
    await page.locator(".tsp-face").waitFor({ state: "attached" });
    await button("Minimize").click();
    await wait();
    const point = async (locator, dx = 0.5, dy = 0.5) => {
      const b = await box(locator);
      await page.mouse.move(b.x + b.width * dx, b.y + b.height * dy);
    };
    const named = page.locator(".tsp-picking > span");
    for (const [what, name, ...where] of [
      [page.getByRole("button", { name: "New note" }), "Main buttons", 0.06],
      [page.getByRole("heading", { name: "Book club" }), "Text", 0.03],
      [page.locator("article").first(), "Panels", 0.5, 0.06],
      [page.locator("article").first(), "Borders", 0.5, 0.017],
      [page.getByLabel("Search notes"), "Text fields", 0.5, 0.2],
      [page.locator("article small").first(), "Quiet text", 0.02],
      [page.locator(".done"), "Success", 0.02],
    ]) {
      await point(what, ...where);
      await named.waitFor();
      assert.equal(await named.textContent(), name);
      await inWindow(named, "the color's name");
    }
    await point(page.getByRole("button", { name: "New note" }), 0.06);
    await shot("inspecting");
    await page.mouse.down();
    await page.mouse.up();
    await editor.waitFor();
    await page.getByText(/^Main buttons · \d+ use/).waitFor();
    await wait(600);
    const row = page.locator('[data-shade="accentFill"]');
    assert.equal(await row.getAttribute("data-selected"), "true");
    await inWindow(row, "the color's row");
    await shot("found");
    await editor.getByRole("button", { name: "Panels", exact: true }).click();
    await page.getByText(/^Panels · \d+ uses$/).waitFor();
    assert.ok((await page.locator(".tsp-marks > i").count()) >= 3);
    await shot("where-used");
    await button("Inspect").click();
    await page.keyboard.press("Escape");
    assert.equal(await page.locator(".tsp-picking").count(), 0, "Escape stops it");

    await button("Save theme").click();
    await editor.waitFor({ state: "detached" });
    assert.equal(await variable("--ts-accent"), "#d6336c");
    await go("Appearance");
    // Closing one puts the old theme back.
    await button("Edit My blossom").click();
    await page.getByLabel("Accent code").fill("#00aa00");
    await button("Close").click();
    assert.equal(await variable("--ts-accent"), "#d6336c");

    // ---- Adding one, with nothing but what's in the app.
    await button("Add theme").click();
    const adding = page.getByRole("dialog", { name: "Add a theme" });
    await adding.waitFor();
    await inWindow(adding, "the window");
    await page.getByRole("button", { name: /^Show more/ }).waitFor();
    await page.getByText("By Filip Janevski").waitFor();
    assert.equal(await button("Explore").count(), 0);
    await shot("all");
    await page.getByLabel("Search themes").fill("no such");
    await says("No themes found");
    await page.getByLabel("Search themes").fill("");
    await button("Added").click();
    await adding.getByRole("button", { name: "My blossom", exact: true }).waitFor();
    await shot("added");
    await button("Import").click();
    await themeCode.fill("hello");
    await button("Import theme").click();
    await says("That isn't a theme code");
    await shot("import-wrong");
    await themeCode.fill("kqmx-htzr");
    await button("Import theme").click();
    await says("This app has no theme with the code KQMX-HTZR.");
    await themeCode.fill("");
    await page.getByLabel("Theme JSON").fill(JSON.stringify({ ...presets[9], id: "pasted", name: "Pasted" }));
    await shot("import-json");
    await button("Import theme").click();
    // The app wears it, and nothing is saved until it's kept.
    const tried = page.getByRole("region", { name: "Trying Pasted" });
    await tried.waitFor();
    assert.equal(await page.getByRole("dialog").count(), 0);
    const [ownAccent, own] = [await variable("--ts-accent"), await page.evaluate(() => localStorage.themespace)];
    assert.notEqual(ownAccent, "#d6336c");
    assert.ok(!own.includes("Pasted"));
    await inWindow(tried, "the trying bar");
    await shot("trying");
    await go("Notes");
    await page.getByRole("heading", { name: "Book club" }).waitFor();
    await shot("trying-notes");
    await page.keyboard.press("Tab");
    await go("Appearance");
    await button("Go back").click();
    assert.equal(await tried.count(), 0);
    assert.equal(await variable("--ts-accent"), "#d6336c", "it's as it was");
    // Making one goes first, and isn't lost to trying another.
    const paste = async () => {
      await button("Add theme").click();
      await button("Import").click();
      await page.getByLabel("Theme JSON").fill(JSON.stringify({ ...presets[9], id: "pasted", name: "Pasted" }));
      await button("Import theme").click();
    };
    if (width > 600) {
      await button("Create theme").click();
      await paste();
      await says("Save or close the theme you're making first.");
      await page.getByRole("dialog", { name: "Import a theme" }).getByRole("button", { name: "Close" }).click();
      await button("Close").click();
    }
    await paste();
    await tried.waitFor();
    await page.keyboard.press("Tab");
    assert.equal(await focused(), "Go back", "the bar is next for the keyboard");
    await button("Keep").click();
    await says("Now using Pasted.");
    assert.equal(await variable("--ts-accent"), ownAccent);
    assert.ok((await page.evaluate(() => localStorage.themespace)).includes("Pasted"));
    await button("Remove Pasted").click();
    await shot("remove");
    await item("Remove theme").click();
    await says("Removed Pasted.");
    // Escape and the shade close it.
    await button("Add theme").click();
    await page.keyboard.press("Escape");
    assert.equal(await page.getByRole("dialog").count(), 0);
    await button("Add theme").click();
    await page.mouse.click(3, 3);
    assert.equal(await page.getByRole("dialog").count(), 0);

    // Every theme in one file.
    await button("Export or import themes").click();
    await shot("file-menu");
    const [download] = await Promise.all([page.waitForEvent("download"), item("Export your themes").click()]);
    const file = await download.path();
    assert.equal(JSON.parse(readFileSync(file, "utf8")).themes[0].theme.name, "My blossom");
    await says("Exported your 1 theme to themes.json.");
    await button("Remove My blossom").click();
    await item("Remove theme").click();
    await button("Export or import themes").click();
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), item("Import themes").click()]);
    await chooser.setFiles(file);
    await says("Added My blossom.");
    assert.deepEqual(asked, [], "an offline app asks nothing");

    // ---- With ThemeSpace.
    await page.goto(`${address}/?online&server=${server}`);
    await go("Appearance");
    await button("Share My blossom").click();
    await item("Upload to ThemeSpace").waitFor();
    await page.keyboard.press("Escape");
    await button("Share Matcha").click();
    await item("Copy link").click();
    assert.equal(await pasted(), `${server}/themes/TSQMT`);
    await button("Add theme").click();
    await button("Mine").waitFor();
    assert.deepEqual(asked, [], "nothing is asked early");
    broken = true;
    await button("Explore").click();
    await says("couldn't answer");
    await shot("explore-failed");
    broken = false;
    await button("Try again").click();
    await says("Loading");
    await button("Use Lantern for dark").waitFor();
    await shot("explore");
    await button("Use Lantern for dark").click();
    await button("Import").click();
    await themeCode.fill("bbbb-bbbb");
    await button("Import theme").click();
    await says("No shared theme has the code BBBB-BBBB.");
    // A private one comes from a ThemeSpace window, if its owner sends it.
    await themeCode.fill("bcdf-ghjk");
    await button("Import theme").click();
    await button("Get it from ThemeSpace").waitFor();
    await shot("import-private");
    const inPopup = async (name) => {
      const [popup] = await Promise.all([page.waitForEvent("popup"), button("Get it from ThemeSpace").click()]);
      await popup.getByRole("button", { name }).click().catch((e) => assert.match(String(e), /closed/));
    };
    await inPopup("Cancel");
    await says("Nothing was added.");
    await button("Import theme").click();
    await inPopup("Send");
    // What a code holds shows before the app wears it.
    await button("Try it").waitFor();
    await page.getByText("Secret", { exact: true }).waitFor();
    await shot("import-found");
    await button("Add", { exact: true }).click();
    await says("Now using Secret.");
    await button("Share Secret").click();
    assert.equal(await item("Copy link").count(), 0, "a private theme has no link to share");
    await item("Copy theme code").click();
    await says("Copied BCDF-GHJK");
    await button("Add theme").click();
    await button("Import").click();
    await themeCode.fill(`https://themespace.app/themes/${publishedId}`);
    await button("Import theme").click();
    await button("Choose another").click();
    await themeCode.waitFor();
    await button("Import theme").click();
    await button("Try it").click();
    await page.getByRole("region", { name: "Trying Lantern" }).waitFor();
    await button("Keep").click();
    await says("Now using Lantern.");

    // ---- In a desktop app, someone signs in instead.
    await page.goto(`${address}/?online&server=${server}&signIn=code`);
    await go("Appearance");
    await button("Remove Secret").click();
    await item("Remove theme").click();
    await button("Account").click();
    await shot("account-menu");
    approve = false;
    const [opened] = await Promise.all([context.waitForEvent("page"), item("Sign in to ThemeSpace").click()]);
    assert.match(opened.url(), /\/device\?user_code=WDJBMJHT$/);
    await opened.close();
    await page.getByText("WDJB-MJHT").waitFor();
    await shot("signing-in");
    await button("Copy link").click();
    assert.match(await pasted(), /\/device\?user_code=WDJBMJHT$/);
    await button("Cancel").click();
    assert.equal(await page.getByText("WDJB-MJHT").count(), 0);
    approve = true;
    await button("Add theme").click();
    await button("Mine").click();
    await shot("mine-signed-out");
    await button("Sign in").click();
    await page.getByText("WDJB-MJHT").waitFor();
    await shot("signing-in-window");
    await button("Use Secret for dark").waitFor();
    await shot("mine-signed-in");
    await button("Secret").click();
    await page.keyboard.press("Escape");
    assert.ok(!(await page.evaluate(() => localStorage.themespace)).includes("token"));
    assert.match(await page.evaluate(() => localStorage["themespace:login"]), /"token":"secret"/);
    await button("Account").click();
    await page.getByText("Signed in as Ada Lovelace").waitFor();
    await shot("account-signed-in");
    await page.keyboard.press("Escape");
    await page.evaluate(() => {
      const login = JSON.parse(localStorage["themespace:login"]);
      localStorage["themespace:login"] = JSON.stringify({ ...login, name: "Wolfeschlegelsteinhausenbergerdorff".repeat(2) });
    });
    await page.reload();
    await go("Appearance");
    await button("Account").click();
    await wait(100);
    await inWindow(page.getByRole("menu"), "the account's menu");
    await page.keyboard.press("Escape");
    await button("Add theme").click();
    await shot("long-name");
    await button("Sign out").click();
    assert.equal(await page.evaluate(() => localStorage["themespace:login"]), undefined);
    assert.equal(await button("Sign out").count(), 0);

    // ---- Everything in the panel's place.
    await page.goto(`${address}/?popup=no`);
    await go("Appearance");
    await button("Add theme").click();
    await page.getByRole("heading", { name: "Add a theme" }).waitFor();
    assert.equal(await page.getByRole("dialog").count(), 0);
    assert.equal(await focused(), "Add a theme");
    await shot("inline-all");
    await button("Close").click();
    assert.equal(await focused(), "Add theme");
    await button("Create theme").click();
    await page.getByLabel("Accent code").fill("#0000ff");
    await shot("inline-editor", true);
    await go("Notes");
    assert.notEqual(await variable("--ts-accent"), "#0000ff", "leaving the page puts the theme back");
    assert.deepEqual(errors, []);
    console.log(`${scheme} ${width}: passed`);
    await context.close();
  }
} finally {
  await browser.close();
  demo.kill();
  site.close();
}
