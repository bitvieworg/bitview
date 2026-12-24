// @ts-check
// What the orange line is: the money paid for the coins still in use as twenty equal blocks, each at the price it was
// paid at, the line between the tenth and the eleventh.
import { short } from "../assets/lines/chart.js";
import { $, dollars, drawnIn, el, make } from "./parts.js";

/** @param {{ edges: number[], line: number, price: number, name: string }} o `edges`: the price each twentieth of the money was paid under, the first nineteen */
export function drawBlocks({ edges, line, price, name }) {
  $("line-lede").replaceChildren("Take every $100 paid for the coins still in use, and stack it by the price it was paid at. $50 went in below ", make("b", dollars(line)), ", $50 above. That price is the orange line. Of the lines ranked here, it's the one Bitcoin's price has stayed closest to so far.");
  $("line-note").textContent = `Each block is $5 of the $100. A coin counts at Bitcoin's price on the day it last moved, and for more when coins its age move more. The line's full name is ${name}.`;
  // (A block sits at the middle of its twentieth, the first and the last at the one edge they have.)
  const prices = Array.from({ length: 20 }, (_, k) => (k === 0 ? edges[0] : k === 19 ? edges[18] : (edges[k - 1] + edges[k]) / 2));
  // (Piles are counted from the line, so none stands across it.)
  const reach = prices[19] - prices[0], step = [1e3, 2e3, 5e3, 1e4, 2e4, 5e4, 1e5].find((s) => reach / s <= 9) ?? 2e5;
  const piles = new Map();
  prices.forEach((p, k) => { const at = k < 10 ? Math.min(-1, Math.floor((p - line) / step)) : Math.max(0, Math.floor((p - line) / step)); piles.set(at, (piles.get(at) ?? 0) + 1); });
  const keys = [...piles.keys(), Math.floor((price - line) / step)], lo = Math.min(...keys), hi = Math.max(...keys), columns = hi - lo + 1, most = Math.max(...piles.values());
  const box = $("blocks");
  box.style.setProperty("--tall", String(most / columns));
  // (Focus comes here from the button that read them again.)
  (box.tabIndex = -1), box.setAttribute("role", "img"), box.setAttribute("aria-label", `Twenty equal blocks of money by the price paid: ten under ${dollars(line)}, ten over it. Bitcoin is at ${dollars(price)} today.`);
  drawnIn(box, () => {
    const W = box.clientWidth, H = box.clientHeight, foot = 54, head = 30;
    if (!W) return;
    const pitch = Math.min(W / columns, (H - foot - head) / most, 120), left = Math.min((W - pitch * columns) / 2, 0), gap = Math.max(2, pitch * 0.07), floor = H - foot;
    const X = (/** @type {number} */ v) => left + ((v - line) / step - lo) * pitch, svg = el("svg", { viewBox: `0 0 ${W} ${H}`, "aria-hidden": "true" }), at = X(line), end = X(line + (hi + 1) * step);
    for (const [pile, count] of piles) for (let k = 0; k < count; k++) svg.append(el("rect", { class: pile < 0 ? "b-under" : "b-over", x: X(line + pile * step) + gap / 2, y: floor - (k + 1) * pitch + gap / 2, width: pitch - gap, height: pitch - gap, rx: 3 }));
    const top = floor - most * pitch - 6;
    svg.append(el("line", { class: "s-grid", x1: left, x2: end, y1: floor + 0.5, y2: floor + 0.5 }), el("line", { class: "s-line", x1: at, x2: at, y1: top, y2: floor + 10, "stroke-width": 3 }));
    svg.append(el("text", { class: "big-t", x: at - 12, y: top + 2, "text-anchor": "end" }, "$50"), el("text", { class: "big-t", x: at + 12, y: top + 2 }, "$50"), el("text", { class: "t-line", x: at, y: floor + 26, "text-anchor": "middle" }, short(Math.round(line / 100) * 100)));
    const now = X(price), near = Math.abs(now - at) < 70, tx = Math.min(Math.max(now, 34), W - 34);
    svg.append(el("path", { class: "s-price", d: `M${now} ${floor}V${floor + 10}` }), el("text", { class: "t-ink", x: tx, y: floor + (near ? 44 : 26), "text-anchor": "middle" }, "Bitcoin"), el("text", { class: "t-ink", x: tx, y: floor + (near ? 58 : 41), "text-anchor": "middle" }, short(Math.round(price / 100) * 100)));
    box.replaceChildren(svg);
  });
}
