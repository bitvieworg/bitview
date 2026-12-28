// @ts-check
// In a page opened from one of Home's posters (grow.js tells it the colour behind the poster): the poster stays until the page says that its first screen is drawn (bitviewLaunch.ready) or all of it (its root without data-drawing), 1.2 s at most;
// then the one fades into the other, and so on the way back. Run in the head, before anything is shown: by launch.js, else by the page itself (page-blocks.mjs). Any other visit has none of it.
(() => {
  const root = document.documentElement;
  let colour = null;
  try { colour = sessionStorage.getItem("behind"); sessionStorage.removeItem("behind"); } catch {} // (told to remember nothing, a browser throws)
  if (!colour) return;
  root.dataset.fromPoster = "";
  const api = /** @type {any} */ (window).bitviewLaunch, first = Promise.withResolvers();
  if (api) { const { ready } = api; api.ready = () => { ready(); first.resolve(0); }; }
  document.head.append(Object.assign(document.createElement("style"), { textContent: `
    @media (prefers-reduced-motion: no-preference) { @view-transition { navigation: auto; } }
    ::view-transition-group(root), ::view-transition-old(root), ::view-transition-new(root) { animation-duration: .2s; }
    [data-stays]::view-transition-group(root), [data-stays]::view-transition-old(root), [data-stays]::view-transition-new(root) { animation-play-state: paused; }
    [data-stays], [data-stays] body { background: var(--behind) !important; }
    [data-stays] * { transition: none !important; }` }));
  addEventListener("pagereveal", ({ viewTransition }) => {
    if (!viewTransition || root.dataset.drawing === undefined) return;
    const go = () => { delete root.dataset.stays; root.style.removeProperty("--behind"); };
    // (Two frames on: the page's first whole painting takes an iPhone up to 0.15 s, and a fade already running would be over before it's seen.)
    const soon = () => { drawn.disconnect(); clearTimeout(late); requestAnimationFrame(() => requestAnimationFrame(go)); };
    const drawn = new MutationObserver(() => { if (root.dataset.drawing === undefined) soon(); }), late = setTimeout(soon, 1200);
    first.promise.then(soon);
    // (Behind an iPhone's clock and its bar Safari shows the page's own ground: until then the picture's.)
    root.style.setProperty("--behind", colour); root.dataset.stays = "";
    drawn.observe(root, { attributeFilter: ["data-drawing"] });
  }, { once: true });
})();
