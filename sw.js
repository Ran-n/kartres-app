const BUILD = {"id": "386864ec67dc4542", "files": ["./", "assets/Grenze-Variable-dxh902c87e3910ddef.ttf", "assets/Spectral-Regular-dxh8053dc5fc9df7784.ttf", "assets/Spectral-SemiBold-dxh6d12c18cf5e3a7bb.ttf", "assets/breren-logo-dxh278091c674122a73.svg", "assets/dna-dxh631f76def4f3b83.webp", "assets/kartres-dxha87c75e41d75257.js", "assets/kartres_bg-dxh9cce71cc195693c.wasm", "assets/maze-dxhbcbd085d4bf7c.webp", "assets/oak-dxha4dd9e9d4f929f89.webp", "assets/rose-dxh4f69f1ed17d3de6a.webp", "assets/snake-dxh77383c30f3688693.webp", "assets/spiral-dxh35dcb8b391e8dbfc.webp", "assets/stag-dxhf4a2eade78c2e6b6.webp", "assets/tetra-dxha5b669985dc1129.webp", "assets/torc-dxhac30fae2aca27f95.webp", "favicon.ico", "icon-180.png", "icon-192.png", "icon-512.png", "kartres.webmanifest"]};
/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:33:57.701608
+ Revised: 	2026/12/23 18:23:06.600215
*/

// The web release's service worker: it keeps this build's files and serves them from there, so the app opens without a
// connection, in a gym's cellar too.
//
// build.py writes BUILD above this: the build's id (a digest of its files) and the files to keep. Everything the page
// asks for comes from this build's cache, the page too, so one visit never mixes two builds. A new build's worker fills
// its own cache, then waits; the next visit has it take over and reloads once (register.js). The training is never here:
// the page keeps it, and the account server's answers come from another address, which this leaves alone.
"use strict";

const SITE = "kartres-site-";
const CACHE = `${SITE}${BUILD.id}`;
const INDEX = new URL("./", self.location).href;

self.addEventListener("install", (event) => {
  // no-cache: the browser may still hold the previous build's files; an unchanged one costs a 304, not a download
  event.waitUntil(
    caches.open(CACHE).then((cache) => cache.addAll(BUILD.files.map((f) => new Request(f, { cache: "no-cache" }))))
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      for (const key of await caches.keys()) {
        if (key.startsWith(SITE) && key !== CACHE) await caches.delete(key);
      }
      await self.clients.claim();
    })()
  );
});

self.addEventListener("message", (event) => {
  if (event.data === "activate") self.skipWaiting();
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  if (request.method === "GET" && request.url.startsWith(INDEX)) event.respondWith(respond(request));
});

async function respond(request) {
  const cache = await caches.open(CACHE);
  return (await cache.match(request.mode === "navigate" ? INDEX : request)) ?? fetch(request);
}
