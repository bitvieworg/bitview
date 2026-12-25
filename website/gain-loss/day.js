// @ts-check
// The day shown, taken apart: how much of what moved had lost, and the bitcoin that didn't move.
import { parts } from "/gain-loss/data.js";
import { terraces } from "/gain-loss/marks.js";
import { SIDES, date, dollars, each, span } from "/gain-loss/words.js";
/** @typedef {import("/gain-loss/data.js").Day} Day */

const SENT = 100;
/** @typedef {{ said: HTMLElement, picture: HTMLElement, rest: HTMLElement }} Place  a section: the words above its picture, the picture, the words below */
/** @param {(name: string) => Place} place @param {() => Day} shown @param {() => number} across */
export function theDay(place, shown, across) {
  /** The day that stands there. */ let drawn = /** @type {Day | null} */ (null);
  /** A day's parts, read once: on a step Back they stand at once, so that the page is as high as the reader left it. @type {WeakMap<Day, ReturnType<typeof parts>>} */ const known = new WeakMap();
  const read = (/** @type {Day} */ day) => { const of = known.get(day) ?? parts(day); known.set(day, of); return of; };

  /** @param {boolean} [again] the day that stands there too: its words or its width changed */
  return async function draw(again) {
    const day = shown();
    if (day === drawn && !again) return;
    /** @type {Awaited<ReturnType<typeof parts>>} */ let of;
    try { of = await read(day); } catch (e) {
      known.delete(day);
      /** The last 24 hours of a block ago stay, until the next one. */ if (day !== shown() || (day.block && drawn?.block)) return;
      for (const name of ["hundred", "unsent"]) { const { said, picture, rest } = place(name); said.textContent = "This part can’t be read right now."; picture.innerHTML = rest.innerHTML = ""; }
      drawn = null; throw e;
    }
    if (day !== shown()) return;
    drawn = day;

    const lost = Math.round((of.sent.loss / (of.sent.gain + of.sent.loss)) * SENT), one = (/** @type {"gain" | "loss"} */ s) => each(day[s] / of.sent[s]), only = (/** @type {"gain" | "loss"} */ s) => one(s).replace("$", "only $");
    place("hundred").said.innerHTML = `${day.block ? `In the ${span(day)}` : `On ${date(day.time)}`}, ${Math.round(of.sent.gain + of.sent.loss).toLocaleString("en-US")} bitcoin moved, change included. <b>${of.sent.loss && !lost ? "Fewer than 1" : lost} of every ${SENT}</b> had lost value since they last moved.`;
    /** The fewer can come to more: that is worth its own words. */ const few = day.loss > day.gain && lost < SENT / 2 ? "loss" : day.gain > day.loss && lost > SENT / 2 ? "gain" : "";
    place("hundred").rest.textContent = !of.sent.loss || !of.sent.gain ? `On average each was ${of.sent.loss ? `down ${one("loss")}` : `up ${one("gain")}`}.`
      : few === "loss" ? `Fewer had lost, but each lost more: they were down ${one("loss")} on average, the others up ${only("gain")}.`
      : few === "gain" ? `Fewer had gained, but each gained more: they were up ${one("gain")} on average, the others down ${only("loss")}.`
      : `Those that had lost were down ${one("loss")} each on average, the others up ${one("gain")}.`;
    place("hundred").picture.innerHTML = dots(SENT - lost, lost);

    const still = { ...of.still, worth: day.worth };
    place("unsent").said.textContent = `Most bitcoin stays where it is. If all of it ${day.block ? "moved now, this much would be" : "had moved that day, this much would have been"} gained and lost.`;
    place("unsent").picture.innerHTML = terraces([{ amounts: still, name: "", more: `<span class="under">${SIDES.map((s) => `<b class="${s}">${dollars(still[s])}<br />${s}</b>`).join("")}</span>` }], { width: across(), cols: [1], high: Math.min(260, across() * 0.4) }).html;
  };
}

/** A hundred dots in rows of twenty: those that hadn't lost over the line, those that had under it. @param {number} over @param {number} under */
function dots(over, under) {
  const ROW = 20, STEP = 18, rows = (/** @type {number} */ n) => Math.ceil(n / ROW), of = (/** @type {number} */ n, /** @type {string} */ side, /** @type {number} */ way) =>
    Array.from({ length: n }, (_, i) => `<circle class="${side}" cx="${(i % ROW) * STEP + STEP / 2}" cy="${way * (Math.floor(i / ROW) * STEP + STEP / 2 + 2)}" r="7.2"/>`).join("");
  const up = rows(over) * STEP + 4, down = rows(under) * STEP + 4;
  return `<div class="land"><svg class="dots" viewBox="0 ${-up} ${ROW * STEP} ${up + down}" role="img" aria-label="${over} on the ground, ${under} in it"><rect class="far" x="-3000" width="6400" height="${down + 1}"/>${of(over, "gain", -1)}${of(under, "loss", 1)}</svg></div>`;
}
