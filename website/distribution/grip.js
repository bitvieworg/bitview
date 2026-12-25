// @ts-check
// Under every picture: the day it shows, one day either way, any day, and the way back to today.
import { dated } from "/modules/bitview-charts/dates.js";
import { START, DAY, FIRST } from "./data.js";

/** @param {HTMLElement} el the picture @param {import("./days.js").Days} days */
export function grip(el, days) {
  const $ = (/** @type {string} */ q) => /** @type {any} */ (el.querySelector(q)), box = $(".grip"), today = $(".today"), date = /** @type {HTMLInputElement} */ ($(".date input")), text = $(".date span"), [back, on] = box.querySelectorAll("button"), { last } = days;
  // An arrow is a day; held, it runs.
  for (const [button, by] of /** @type {[HTMLButtonElement, number][]} */ ([[back, -1], [on, 1]])) {
    let timer = 0, ran = false;
    const run = () => { ran = true; days.go(days.day + by, false).then(() => { if (timer) timer = setTimeout(run, 60); }); };
    button.addEventListener("pointerdown", () => { ran = false; timer = setTimeout(run, 380); });
    const stop = () => { clearTimeout(timer); timer = 0; };
    for (const end of ["pointerup", "pointercancel", "pointerleave"]) button.addEventListener(end, stop);
    button.onclick = () => { if (!ran) days.go(days.day + by, false); ran = false; };
  }
  today.onclick = () => days.go(last);
  const iso = (/** @type {number} */ day) => new Date(START + day * DAY).toISOString().slice(0, 10);
  date.min = iso(FIRST); date.max = iso(last);
  date.onclick = () => { try { date.showPicker(); } catch { /* the browser opens its own */ } };
  date.onchange = () => { if (date.value >= "2009") days.go((Date.parse(date.value) - START) / DAY); }; // (A year is typed digit by digit: on the way to 2015 it is the year 2.)
  // While a date is typed the field is left alone: written anew, it would forget the digits before.
  let typing = false;
  date.onkeydown = () => { typing = true; }; date.onblur = () => { typing = false; date.value = iso(days.day); };
  return {
    /** Lays it under the middle of the day's pieces, and says what is left free: from where to where it stands, and where Today does.
     * @param {number} middle @param {number} W @param {number} shows 0 to 1 @param {number} above how far up Today goes where it has no room beside */
    draw(middle, W, shows, above) {
      const day = days.shown, words = day === last ? "Today" : dated(START + day * DAY); if (text.textContent !== words) text.textContent = words;
      const half = box.offsetWidth / 2, mid = Math.max(half + 8, Math.min(W - half - 8, middle));
      box.style.translate = `${mid - half}px 0`; box.style.opacity = String(shows); box.inert = shows < .5; back.disabled = day <= FIRST; on.disabled = day >= last;
      if (!days.held && !days.moving && !typing) date.value = iso(day);
      today.hidden = day === last || shows < .5; const own = today.offsetWidth, right = mid + half + own + 8 < W, left = mid - half - own > 0, x = right || !left ? W - own : mid - half - own; // Right of the date, or left of it, or over the shape where letters are so large that neither has room.
      today.style.translate = `${x}px ${right || left ? 0 : above}px`;
      return { from: mid - half, to: mid + half, today: today.hidden || !(right || left) ? null : [x, x + own] };
    },
  };
}
