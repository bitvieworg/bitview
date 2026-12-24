// @ts-check
// What is open over the page, one level over the other: each is one step of the browser's Back. The address stays the page's own.

/** @type {{ el: HTMLElement, name: string, from: Element | null }[]} */
const levels = [];
let /** @type {() => void} */ changed = () => {};
/** Calls `then` each time a level opens or closes. @param {() => void} then */
export const onLevels = (then) => { changed = then; };
/** Where the way out of the top one leads; undefined when none is open. */
export const wayOut = () => levels.at(-1)?.name;

function told() {
  const page = ["front", "below"].map((id) => /** @type {HTMLElement} */ (document.getElementById(id)));
  for (const el of [...page, ...levels.slice(0, -1).map((level) => level.el)]) el.inert = levels.length > 0;
  document.body.classList.toggle("open", levels.length > 0);
  changed();
}
/** @param {string} name where the way out leads @param {string} kind its class @param {(el: HTMLElement) => void} fill */
export function open(name, kind, fill) {
  const el = document.createElement("section");
  el.className = `level ${kind}`;
  el.tabIndex = -1;
  levels.push({ el, name, from: document.activeElement });
  document.body.append(el);
  fill(el);
  history.pushState({ level: levels.length }, "");
  told();
  el.focus({ preventScroll: true });
}
/** Closes what stands above the state one went back to. @param {any} state @returns {boolean} whether that was a level's step */
export function closeTo(state) {
  const keep = state?.level ?? 0, was = levels.length;
  while (levels.length > keep) {
    const { el, from } = /** @type {(typeof levels)[number]} */ (levels.pop());
    el.remove();
    told();
    if (from instanceof HTMLElement) from.focus({ preventScroll: true });
  }
  return was > 0 || keep > 0;
}
