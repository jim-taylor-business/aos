const CACHE_PREFIX = "aos-static-";
const CACHE_NAME = `${CACHE_PREFIX}v1`;
const OFFLINE_URL = "/offline.html";
const PRECACHE_URLS = [
  OFFLINE_URL,
  "/offline-app.js",
  "/register-service-worker.js",
  "/service-worker.js",
  "/manifest.json",
  "/favicon.ico",
  "/favicon.png",
  "/favicon-512.png",
  "/favicon-maskable.png",
  "/icons.svg",
  "/lemmy.svg",
  "/AdwaitaSans-Regular.ttf",
  "/AdwaitaSans-Italic.ttf",
  "/AdwaitaSans-Bold.ttf",
  "/AdwaitaSans-BoldItalic.ttf",
  "/AdwaitaSans-ExtraBold.ttf",
  "/AdwaitaSans-ExtraBoldItalic.ttf",
  "/pkg/aos.css",
  "/pkg/aos.js",
  "/pkg/aos.wasm",
];
const PRECACHED_PATHS = new Set(PRECACHE_URLS);

self.addEventListener("install", (event) => {
  event.waitUntil((async () => {
    const cache = await caches.open(CACHE_NAME);
    await cache.addAll(PRECACHE_URLS);
    await self.skipWaiting();
  })());
});

self.addEventListener("activate", (event) => {
  event.waitUntil((async () => {
    const cacheNames = await caches.keys();
    await Promise.all(cacheNames
      .filter((name) => name.startsWith(CACHE_PREFIX) && name !== CACHE_NAME)
      .map((name) => caches.delete(name)));
    await self.clients.claim();
  })());
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  const url = new URL(request.url);

  if (request.method !== "GET" || url.origin !== self.location.origin) {
    return;
  }

  if (request.mode === "navigate") {
    event.respondWith(fetch(request).catch(async () => {
      const cache = await caches.open(CACHE_NAME);
      const offlinePage = await cache.match(OFFLINE_URL);
      if (!offlinePage) {
        throw new Error("Offline fallback page is missing from the service worker cache.");
      }
      return offlinePage;
    }));
    return;
  }

  if (PRECACHED_PATHS.has(url.pathname)) {
    event.respondWith((async () => {
      const cache = await caches.open(CACHE_NAME);
      const cachedResponse = await cache.match(request);
      if (cachedResponse) {
        return cachedResponse;
      }
      return fetch(request);
    })());
  }
});
