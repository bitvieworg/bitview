// @ts-check
// What both Miners pages are made of: a section, the faces, and blocks read against the expected ones.
import { failed } from "/assets/read.js";
import { el } from "./kit.js";

/** A share as a percent with one decimal and its sign, none for one that rounds to zero. */
export const signed = (/** @type {number} */ share) => {
  const percent = Math.abs(share * 100).toFixed(1);
  return `${percent === "0.0" ? "" : share > 0 ? "+" : "−"}${percent}%`;
};
/** A match as a percent with one decimal, and "100%" only for a block that matched whole once rounded. */
export const matchText = (/** @type {number} */ match) => (match >= 99.95 ? "100%" : `${match.toFixed(1)}%`);

export const part = (/** @type {string} */ kicker, /** @type {Node} */ sentence, /** @type {string | (string | Node)[] | null} */ note, /** @type {(Node | null)[]} */ ...figure) => el("section", {}, el("p", { className: "kicker" }, kicker), sentence, note ? el("p", { className: "sub" }, note) : null, ...figure);

/** The page's faces, read before anything is measured or drawn with them; a reader who blocks them gets the page in the fallbacks. */
// (Each by its own name, a list's first: Chromium gives up at once on a list whose fallback the machine lacks.)
export function faces() {
  const style = getComputedStyle(document.documentElement), of = (/** @type {string} */ name) => style.getPropertyValue(name).split(",")[0];
  return Promise.all([`${of("--display-weight")} 40px ${of("--display")}`, `500 13px ${of("--mono")}`, `600 13px ${of("--mono")}`, `500 14px ${of("--ui")}`].map((face) => document.fonts.load(face).catch(console.error)));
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
