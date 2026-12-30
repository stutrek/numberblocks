// Makes the site work with no network. The first visit to any page saves every
// file of the site, all the games included, and from then on pages open from
// what was saved.
//
// tools/build-site.sh writes FILES above this: each file's path in the site and
// the SHA-256 of what's in it. Any change to the site changes this script, so
// the browser installs it again: it fetches only the files that changed, in the
// background, and the next page opened is the new version.

// Other sites can share this address's storage, so only touch names with this.
const PREFIX = `site ${self.registration.scope} `;
const urlOf = (path) => new URL(path, self.registration.scope).href;
// Saved last, so a version that has it is complete.
const FRONT = "";

const hex = (buffer) => [...new Uint8Array(buffer)].map((b) => b.toString(16).padStart(2, "0")).join("");
const matches = async (response, hash) =>
  hex(await crypto.subtle.digest("SHA-256", await response.clone().arrayBuffer())) === hash;

// Our saved versions, oldest first.
const versions = async () => (await caches.keys()).filter((name) => name.startsWith(PREFIX));
const current = async () => PREFIX + hex(await crypto.subtle.digest("SHA-1", new TextEncoder().encode(JSON.stringify(FILES))));

async function save(cache, path, old) {
  const url = urlOf(path);
  for (const from of [cache, ...old]) {
    const saved = await from.match(url);
    if (saved && (await matches(saved, FILES[path]))) return from === cache ? undefined : cache.put(url, saved);
  }
  const fetched = await fetch(url, { cache: "no-cache" });
  // A server part way through an update can send an old file. Give up then: the
  // version already saved carries on, and the next visit tries again.
  if (!fetched.ok || !(await matches(fetched, FILES[path]))) throw new Error(`${url} is not the file expected`);
  await cache.put(url, fetched);
}

async function install() {
  const name = await current();
  const old = await Promise.all((await versions()).filter((v) => v !== name).map((v) => caches.open(v)));
  const cache = await caches.open(name);
  // One at a time: the games are big, and tablets are short of memory.
  for (const path of Object.keys(FILES).filter((p) => p !== FRONT)) await save(cache, path, old);
  await save(cache, FRONT, old);
  await self.skipWaiting();
}

// Keeps one older version: a page opened just before an update still needs its
// files, which the server no longer has.
async function tidy() {
  const name = await current();
  const complete = [];
  for (const v of await versions()) {
    if (v === name) continue;
    if (await (await caches.open(v)).match(urlOf(FRONT))) complete.push(v);
    else await caches.delete(v);
  }
  for (const v of complete.slice(0, -1)) await caches.delete(v);
  await self.clients.claim();
}

async function answer(request) {
  const url = request.url.replace(/[?#].*$/, "").replace(/\/index\.html$/, "/");
  const name = await current();
  for (const v of [name, ...(await versions()).filter((v) => v !== name).reverse()]) {
    const saved = await (await caches.open(v)).match(url);
    if (saved) return saved;
  }
  return fetch(request);
}

self.addEventListener("install", (e) => e.waitUntil(install()));
self.addEventListener("activate", (e) => e.waitUntil(tidy()));
self.addEventListener("fetch", (e) => {
  if (e.request.method === "GET" && e.request.url.startsWith(self.registration.scope)) e.respondWith(answer(e.request));
});
