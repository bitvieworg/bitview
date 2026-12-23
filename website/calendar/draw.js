// @ts-check
// What both hands need below the picture: a canvas at its box's size, days as colour, a finger that reads, a sheet over the page.
import { css, heat, inkOn } from "./colour.js";
import { BORN, YEAR } from "./cloth.js";
import { row } from "./day.js";
import { dayMonth, longDate, usd } from "./days.js";
import { ends, happened, prices } from "./told.js";

/** @typedef {import("./told.js").Days} Days */
/** @typedef {CanvasRenderingContext2D} Pen */
const drawn = new Map(),
  watch = new ResizeObserver((all) => {
    for (const { target } of all) drawn.get(target)?.();
  });
/** Draws a canvas at its box's size, and again when that changes. */
export function paint(/** @type {HTMLCanvasElement} */ canvas, /** @type {(c: Pen, w: number, h: number) => void} */ draw) {
  let was = "";
  const go = () => {
    const w = canvas.clientWidth,
      h = canvas.clientHeight,
      k = devicePixelRatio || 1;
    if (!w || !h || was === `${w} ${h}`) return;
    was = `${w} ${h}`;
    canvas.width = Math.round(w * k);
    canvas.height = Math.round(h * k);
    const c = /** @type {Pen} */ (canvas.getContext("2d"));
    c.scale(k, k);
    draw(c, w, h);
  };
  drawn.set(canvas, go);
  watch.observe(canvas);
  go();
}
/** The page's own ground and ink, for a canvas. */
export const inks = () => {
  const s = getComputedStyle(/** @type {HTMLElement} */ (document.getElementById("picture")));
  return { ground: s.backgroundColor, ink: s.color };
};
export const shade = (/** @type {Days} */ days, /** @type {number} */ i) => {
  const h = days.height(i);
  return h === null ? null : heat(h);
};
/** The mean colour of the days from `a` up to `b`; null when none had a price. */
export function mean(/** @type {Days} */ days, /** @type {number} */ a, /** @type {number} */ b) {
  const sum = [0, 0, 0];
  let n = 0;
  for (let i = a; i < Math.max(b, a + 1); i++) {
    const v = shade(days, i);
    if (v) (n++, v.forEach((x, k) => (sum[k] += x * x)));
  }
  return n ? css(/** @type {import("./colour.js").RGB} */ (sum.map((x) => Math.round(Math.sqrt(x / n))))) : null;
}
/** Days `a` to `b`, `b` with it, as threads side by side in a box; `down` lays them one under the other. */
export function threads(/** @type {Pen} */ c, /** @type {Days} */ days, /** @type {number} */ a, /** @type {number} */ b, /** @type {number[]} */ [x, y, w, h], down = false, bare = "") {
  const k = c.getTransform().a,
    long = Math.round((down ? h : w) * k),
    n = b - a + 1;
  for (let p = 0; p < long; p++) {
    const first = a + Math.floor((p / long) * n),
      colour = mean(days, first, a + Math.floor(((p + 1) / long) * n)) ?? bare;
    if (!colour) continue;
    c.fillStyle = colour;
    down ? c.fillRect(x, y + p / k, w, 1.02 / k) : c.fillRect(x + p / k, y, 1.02 / k, h);
  }
}
export const under = (/** @type {Days} */ days, /** @type {number} */ i) => {
  const h = days.height(i);
  return h === null ? "no price yet" : h === 1 ? "a new highest close" : `${Math.max(1, Math.round((1 - h) * 100))}% under`;
};
/** What a finger reads of a day. */
export const reading = (/** @type {Days} */ days, /** @type {number} */ i) => `<b>${longDate(i)}</b>${days.day.price_close[i] > 0 ? `${usd(days.day.price_close[i])}, ` : ""}${under(days, i)}`;

/**
 * A finger begun sideways, or a pointer, reads; a press opens. Begun up or down it scrolls the page.
 * @param {HTMLElement} box @param {{ at: (x: number, y: number) => string, press?: (x: number, y: number) => void }} o `at` says what to show above the finger
 */
export function reads(box, { at, press }) {
  const tag = document.createElement("div");
  tag.className = "tag";
  tag.hidden = true;
  box.append(tag);
  let from = /** @type {number[] | null} */ (null),
    slid = false;
  const show = (/** @type {PointerEvent} */ e) => {
    const r = box.getBoundingClientRect(),
      x = Math.max(0, Math.min(r.width - 0.01, e.clientX - r.left)),
      y = Math.max(0, Math.min(r.height - 0.01, e.clientY - r.top)),
      text = at(x, y);
    tag.hidden = !text;
    if (!text) return;
    tag.innerHTML = text;
    const w = tag.offsetWidth,
      left = Math.max(8 - r.left, Math.min(document.documentElement.clientWidth - 8 - w - r.left, x - w / 2));
    tag.style.translate = `${left}px ${Math.max(6 - r.top, y - tag.offsetHeight - (e.pointerType === "mouse" ? 18 : 48))}px`;
  };
  const still = () => ((from = null), (tag.hidden = true));
  box.addEventListener("pointerdown", (e) => ((from = [e.clientX, e.clientY]), (slid = false)));
  box.addEventListener("pointermove", (e) => {
    if (e.pointerType === "mouse" && !from) return show(e);
    if (!from) return;
    if (!slid && Math.abs(e.clientX - from[0]) > 6) ((slid = true), box.setPointerCapture(e.pointerId));
    if (slid) show(e);
  });
  for (const end of ["pointerup", "pointercancel", "pointerleave"]) box.addEventListener(end, still);
  box.addEventListener("click", (e) => {
    if (slid) return (e.preventDefault(), e.stopPropagation(), void (slid = false));
    const r = box.getBoundingClientRect();
    press?.(e.clientX - r.left, e.clientY - r.top);
  }, true);
  box.addEventListener("contextmenu", (e) => e.pointerType !== "mouse" && e.preventDefault());
}

// ---- A sheet over the page: nothing under it moves ---------------------------------------------------------------------------------
const sheet = document.createElement("dialog");
sheet.className = "sheet";
document.body.append(sheet);
addEventListener("popstate", () => sheet.close());
// Closed by hand or by Escape: its step goes too.
sheet.addEventListener("close", () => history.state?.sheet && history.back());
sheet.addEventListener("click", (e) => {
  const t = /** @type {HTMLElement} */ (e.target);
  if (t === sheet || t.closest(".shut, a[href^='/calendar']")) sheet.close();
});
function open(/** @type {string} */ html) {
  sheet.innerHTML = `<div class="in" tabindex="-1" autofocus><div class="bar"><a class="brand" href="/"><img src="/assets/logo/logo.svg" alt="" />Bitview</a><button class="shut">‹ All days</button></div>${html}</div>`;
  // A step of its own, so the browser's Back closes it.
  if (!sheet.open) /** @type {any} */ (window).entryPlace.start(location.pathname + location.search, scrollY, { state: { sheet: true } });
  sheet.showModal();
  sheet.scrollTop = 0;
}
/** A year, opened: its days, its four prices, what happened. */
export async function openYear(/** @type {Days} */ days, /** @type {number} */ y) {
  const { year, strip, last, priced, done, from } = ends(days, y),
    list = () => (happened(days).get(y) ?? []).map((e) => row(days, e.i, e.text, "", e.source, dayMonth)).join("");
  open(`<h2>${year}</h2><canvas class="whole"></canvas><dl class="four"></dl><ol class="list"></ol>`);
  const q = (/** @type {string} */ s) => /** @type {HTMLElement} */ (sheet.querySelector(s));
  const here = q(".in");
  if (priced) paint(/** @type {HTMLCanvasElement} */ (q("canvas")), (c, w, h) => threads(c, days, strip[0], last, [0, 0, w, h], false, "transparent"));
  else q("canvas").remove();
  q(".four").innerHTML = priced ? "" : `<dt>No price yet</dt><dd>${longDate(days.priced)} had the first</dd>`;
  q(".list").innerHTML = list();
  days.whole().then(() => here.isConnected && (q(".list").innerHTML = list()), () => {});
  if (!priced) return;
  try {
    const p = await prices(days, y);
    if (here.isConnected) q(".four").innerHTML = four(p, done, from === days.priced);
  } catch {
    if (here.isConnected) q(".four").innerHTML = `<dt>Its prices could not be read</dt><dd>Open it again to retry</dd>`;
  }
}
export const four = (/** @type {{ first: number, low: number, high: number, last: number }} */ p, /** @type {boolean} */ done, first = false) =>
  [[first ? "First price" : "Began at", p.first], ["Low", p.low], ["High", p.high], [done ? "Ended at" : "Now", p.last]].map(([k, v]) => `<dt>${k}</dt><dd>${usd(+v)}</dd>`).join("");
export const openHow = () =>
  open(`<h2>Where the prices come from</h2><dl class="how">${Object.entries({
    Day: "Midnight to midnight, universal time.",
    Price: "The day’s close: from exchanges’ records until January 2015, since then our own estimate from the chain.",
    Colour: "That close as a share of the highest close until then.",
    "A fall": "From a highest close until a day closes higher. A year’s low and high are the real ones, between closes too.",
    "Your date": "Kept in this browser. It is never sent to us and never in the address.",
    Source: "Bitview’s own reading of the chain, but for the early prices and the underlined events.",
  }).map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join("")}</dl>`);

// ---- One's own days: the date, and the picture to send -----------------------------------------------------------------------------
const picture = (/** @type {BlobPart} */ of) => new File([of], "every-day-of-bitcoin.png", { type: "image/png" });
/** Whether this device can hand a picture on; where it can't, it is saved, and the buttons say which. */
export const SHARES = !!navigator.canShare?.({ files: [picture("-")] });
/** Shows the picture first; its button shares or saves it. */
export function send(/** @type {(c: Pen, w: number, h: number) => void} */ draw) {
  const canvas = document.createElement("canvas");
  canvas.width = 1080;
  canvas.height = 1920;
  const c = /** @type {Pen} */ (canvas.getContext("2d"));
  c.scale(2.5, 2.5);
  draw(c, 432, 768);
  canvas.toBlob((blob) => {
    if (!blob) return;
    const file = picture(blob),
      url = URL.createObjectURL(blob);
    open(`<img class="sent" src="${url}" alt="The picture that is sent" />${SHARES ? '<button class="go">Share it</button>' : `<a class="go" href="${url}" download="${file.name}">Save it</a>`}`);
    sheet.addEventListener("close", () => URL.revokeObjectURL(url), { once: true });
    if (SHARES) sheet.querySelector("button.go")?.addEventListener("click", () => navigator.share({ files: [file] }).catch(() => {}));
  });
}
/** Words on a canvas, broken where they no longer fit. Gives the height they took. */
export function write(/** @type {Pen} */ c, /** @type {string} */ text, /** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ w, /** @type {number} */ line) {
  let now = "",
    rows = 0;
  for (const t of text.split(" ")) {
    if (now && c.measureText(`${now} ${t}`).width > w) (c.fillText(now, x, y + rows++ * line), (now = t));
    else now = now ? `${now} ${t}` : t;
  }
  c.fillText(now, x, y + rows * line);
  return (rows + 1) * line;
}
export { BORN, YEAR, css, heat, inkOn };
