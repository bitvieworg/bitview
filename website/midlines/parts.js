// @ts-check
// What every part of the page writes and draws with.
import { WHOLE, apart as gap } from "./study.js";

/** The words on a chart, and on the drawings under it, grow with the window. */
export const SIZE = innerWidth >= 2200 ? 17 : innerWidth >= 1700 ? 15 : innerWidth >= 1200 ? 13 : 12, SMALL = innerWidth >= 1700 ? 14 : 12;
document.documentElement.style.setProperty("--small", `${SMALL}px`);

export const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
export const make = (/** @type {string} */ tag, /** @type {string} */ text) => /** @type {any} */ (Object.assign(document.createElement(tag), { textContent: text }));
/** An SVG element with its attributes and, given, its text. */
export const el = (/** @type {string} */ name, /** @type {Record<string, string | number>} */ attrs = {}, text = "") => {
  const e = document.createElementNS("http://www.w3.org/2000/svg", name);
  for (const k in attrs) e.setAttribute(k, String(attrs[k]));
  if (text) e.textContent = text;
  return e;
};
/** 1st, 2nd, 40th. */
export const ord = (/** @type {number} */ n) => n + (n % 100 > 10 && n % 100 < 14 ? "th" : (["th", "st", "nd", "rd"][n % 10] ?? "th"));
export const dollars = (/** @type {number} */ v) => `$${WHOLE.format(v)}`;
/** How far a price at `ratio` times a line is from it: its figure and its side; from ten times the line, how many times it. */
export const apart = (/** @type {number} */ ratio) => { const figure = gap(100 * Math.abs(ratio - 1)); return { figure, side: figure.endsWith("×") ? "the line" : ratio < 1 ? "below" : "above" }; };
export const said = (/** @type {number} */ ratio) => { const { figure, side } = apart(ratio); return side === "the line" ? `at ${figure} it` : `${figure} ${side}`; };
/** The handle dragged under a picture: a slider, its words in a span, its reach a finger wide. */
export function grip(/** @type {string} */ label) {
  const b = make("button", "");
  (b.type = "button"), (b.className = "grip"), b.append(make("span", ""), document.createElement("i"));
  b.setAttribute("role", "slider"), b.setAttribute("aria-label", label);
  return /** @type {HTMLButtonElement} */ (b);
}
/** A picture drawn once its box has a size (the observer's first word), and again when that changes or the fonts are in. */
export const drawnIn = (/** @type {HTMLElement} */ box, /** @type {() => void} */ draw) => { new ResizeObserver(draw).observe(box), document.fonts.ready.then(draw); };
