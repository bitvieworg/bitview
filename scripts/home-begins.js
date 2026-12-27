// "Go back to", as this part of the page is read (home-rows.mjs puts this there): the last ten apps opened from here, newest first, once there are three; kept in this browser alone. Come back to, the page has the ones it was left with.
{
  const read = (store, key) => { try { return globalThis[store].getItem(key); } catch { return null; } }; // (Told to remember nothing, a browser throws.)
  const cards = new Map([...document.querySelector("#small").content.children].map((card) => [card.querySelector("a").dataset.app, card])), was = performance.getEntriesByType("navigation")[0]?.type !== "navigate" && JSON.parse(read("sessionStorage", "home-place"));
  // (What an older release was left with is its own HTML, not names: then as for one who comes.)
  const back = (Array.isArray(was?.again) ? was.again : (read("localStorage", "opened") ?? "").split(",")).filter((app) => cards.has(app)).slice(0, 10);
  if (back.length > 2) {
    document.querySelector("#again").innerHTML = '<section class="row small-again"><h2>Go back to</h2><ul></ul></section>';
    document.querySelector("#again ul").append(...back.map((app) => cards.get(app)));
  }
}
