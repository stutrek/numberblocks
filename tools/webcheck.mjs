// Opens a game's built web page in headless Chromium and checks that it
// starts, throws no errors, and that a tap wakes the sound. Saves screenshots
// before and after the tap. Needs Node 22+ and a Chromium; no npm packages.
//
//   (cd games/<game> && trunk build --release)
//   node tools/webcheck.mjs games/<game> <folder for screenshots>
//
// With "site" in place of a game, it checks what tools/build-site.sh made: the
// front page fits screens of several sizes, and tapping each game's picture
// opens that game, which is then checked in the same way and can go back. Then
// it stops the server and checks that everything still opens, and last that a
// changed site replaces the saved one.
//
//   tools/build-site.sh
//   node tools/webcheck.mjs site <folder for screenshots>
//
// CHROME=<path> picks the browser. Otherwise it uses Playwright's headless
// Chromium if it's installed, then Google Chrome.
import { createHash } from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { spawn } from "node:child_process";

const [game, shots] = process.argv.slice(2);
if (!game || !shots) {
  console.error("usage: node tools/webcheck.mjs games/<game>|site <screenshot folder>");
  process.exit(2);
}
const wholeSite = game === "site";
const dist = path.resolve(wholeSite ? "." : game, "dist");
// The page may be built for a folder of a site (trunk's --public-url).
const baseOf = (folder) =>
  fs
    .readFileSync(path.join(folder, "index.html"), "utf8")
    .match(/from\s*['"](\/(?:.*\/)?)[^/'"]+\.js['"]/)?.[1] ?? "/";
const games = wholeSite
  ? fs.readdirSync(dist).filter((d) => fs.existsSync(path.join(dist, d, "index.html")))
  : [];
// The site is one folder up from its games.
const base = wholeSite ? path.posix.join(baseOf(path.join(dist, games[0])), "../") : baseOf(dist);
fs.mkdirSync(shots, { recursive: true });

function findBrowser() {
  if (process.env.CHROME) return process.env.CHROME;
  const cache = path.join(os.homedir(), "Library/Caches/ms-playwright");
  const found = fs.existsSync(cache)
    ? fs
        .readdirSync(cache)
        .filter((d) => d.startsWith("chromium_headless_shell"))
        .sort()
        .reverse()
        .flatMap((d) =>
          fs
            .readdirSync(path.join(cache, d))
            .map((s) => path.join(cache, d, s, "chrome-headless-shell")),
        )
        .find((p) => fs.existsSync(p))
    : undefined;
  return found ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
}

const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" };
// For checking offline and updates: stop answering, or send something else.
let offline = false;
const changed = new Map();
const server = http.createServer((req, res) => {
  if (offline) return req.socket.destroy();
  const url = req.url.split("?")[0];
  const file = path.join(dist, url.slice(base.length), url.endsWith("/") ? "index.html" : "");
  if (!url.startsWith(base) || !file.startsWith(dist) || !fs.existsSync(file)) {
    res.statusCode = 404;
    return res.end();
  }
  res.setHeader("content-type", types[path.extname(file)] ?? "application/octet-stream");
  res.end(changed.get(path.relative(dist, file)) ?? fs.readFileSync(file));
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));

const profile = fs.mkdtempSync(path.join(os.tmpdir(), "webcheck-"));
const browser = spawn(
  findBrowser(),
  [
    "--headless=new",
    "--remote-debugging-port=0",
    `--user-data-dir=${profile}`,
    "--use-angle=metal",
    "--enable-gpu",
    "--window-size=1180,820",
    "about:blank",
  ],
  { stdio: "ignore" },
);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let failed = false;
const report = (ok, what) => {
  console.log(`${ok ? "PASS" : "FAIL"} ${what}`);
  failed ||= !ok;
};
async function finish() {
  const gone = new Promise((r) => browser.once("exit", r));
  browser.kill();
  await Promise.race([gone, sleep(3000)]);
  fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
  process.exit(failed ? 1 : 0);
}
setTimeout(() => {
  report(false, "finished within five minutes");
  finish();
}, 300_000);

// Chromium writes the debugging port it picked into its profile folder.
const portFile = path.join(profile, "DevToolsActivePort");
while (!fs.existsSync(portFile) || !fs.readFileSync(portFile, "utf8").includes("\n")) await sleep(100);
const port = fs.readFileSync(portFile, "utf8").split("\n")[0];
let page;
while (!page) {
  page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === "page");
  await sleep(100);
}

const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
const waiting = new Map();
const errors = [];
let id = 0;
ws.onmessage = (m) => {
  const d = JSON.parse(m.data);
  if (d.id) waiting.get(d.id)(d.result ?? d);
  if (d.method === "Runtime.exceptionThrown") {
    const e = d.params.exceptionDetails;
    errors.push((e.exception?.description ?? e.text).slice(0, 300));
  }
};
const send = (method, params = {}) =>
  new Promise((r) => {
    waiting.set(++id, r);
    ws.send(JSON.stringify({ id, method, params }));
  });
const run = async (expression) =>
  (await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })).result?.value;
const shot = async (name) =>
  fs.writeFileSync(path.join(shots, name), Buffer.from((await send("Page.captureScreenshot")).data, "base64"));

await send("Runtime.enable");
await send("Page.enable");
// Remember every AudioContext the game makes, to see its state.
await send("Page.addScriptToEvaluateOnNewDocument", {
  source: `window.__audio = [];
    const Original = window.AudioContext;
    window.AudioContext = class extends Original {
      constructor(...a) { super(...a); window.__audio.push(this); }
    };`,
});
const tap = async (x, y) => {
  for (const type of ["mousePressed", "mouseReleased"])
    await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
};

// Checks the game that is opening. `name` goes in front of what it reports.
async function checkGame(name) {
  const label = name && `${name}: `;
  const file = name && `${name}-`;
  let canvas = false;
  for (let i = 0; i < 80 && !canvas; i++) {
    await sleep(250);
    canvas = await run("!!document.querySelector('canvas')");
  }
  let covered = true;
  for (let i = 0; i < 80 && covered; i++) {
    await sleep(250);
    covered = await run("!!document.querySelector('#kit-load')");
  }
  await sleep(3000);
  report(canvas, `${label}the game starts`);
  report(!covered, `${label}the loading picture goes away`);
  await shot(`${file}before-tap.png`);

  // Headless Chromium starts sound straight away, so put it to sleep as a real
  // browser would, then check that a tap wakes it.
  await run("Promise.all(__audio.map((a) => a.suspend())).then(() => 0)");
  const states = () => run("__audio.map((a) => a.state).join()");
  const asleep = await states();
  await tap(5, 400);
  await sleep(1000);
  const awake = await states();
  report(
    asleep?.includes("suspended") && /^running(,running)*$/.test(awake),
    `${label}a tap wakes the sound (${asleep || "no sound"} -> ${awake || "no sound"})`,
  );
  await shot(`${file}after-tap.png`);
  report(errors.length === 0, `${label}no errors${errors.map((e) => `\n  ${e}`).join("")}`);
  errors.length = 0;
}

// Checks what a player sees when the game at `url` can't load, and when it
// stops: a way to try again that works.
async function checkBroken(name, url) {
  const label = name && `${name}: `;
  const shown = async (what) => {
    for (let i = 0; i < 80 && !(await run("!!document.querySelector('#kit-load .again')")); i++) await sleep(250);
    report(await run("!!document.querySelector('#kit-load:not(.done) .again')"), `${label}${what} shows the try again button`);
  };
  const folder = wholeSite ? path.join(dist, name) : dist;
  const wasm = path.relative(dist, path.join(folder, fs.readdirSync(folder).find((f) => f.endsWith(".wasm"))));
  // The saved site would answer in place of the server.
  await send("Network.enable");
  await send("Network.setBypassServiceWorker", { bypass: true });
  await send("Network.setCacheDisabled", { cacheDisabled: true });
  changed.set(wasm, "not a game");
  await send("Page.navigate", { url });
  await shown("a game that can't load");
  await shot(`${name && `${name}-`}broken.png`);
  changed.delete(wasm);
  await run("document.querySelector('#kit-load .again').click()");
  await sleep(1000);
  let back = false;
  for (let i = 0; i < 80 && !back; i++) {
    await sleep(250);
    back = await run("!!document.querySelector('canvas') && !document.querySelector('#kit-load')");
  }
  report(back, `${label}trying again starts the game`);
  await run("setTimeout(() => { throw new WebAssembly.RuntimeError('unreachable'); }); 0");
  await shown("a game that stops");
  // A graphics card that refuses the game's shaders: Bevy quits without a panic.
  const { identifier } = await send("Page.addScriptToEvaluateOnNewDocument", {
    source: `const ask = WebGL2RenderingContext.prototype.getProgramParameter;
      WebGL2RenderingContext.prototype.getProgramParameter = function (p, what) {
        return what === this.LINK_STATUS ? false : ask.call(this, p, what);
      };`,
  });
  await send("Page.navigate", { url });
  await sleep(1000);
  await shown("a graphics error");
  await shot(`${name && `${name}-`}graphics-error.png`);
  console.log(`  it says: ${(await run("document.querySelector('#kit-load p')?.textContent"))?.slice(0, 200)}`);
  await send("Page.removeScriptToEvaluateOnNewDocument", { identifier });
  await send("Network.setBypassServiceWorker", { bypass: false });
  await send("Network.setCacheDisabled", { cacheDisabled: false });
  errors.length = 0;
}

const home = `http://127.0.0.1:${server.address().port}${base}`;
const open = async () => {
  await send("Page.navigate", { url: home });
  await sleep(500);
};
if (!wholeSite) {
  await open();
  await checkGame("");
  await checkBroken("", home);
  await finish();
}

// Where a card's picture and name are, and whether all of it is on screen.
const cards = `[...document.querySelectorAll("a.game")].map((a) => {
  const r = a.getBoundingClientRect();
  const name = a.querySelector(".name");
  return {
    to: new URL(a.href).pathname, x: r.x + r.width / 2, y: r.y + r.height / 2,
    fits: r.x >= 0 && r.y >= 0 && r.right <= innerWidth && r.bottom <= innerHeight
      && r.width >= 170 && r.height >= 200 && name.scrollWidth <= name.clientWidth,
  };
})`;
await open();
const built = await run("document.getElementById('built').textContent");
report(/\d/.test(built), `front page: says when it was built (${built})`);
for (const [what, width, height] of [
  ["tablet", 1180, 820],
  ["tablet-upright", 820, 1180],
  ["phone", 844, 390],
  ["phone-upright", 390, 844],
  ["small-phone", 568, 320],
]) {
  await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await sleep(200);
  const found = await run(cards);
  report(found?.length === games.length && found.every((c) => c.fits), `front page: every game fits on a ${what} screen`);
  await shot(`front-${what}.png`);
}
await send("Emulation.clearDeviceMetricsOverride");
for (const name of games) {
  await open();
  const card = (await run(cards)).find((c) => c.to === `${base}${name}/`);
  if (card) await tap(card.x, card.y);
  await sleep(500);
  report((await run("location.pathname")) === `${base}${name}/`, `${name}: tapping its picture opens it`);
  await checkGame(name);
  // Games open on their menu, where Backspace does the same as the button.
  for (const type of ["rawKeyDown", "keyUp"]) {
    await send("Input.dispatchKeyEvent", { type, key: "Backspace", code: "Backspace", windowsVirtualKeyCode: 8 });
    await sleep(200);
  }
  await sleep(500);
  report((await run("location.pathname")) === base, `${name}: goes back to the front page`);
}
await checkBroken(games[0], `${home}${games[0]}/`);

// Wait until the whole site is saved, then take the server away.
const until = async (expression) => {
  for (let i = 0; i < 120; i++) {
    if (await run(expression)) return true;
    await sleep(250);
  }
  return false;
};
await open();
report(await until("!!navigator.serviceWorker.controller"), "the site is saved for offline");
offline = true;
server.closeAllConnections();
// Without the browser's own cache, only what the site saved can answer.
await send("Network.enable");
await send("Network.clearBrowserCache");
report(
  await run("fetch('not-a-file').then(() => false, () => true)"),
  "the server can't be reached",
);
await open();
report((await run(cards))?.length === games.length, "offline: the front page opens");
for (const name of games) {
  await send("Page.navigate", { url: `${home}${name}/` });
  await sleep(500);
  await checkGame(`offline-${name}`);
}

// Publish a new front page: it's saved in the background and shown next time.
offline = false;
const front = fs.readFileSync(path.join(dist, "index.html"), "utf8").replace("<title>", "<title>New: ");
const oldHash = createHash("sha256").update(fs.readFileSync(path.join(dist, "index.html"))).digest("hex");
const worker = fs.readFileSync(path.join(dist, "sw.js"), "utf8");
changed.set("index.html", front);
// First as if the server were part way through: the list doesn't fit the page.
const update = "navigator.serviceWorker.getRegistration().then((r) => r.update()).then(() => 0, () => 0)";
changed.set("sw.js", worker.replace(oldHash, "0".repeat(64)));
await open();
await run(update);
await sleep(3000);
await open();
report((await run("document.title")) === "Choose a game", "update: a half-published site is not used");
changed.set("sw.js", worker.replace(oldHash, createHash("sha256").update(front).digest("hex")));
await run(update);
await sleep(3000);
await open();
report((await run("document.title")) === "New: Choose a game", "update: a changed site replaces the saved one");
await finish();
