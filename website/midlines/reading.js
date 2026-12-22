// @ts-check
// A chart that is read by dragging it: the day read, the grip under it, and the room its words keep.
import { sideways, SLOP } from "../modules/bitview-charts/index.js";
import { Custom } from "../modules/bitview-charts/custom.js";
import { rightBlank } from "../modules/bitview-charts/timeline.js";
import { FROM, dated } from "./study.js";
import { $, SIZE, apart, grip } from "./parts.js";

/** The room left after the last day, in pixels, by a view's button or by hand (heroChart's own END). */
const END = 4;
/** The grip's margin, in pixels: its paper ring, so the chart's words never touch it. */
const RING = 7;
/** Where the page's words begin, from `box`'s left edge: a chart's lines run to the screen's edge, under a phone's cutout; no word does. */
const margin = (/** @type {HTMLElement} */ box) => Math.max(0, $("lead").getBoundingClientRect().left - box.getBoundingClientRect().left);
/** Blank words about `width` wide, for a tag that keeps the axis's years clear of it. */
const blank = (/** @type {number} */ width) => "\u2003".repeat(Math.max(0, Math.ceil((width - 16) / SIZE)));

/**
 * `hero`, in `box`, read by a finger, a pointer or keys: with every day in view (`whole`) there is nowhere to pan, so a
 * finger's sideways drag reads the days at once; zoomed in it pans, and a finger held still reads (the engine's own). Its
 * grip, `label`led, reads always, by finger, pointer or arrow keys. At rest the day read is the last in view: today,
 * unless the reader has moved off it; without a grip, none is marked and it is today. `told` hears each day read. Returns the margin the chart's words keep at its left.
 * @param {ReturnType<typeof import("../assets/lines/chart.js").heroChart>} hero @param {HTMLElement} box
 * @param {{ last: number, whole: () => boolean, told: (day: number) => void, label?: string }} on
 */
export function readable(hero, box, { last, whole, told, label }) {
  const { chart, pane } = hero, { time } = chart, thumb = grip(label ?? "");
  let day = last, inset = margin(box);
  (time.reserve = (/** @type {number} */ w) => END - rightBlank(w)), (time.share = 1);
  chart.onLayout(() => { inset = margin(box); });
  /** Where the grip stands: under the day read, whole on the chart. */
  const under = () => { const half = thumb.offsetWidth / 2 + RING; return Math.min(Math.max(Math.min(Math.max(time.x(day), 0), time.width), half), box.clientWidth - half); };
  // (Blank tags over the margin and the grip: the axis keeps its years clear of both.)
  pane.add(new Custom({ draw: () => {}, timeTags: (add) => {
    const clear = (/** @type {number} */ l, /** @type {number} */ r) => add((l + r) / 2, blank(r - l), "transparent", "transparent"), half = thumb.offsetWidth / 2 + RING;
    if (inset) clear(0, inset);
    if (label) clear(under() - half, Math.min(under() + half, time.width));
  } }));
  // (The day is the grip's to say.)
  chart.crosshair.setFormat(() => "");
  const place = () => { if (label) thumb.style.transform = `translateX(${Math.round(under() - thumb.offsetWidth / 2)}px)`; };
  const say = (/** @type {number} */ next) => {
    day = next;
    const text = day === last ? "Today" : dated(day);
    if (thumb.firstChild) thumb.firstChild.textContent = text;
    thumb.setAttribute("aria-valuenow", String(day)), thumb.setAttribute("aria-valuetext", text);
    place(), told(day);
  };
  /** No finger on it; and the day the crosshair is held on then. */
  let resting = true, held = NaN;
  const settle = () => { const d = Math.max(FROM, Math.min(last, time.lastVisible)); if (resting && d !== held) chart.holdCrosshair((held = d)); place(); };
  const rest = () => (label ? ((resting = true), chart.holdCrosshair((held = NaN)), settle()) : chart.setCrosshair(NaN, NaN, true));
  /** Reads the day at `x` on the chart, the nearest in view. */
  const at = (/** @type {number} */ x) => chart.setCrosshair(time.index(Math.min(Math.max(x, 0, time.x(time.firstVisible)), time.width, time.x(Math.min(last, time.lastVisible)))), NaN, true);
  chart.onCrosshair((/** @type {number} */ index, /** @type {any} */ _pane, /** @type {number} */ _y, /** @type {boolean} */ input) => { resting = !input || index !== index; const next = index === index ? Math.max(FROM, Math.min(last, Math.round(index))) : last; if (next !== day) say(next); });
  if (label) {
    box.append(thumb), (chart.timeHeight = Math.max(34, thumb.offsetHeight + 4));
    thumb.setAttribute("aria-valuemin", String(FROM)), thumb.setAttribute("aria-valuemax", String(last));
    chart.onRange(settle), chart.onLayout(place), settle();
  } else chart.timeHeight = 34;

  // (The drag that reads, taken before the engine hears of it; a second finger gives the pinch back to the engine.)
  let finger = /** @type {{ id: number, x: number, y: number, ours: boolean } | null} */ (null);
  const drop = () => { if (finger?.ours) rest(); finger = null; };
  box.addEventListener("pointerdown", (e) => {
    if (thumb.contains(/** @type {Node} */ (e.target))) return;
    if (finger || e.pointerType === "mouse") return drop();
    finger = { id: e.pointerId, x: e.clientX, y: e.clientY, ours: false };
  }, true);
  box.addEventListener("pointermove", (e) => {
    if (finger?.id !== e.pointerId) return;
    if (!finger.ours) {
      const dx = e.clientX - finger.x, dy = e.clientY - finger.y;
      if (Math.hypot(dx, dy) < SLOP) return;
      // (The engine's own hold has it, the page is scrolling, or there are days to pan to.)
      if (!chart.holding || !sideways(dx, dy) || !whole()) return void (finger = null);
      clearTimeout(chart.holding), (chart.holding = 0), (finger.ours = true);
    }
    e.stopImmediatePropagation(), at(e.clientX - box.getBoundingClientRect().left);
  }, true);
  for (const type of ["pointerup", "pointercancel"]) box.addEventListener(type, (e) => { if (finger?.id === /** @type {PointerEvent} */ (e).pointerId) drop(); }, true);

  let from = 0;
  thumb.addEventListener("pointerdown", (e) => { if (e.button) return; thumb.setPointerCapture(e.pointerId), (from = e.clientX - Math.min(Math.max(time.x(day), 0), time.width)); });
  thumb.addEventListener("pointermove", (e) => { if (thumb.hasPointerCapture(e.pointerId)) at(e.clientX - from); });
  for (const type of ["lostpointercapture", "blur"]) thumb.addEventListener(type, rest);
  thumb.addEventListener("keydown", (e) => {
    const by = { ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1, PageDown: -30, PageUp: 30, Home: -Infinity, End: Infinity }[e.key];
    if (e.key === "Escape") return rest();
    if (!by) return;
    e.preventDefault(), chart.setCrosshair(Math.max(FROM, time.firstVisible, Math.min(last, time.lastVisible, day + by * (e.shiftKey ? 30 : 1))), NaN, true);
  });
  say(last);
  return () => inset;
}

/** The least room between two tags' middles, and between a tag and a level's words, in pixels. */
const TAG = 18, AIR = 5;
/**
 * A chart's tags at its right edge, all of the day read: `rows` gives each its value, its words and its colour. Two that
 * would touch stand one under the other, one off the scale at the edge it is past, and a level's words a tag comes near go.
 * @param {() => { v: number, words: string, colour: string }[]} rows
 */
export const dayTags = (rows) => new Custom({
  draw: () => {},
  axisTags: (_side, add, scale) => {
    const h = scale.height, tags = rows().filter(({ v }) => v > 0).map(({ v, words, colour }) => { const y = scale.y(v), past = y < 0 ? "↑ " : y > h ? "↓ " : ""; return { y: Math.min(Math.max(y, TAG / 2), h - TAG / 2), words: past + words, colour }; }).sort((a, b) => a.y - b.y);
    tags.forEach((t, k) => { if (k) t.y = Math.max(t.y, tags[k - 1].y + TAG); });
    tags.toReversed().forEach((t, k, up) => { t.y = Math.min(t.y, k ? up[k - 1].y - TAG : h - TAG / 2); });
    for (const { y, words, colour } of tags) { add(y, words, colour); for (const by of [-AIR, AIR]) add(y + by, "", "transparent", "transparent"); }
  },
});
/** A gap as its tag says it: signed, and from 100% to the whole, so no day's is wider than another's. */
export const gapTag = (/** @type {number} */ ratio) => { const { figure, side } = apart(ratio); return side === "the line" ? figure : `${ratio < 1 ? "−" : "+"}${ratio >= 2 ? `${Math.round((ratio - 1) * 100)}%` : figure}`; };
