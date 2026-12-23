// @ts-check
// The last picture: every price from one day until now.
import { inks, mean } from "./draw.js";
import { shortDate } from "./days.js";

/** @typedef {import("./told.js").Days} Days */
/** @typedef {CanvasRenderingContext2D} Pen */
const FACE = "system-ui, sans-serif";
const over = (/** @type {number} */ a, /** @type {number} */ b, /** @type {(i: number) => number} */ f) => {
  let sum = 0;
  for (let i = a; i < b; i++) sum += f(i);
  return sum / Math.max(1, b - a);
};
function dot(/** @type {Pen} */ c, /** @type {number} */ x, /** @type {number} */ y) {
  const { ground, ink } = inks();
  for (const [r, colour] of /** @type {[number, string][]} */ ([[8, ground], [5, ink]])) ((c.fillStyle = colour), c.beginPath(), c.arc(x, y, r, 0, 7), c.fill());
}
/** The price as a hill from the first day to now, from nothing up, each day in its colour; a line at what it cost on the first day. */
export function hill(/** @type {Pen} */ c, /** @type {Days} */ days, /** @type {number} */ from, /** @type {number} */ w, /** @type {number} */ h) {
  const P = days.day.price_close,
    n = days.last - from + 1,
    k = c.getTransform().a,
    cols = Math.round(w * k),
    price = (/** @type {number} */ i) => P[i] || 0,
    { ink } = inks();
  let most = 0;
  for (let i = from; i <= days.last; i++) most = Math.max(most, price(i));
  const floor = h - 26,
    Y = (/** @type {number} */ p) => floor - (p / most) * (floor - 12);
  for (let p = 0; p < cols; p++) {
    const a = from + Math.floor((p / cols) * n),
      b = Math.max(a + 1, from + Math.floor(((p + 1) / cols) * n)),
      y = Y(over(a, b, price));
    c.fillStyle = mean(days, a, b) ?? "transparent";
    c.fillRect(p / k, y, 1.02 / k, floor - y);
  }
  const then = price(from);
  c.fillStyle = ink;
  c.font = `560 15px ${FACE}`;
  c.fillText(shortDate(from), 18, h - 5);
  if (n < 2) return;
  c.textAlign = "right";
  c.fillText(shortDate(days.last), w - 18, h - 5);
  c.textAlign = "left";
  if (then) {
    c.strokeStyle = ink;
    c.lineWidth = 1.5;
    c.setLineDash([2, 5]);
    c.lineCap = "round";
    c.beginPath();
    c.moveTo(0, Y(then));
    c.lineTo(w, Y(then));
    c.stroke();
    c.setLineDash([]);
    dot(c, 9, Y(then));
  }
  dot(c, w - 9, Y(price(days.last)));
}
