// @ts-check
// What this browser remembers of a visitor. Where it is told to remember nothing, asking throws: then it is remembered until the page goes.
/** @param {"localStorage" | "sessionStorage"} which */
function store(which) {
  const here = /** @type {Map<string, string>} */ (new Map());
  return {
    get(/** @type {string} */ key) { try { return globalThis[which].getItem(key); } catch { return here.get(key) ?? null; } },
    set(/** @type {string} */ key, /** @type {string} */ value) { try { globalThis[which].setItem(key, value); } catch { here.set(key, value); } },
  };
}
/** Until the tab is closed; and for good. */
export const tab = store("sessionStorage"), always = store("localStorage");
