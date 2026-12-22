// @ts-check
// A line's own figures, one line at a time and every line sorted by any of them; and what the first line's lead leaves
// out. Every figure is the page's stored one, written by its own columns.
import { COLUMNS, NUMBERS, HOLD, FOLLOW, fullName } from "./study.js";
import { term } from "../assets/terms/terms.js";
import { $, apart, drawnIn, el, make, ord, said } from "./parts.js";

/** The distances written beside the picture, those it reaches. */
const LEVELS = [0.1, 0.5, 2, 10, 100];
/** @type {{ first: boolean, years: { at: number, year: number }[], ratios: Float64Array } | null} */ let shown = null;
/** The price against the line laid flat, week by week: the first chart's lower half, for any line. */
function drawAgainst() {
  const box = $("against"), W = box.clientWidth, H = box.clientHeight;
  if (!shown || !W) return;
  const { first, years, ratios } = shown, n = ratios.length, right = W - 68, foot = H - 24, logs = ratios.map(Math.log), hi = Math.max(Math.log(1.6), ...logs), lo = Math.min(-Math.log(1.6), ...logs);
  const X = (/** @type {number} */ k) => (k / (n - 1)) * right, Y = (/** @type {number} */ v) => 8 + ((hi - v) / (hi - lo)) * (foot - 20), svg = el("svg", { viewBox: `0 0 ${W} ${H}`, "aria-hidden": "true" });
  let d = "";
  for (let k = 0; k < n; k++) d += `${k ? "L" : "M"}${X(k).toFixed(1)} ${Y(logs[k]).toFixed(1)}`;
  const now = Y(logs[n - 1]), base = Y(0), label = (/** @type {number} */ y, /** @type {string} */ text, cls = "") => svg.append(el("text", { x: W, y: y + 4, "text-anchor": "end", class: cls }, text));
  svg.append(el("path", { class: "s-gap", d: `${d}L${right} ${base}L0 ${base}Z` }), el("line", { class: first ? "s-line" : "s-pick", x1: 0, x2: right, y1: base, y2: base }), el("path", { class: "s-price", d }), el("circle", { class: "d-price", cx: right, cy: now, r: 5 }));
  const a = apart(ratios[n - 1]);
  label(now, a.side === "the line" ? a.figure : `${a.side === "below" ? "−" : "+"}${a.figure}`, "t-ink");
  for (const v of [1, ...LEVELS]) { const y = Y(Math.log(v)); if (y > 4 && y < foot - 8 && Math.abs(y - now) > 16 && (v === 1 || Math.abs(y - base) > 16)) label(y, v === 1 ? "0%" : v >= 10 ? `${v}×` : `${v < 1 ? "−" : "+"}${Math.round(Math.abs(v - 1) * 100)}%`); }
  let taken = 0;
  for (const { at, year } of years) { const x = X(at); if (x < taken || x > right - 14) continue; (taken = x + 64), svg.append(el("text", { x, y: H - 2, "text-anchor": "middle" }, String(year))); }
  box.setAttribute("role", "img"), box.setAttribute("aria-label", `Bitcoin's price against the line since ${NUMBERS.from}: ${said(ratios[n - 1])} today`);
  box.replaceChildren(svg);
}
export const watchOwn = () => drawnIn($("against"), drawAgainst);

/** What a line's own figures are, in words that follow the figure: `COLUMNS`' but the first, in their order. */
const OWN = [
  "away on a typical day: nearer on half the days, further on the other half",
  "of days Bitcoin closed above it",
  `times a year Bitcoin crossed it and stayed across for ${HOLD} days`,
  `is how far it moves when Bitcoin moves 1% over ${FOLLOW} days`,
];
/** The line picked, or the first: the price against it since the first year, and its four figures. */
export function drawOwn(/** @type {any} */ row, /** @type {boolean} */ first, /** @type {Float64Array} */ ratios, /** @type {{ at: number, year: number }[]} */ years) {
  const whole = ratios.every((v) => v > 0);
  ($("against").hidden = !whole), (shown = whole ? { first, years, ratios } : null), drawAgainst();
  // (Its name says what it is, in the server's own words, with its page in the catalog; kept while it is the same line,
  // so its card stays open as the line's prices come in.)
  const box = $("own-name");
  if (/** @type {HTMLElement | null} */ (box.firstElementChild)?.dataset.term !== row.id) box.replaceChildren(term(row.id, fullName(row), undefined, box));
  /** @type {Element} */ (box.firstElementChild).classList.add(first ? "is-first" : "is-pick");
  // (Every figure but the first, its place, which the strings say.)
  $("own-figures").replaceChildren(...COLUMNS.slice(1).map((c, k) => { const li = document.createElement("li"); li.append(make("b", c.said(row)), make("span", OWN[k])); return li; }));
}

/**
 * The list's orders, a button each; the one on, pressed again, runs the other way. `rows` are the list's own, moved and
 * never made again, so a pick stays picked.
 * @param {{ row: any, li: HTMLElement, figure: HTMLElement, rule: HTMLElement }[]} rows
 */
export function sorted(rows) {
  const buttons = COLUMNS.map((o) => Object.assign(make("button", o.name), { type: "button" }));
  let on = -1, back = false;
  const sort = (/** @type {number} */ k) => {
    (back = k === on && !back), (on = k);
    const { said, by: value, what, ways, size } = COLUMNS[k], most = Math.max(...rows.map((r) => size(r.row)));
    buttons.forEach((b, i) => { b.setAttribute("aria-pressed", String(i === k)), (b.dataset.back = String(i === k && back)); });
    $("names-what").textContent = `${what} ${ways[Number(back)]}`;
    for (const r of rows) (r.figure.textContent = said(r.row)), (r.rule.style.width = `calc((100% - 6px) * ${(size(r.row) / most).toFixed(4)})`);
    const by = (/** @type {typeof rows[0]} */ a, /** @type {typeof rows[0]} */ b) => value(a.row) - value(b.row) || a.row.score - b.row.score;
    $("list").append(...rows.toSorted((a, b) => (back ? by(b, a) : by(a, b))).map((r) => r.li));
  };
  buttons.forEach((b, k) => b.addEventListener("click", () => sort(k)));
  $("orders").replaceChildren(...buttons), sort(0);
}

/** The first line's place in each year alone, as strings, and what else its lead leaves out. */
export function drawLimits(/** @type {ReturnType<typeof import("./study.js").words>} */ { years, title, lede, note, limits }) {
  const worst = Math.max(...years.map((y) => y.place)), box = $("places");
  ($("limits-title").textContent = title), ($("limits-lede").textContent = lede), ($("limits-note").textContent = note), prose("limits-prose", limits);
  box.setAttribute("role", "img"), box.setAttribute("aria-label", years.map(({ year, place }) => `${year}: ${ord(place)}`).join(", "));
  drawnIn(box, () => {
    const W = box.clientWidth, H = box.clientHeight, lane = W / years.length, top = 34, svg = el("svg", { viewBox: `0 0 ${W} ${H}`, "aria-hidden": "true" });
    if (!W) return;
    svg.append(el("text", { x: 0, y: 10, class: "t-ink" }, "1st place"), el("line", { class: "s-rule", x1: 0, x2: W, y1: top - 14, y2: top - 14 }));
    years.forEach(({ year, place }, k) => {
      const x = (k + 0.5) * lane, y = top + ((place - 1) / Math.max(1, worst - 1)) * (H - top - 62);
      svg.append(el("line", { class: "s-line", x1: x, x2: x, y1: top - 13, y2: y }), el("circle", { class: "d-line", cx: x, cy: y, r: 7 }), el("text", { class: "t-ink", x, y: y + 24, "text-anchor": "middle" }, ord(place)), el("text", { x, y: H - 2, "text-anchor": "middle" }, lane < 32 ? `’${year.slice(2)}` : year));
    });
    box.replaceChildren(svg);
  });
}
/** Notes, each a heading and its words. */
export const prose = (/** @type {string} */ id, /** @type {[string, string][]} */ notes) => $(id).replaceChildren(...notes.map(([head, text]) => { const p = make("p", ` ${text}`); p.prepend(make("b", head)); return p; }));
