// @ts-check
// What both Miners pages are made of: a section, the faces, and blocks read against the expected ones.
import { failed } from "/assets/read.js";
import { el } from "./kit.js";

export const signed = (/** @type {number} */ share) => `${share > 0 ? "+" : "−"}${Math.abs(share * 100).toFixed(1)}%`;
/** A match as a percent with one decimal, and "100%" only for a block that matched whole once rounded. */
export const matchText = (/** @type {number} */ match) => (match >= 99.95 ? "100%" : `${match.toFixed(1)}%`);

/**
 * What a list of full blocks did against the blocks Bitview's node expected at the time.
 * For now read from each pool's last hundred blocks; the server would serve it per pool and per builder.
 */
export function audit(/** @type {any[]} */ blocks) {
  const seen = blocks.filter((b) => b.extras?.matchRate != null && b.extras.expectedFees > 0);
  const sum = (/** @type {(b: any) => number} */ of) => seen.reduce((s, b) => s + of(b), 0);
  return { n: seen.length, match: sum((b) => b.extras.matchRate) / seen.length, gap: sum((b) => b.extras.totalFees) / sum((b) => b.extras.expectedFees) - 1, since: Math.min(...seen.map((b) => b.timestamp)) };
}

export const part = (/** @type {string} */ kicker, /** @type {Node} */ sentence, /** @type {string | (string | Node)[] | null} */ note, /** @type {(Node | null)[]} */ ...figure) => el("section", {}, el("p", { className: "kicker" }, kicker), sentence, note ? el("p", { className: "sub" }, note) : null, ...figure);

/** The page's faces, read before anything is measured or drawn with them; a reader who blocks them gets the page in the fallbacks. */
export function faces() {
  const style = getComputedStyle(document.documentElement), of = (/** @type {string} */ name) => style.getPropertyValue(name);
  return Promise.all([`${of("--display-weight")} 40px ${of("--display")}`, `500 13px ${of("--mono")}`, `600 13px ${of("--mono")}`, `500 14px ${of("--ui")}`].map((face) => document.fonts.load(face).catch(() => {})));
}

/** Settles once `node` comes within `margin` of the screen. */
export const near = (/** @type {Element} */ node, /** @type {string} */ margin) =>
  new Promise((done) => new IntersectionObserver(([entry], watch) => entry.isIntersecting && (watch.disconnect(), done(undefined)), { rootMargin: margin }).observe(node));

/** A part read once it nears the screen: it holds its room until then, and says so if it can't be read, with a Try again. */
export const later = (/** @type {() => Promise<Node | (Node | string)[]>} */ load) => {
  const host = el("div", { className: "wait" });
  const fill = () => load().then((nodes) => (host.classList.remove("wait"), host.replaceChildren(...[nodes].flat())), (error) => (console.error(error), host.replaceChildren(...failed(error, fill, "again"))));
  near(host, "600px").then(fill);
  return host;
};
/** A list kept one tap away, read when first opened. */
export const fold = (/** @type {string} */ title, /** @type {() => Promise<Node | (Node | string)[]>} */ load) => {
  const box = el("details", { className: "fold" }, el("summary", {}, title));
  box.addEventListener("toggle", () => box.append(later(load)), { once: true });
  return box;
};
