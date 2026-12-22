// @ts-check
// The times the price was as far from the line as today, each its own picture, all on one scale of days and of percent,
// so a longer time is a wider shape.
import { short } from "../assets/lines/chart.js";
import { dateOf, dated, FROM, NUMBERS, WHOLE } from "./study.js";
import { $, apart, dollars, drawnIn, el, make, said } from "./parts.js";

/** Runs of days this far apart or less are one time. */
const JOIN = 30;
/** The days drawn either side of a time. */
const AROUND = 45;
const MONTH = new Intl.DateTimeFormat("en-US", { month: "short", timeZone: "UTC" }), MONTH_YEAR = new Intl.DateTimeFormat("en-US", { month: "short", year: "numeric", timeZone: "UTC" });
const days = (/** @type {number} */ n) => `${WHOLE.format(n)} ${n === 1 ? "day" : "days"}`;

/** @typedef {{ a: number, b: number, days: number, deep: number }} Spell its first and last day, its days as far as today, and the furthest */
/** @returns {Spell[]} the last one is the one running: today is as far as today */
export function spellsOf(/** @type {number} */ last, /** @type {(d: number) => boolean} */ far, /** @type {Float64Array} */ ratio) {
  const spells = /** @type {Spell[]} */ ([]), off = (/** @type {number} */ d) => Math.abs(Math.log(ratio[d]));
  for (let d = FROM; d <= last; d++) {
    if (!far(d)) continue;
    const run = spells.at(-1);
    if (run && d - run.b <= JOIN) (run.b = d), run.days++, off(d) > off(run.deep) && (run.deep = d);
    else spells.push({ a: d, b: d, days: 1, deep: d });
  }
  return spells;
}

/** @param {{ spells: Spell[], last: number, close: Float64Array, line: Float64Array, ratio: Float64Array, far: (d: number) => boolean, under: boolean }} o */
export function drawSpells({ spells, last, close, line, ratio, far, under }) {
  const { figure, side: how } = apart(ratio[last]), side = under ? "below" : "above", times = spells.length - 1, total = spells.reduce((sum, s) => sum + s.days, 0), all = last - FROM + 1;
  $("before-title").textContent = `This far ${side}, ${times === 0 ? `for the first time since ${NUMBERS.from}` : times === 1 ? "once before" : times === 2 ? "twice before" : `${times} times before`}`;
  $("before-lede").textContent = `Bitcoin closed at least ${figure} ${how === "the line" ? how : `${side} the line`} on ${WHOLE.format(total)} of ${WHOLE.format(all)} days since ${NUMBERS.from}. Those days are the solid ones here.`;
  const span = Math.max(...spells.map((s) => s.b - s.a + 1)) + 2 * AROUND;
  const windows = spells.map((s) => { const a = Math.max(FROM, s.a - AROUND), b = Math.min(last, a + span); let lo = Infinity, hi = 0; for (let d = a; d <= b; d++) (lo = Math.min(lo, close[d], line[d])), (hi = Math.max(hi, close[d], line[d])); return { a, b, lo, hi }; });
  const tall = Math.max(...windows.map((w) => Math.log(w.hi / w.lo)));
  spells.forEach((s, n) => {
    const running = n === times, { a, b, lo, hi } = windows[n], long = s.b - s.a + 1, li = document.createElement("li"), box = make("div", ""), words = make("p", "");
    (box.className = "picture"), (words.className = "read");
    li.append(Object.assign(make("span", `${days(long)}${running ? " so far" : ""}`), { className: "len" }), Object.assign(make("span", running ? `Since ${dated(s.a)}` : long === 1 ? dated(s.a) : `${dated(s.a)} – ${dated(s.b)}`), { className: "when" }), box, words);
    $("spells").append(li);
    const centre = Math.log(hi * lo) / 2;
    let held = s.deep, move = () => {};
    const tell = () => (words.textContent = held === s.deep ? `Furthest ${said(ratio[s.deep])}, on ${dated(s.deep)}: ${dollars(close[s.deep])} against ${dollars(line[s.deep])}.${long === s.days ? "" : ` Solid on ${days(s.days)} of the ${WHOLE.format(long)}.`}` : `${dated(held)}: ${dollars(close[held])} against ${dollars(line[held])}, ${said(ratio[held])}.`);
    let scale = (/** @type {number} */ _x) => s.deep;
    drawnIn(box, () => {
      const W = box.clientWidth, H = box.clientHeight, top = 20, h = H - 62;
      if (!W) return;
      const X = (/** @type {number} */ d) => ((d - a) / span) * W, Y = (/** @type {number} */ v) => top + ((centre + tall / 2 - Math.log(v)) / tall) * h, svg = el("svg", { viewBox: `0 0 ${W} ${H}`, "aria-hidden": "true" });
      const along = (/** @type {Float64Array} */ v, back = false) => { let d = ""; for (let k = 0; k <= b - a; k++) { const i = back ? b - k : a + k; d += `${k || back ? "L" : "M"}${X(i).toFixed(1)} ${Y(v[i]).toFixed(1)}`; } return d; };
      const w = W / span;
      let solid = "";
      for (let d = s.a; d <= s.b; d++) if (far(d)) solid += `M${(X(d) - w / 2).toFixed(1)} ${Y(line[d]).toFixed(1)}h${(w + 0.6).toFixed(1)}V${Y(close[d]).toFixed(1)}h${(-w - 0.6).toFixed(1)}Z`;
      svg.append(el("path", { class: "s-gap", d: `${along(close)}${along(line, true)}Z` }), el("path", { class: "s-far", d: solid }), el("path", { class: "s-line", d: along(line) }), el("path", { class: "s-price", d: along(close) }));
      const start = dateOf(a), month0 = start.getUTCMonth(), year0 = start.getUTCFullYear();
      // (The days run on across the width: after today, blank, still to come.)
      svg.append(el("line", { class: "s-grid", x1: 0, x2: W, y1: H - 20, y2: H - 20 }));
      for (let k = 1, labelled = -Infinity; ; k++) {
        const t = new Date(Date.UTC(year0, month0 + k, 1)), d = a + Math.round((t.getTime() - start.getTime()) / 864e5), x = X(d);
        if (d > a + span) break;
        svg.append(el("line", { class: "s-grid", x1: x, x2: x, y1: H - 20, y2: H - 15 }));
        if (x < 34 || x > W - 34 || x - labelled < 72) continue;
        svg.append(el("text", { x, y: H - 1, "text-anchor": "middle" }, (labelled > 0 && t.getUTCMonth() ? MONTH : MONTH_YEAR).format(t)));
        labelled = x;
      }
      const rule = el("line", { class: "s-cross", y1: 4, y2: H - 20 }), dots = [el("circle", { class: "d-line", r: 5 }), el("circle", { class: "d-price", r: 5 })], names = [el("text", { "text-anchor": "middle" }), el("text", { "text-anchor": "middle" })];
      svg.append(rule, ...dots, ...names);
      (scale = (x) => Math.min(b, Math.max(a, Math.round(a + (x / W) * span))));
      move = () => {
        const x = X(held), upper = line[held] > close[held], tx = String(Math.min(W - 26, Math.max(26, x)));
        rule.setAttribute("x1", String(x)), rule.setAttribute("x2", String(x));
        [line[held], close[held]].forEach((v, k) => { dots[k].setAttribute("cx", String(x)), dots[k].setAttribute("cy", String(Y(v))), names[k].setAttribute("class", k ? "t-ink" : "t-line"), names[k].setAttribute("x", tx), names[k].setAttribute("y", String(Y(v) + (k === Number(upper) ? 20 : -11))), (names[k].textContent = short(Number(v.toPrecision(3)))); });
        rule.setAttribute("y1", String(Math.min(Y(line[held]), Y(close[held])))), rule.setAttribute("y2", String(Math.max(Y(line[held]), Y(close[held]))));
      };
      move(), box.replaceChildren(svg);
    });
    tell();
    const go = (/** @type {number} */ d) => { if (d !== held) (held = d), move(), tell(); };
    for (const type of ["pointerdown", "pointermove"]) box.addEventListener(type, (/** @type {PointerEvent} */ e) => go(scale(e.clientX - box.getBoundingClientRect().left)));
    for (const type of ["pointerup", "pointercancel", "pointerleave"]) box.addEventListener(type, () => go(s.deep));
  });
}
