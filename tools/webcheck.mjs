// Opens a game's built web page in headless Chromium and checks that it
// starts, throws no errors, and that a tap wakes the sound. Saves screenshots
// before and after the tap. Needs Node 22+ and a Chromium; no npm packages.
//
//   (cd games/<game> && trunk build --release)
//   node tools/webcheck.mjs games/<game> <folder for screenshots>
//
// CHROME=<path> picks the browser. Otherwise it uses Playwright's headless
// Chromium if it's installed, then Google Chrome.
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { spawn } from "node:child_process";

const [game, shots] = process.argv.slice(2);
if (!game || !shots) {
  console.error("usage: node tools/webcheck.mjs games/<game> <screenshot folder>");
  process.exit(2);
}
const dist = path.resolve(game, "dist");
const html = fs.readFileSync(path.join(dist, "index.html"), "utf8");
// The page may be built for a folder of a site (trunk's --public-url).
const base = html.match(/from\s*['"](\/(?:.*\/)?)[^/'"]+\.js['"]/)?.[1] ?? "/";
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
const server = http.createServer((req, res) => {
  const rel = req.url.split("?")[0].slice(base.length) || "index.html";
  const file = path.join(dist, rel);
  if (!file.startsWith(dist) || !fs.existsSync(file)) {
    res.statusCode = 404;
    return res.end();
  }
  res.setHeader("content-type", types[path.extname(file)] ?? "application/octet-stream");
  res.end(fs.readFileSync(file));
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
  report(false, "finished within a minute");
  finish();
}, 60_000);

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
await send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}${base}` });
let canvas = false;
for (let i = 0; i < 120 && !canvas; i++) {
  await sleep(250);
  canvas = await run("!!document.querySelector('canvas')");
}
await sleep(3000);
report(canvas, "the game starts");
await shot("before-tap.png");

// Headless Chromium starts sound straight away, so put it to sleep as a real
// browser would, then check that a tap wakes it.
await run("Promise.all(__audio.map((a) => a.suspend())).then(() => 0)");
const states = () => run("__audio.map((a) => a.state).join()");
const asleep = await states();
for (const type of ["mousePressed", "mouseReleased"])
  await send("Input.dispatchMouseEvent", { type, x: 5, y: 400, button: "left", clickCount: 1 });
await sleep(1000);
const awake = await states();
report(asleep.includes("suspended") && /^running(,running)*$/.test(awake), `a tap wakes the sound (${asleep || "no sound"} -> ${awake || "no sound"})`);
await shot("after-tap.png");
report(errors.length === 0, `no errors${errors.map((e) => `\n  ${e}`).join("")}`);
await finish();
