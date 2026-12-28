// @ts-check
// A showcase's launch, loaded first in each head, holding the page only for what must come before it: bitviewLaunch,
// whose ready() a page calls once its first screen is drawn; on iOS's home screen the launch itself (app.js), and from a poster
// on Home its way in (arrives.js), written in parser-blocking for the first frame. Only iOS has a launch screen to hand
// over from (navigator.standalone). The rest waits (late.js); the app's manifest is the page's HTML (scripts/home.mjs).
(() => {
  const script = /** @type {HTMLScriptElement} */ (document.currentScript);
  // A classic script has no import.meta.resolve: a site file's address as the page's import map gives it (the file's
  // own, else under its "/"), for these scripts and the ones they load. A page without a map: the plain address.
  const imports = JSON.parse(document.querySelector('script[type="importmap"]')?.textContent || "{}").imports ?? {};
  const resolve = (/** @type {string} */ path) => imports[path] ?? (imports["/"] ?? "/") + path.slice(1);
  /** @type {any} */ (window).bitviewLaunch = { ready: () => {}, script, resolve };
  const first = (/** @type {string} */ path) => document.write(`<script src="${resolve(path)}"></script>`);
  if (/** @type {any} */ (navigator).standalone) first("/assets/launch/app.js");
  try { if (sessionStorage.behind) first("/assets/home/arrives.js"); } catch {}
  document.head.append(Object.assign(document.createElement("script"), { src: resolve("/assets/launch/late.js"), async: true }));
})();
