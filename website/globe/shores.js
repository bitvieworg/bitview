// @ts-check
// The countries, month by month, on two shores: time runs down, China comes in from the left and America from the right, each
// as wide as its pools' share, so the picture's width is all the blocks and what lies between is everybody else's. (As islands
// in it, the other countries were taken for a part of America, 12-23.) Each has its one colour, as everywhere on the page: in
// sand and sea America's was taken for the others', 12-24. A knob goes down the right edge, and the month's name down the left,
// so that neither hides a coast.
import { lacquerOf } from "./colours.js";
import { FIRST, shareOf } from "./data.js";
import { grown } from "./inks.js";
import { sized } from "./relief.js";
import { COUNTRIES } from "/assets/pools/places.js";
import { OTHERS, REST, brief as shortly, percent } from "./words.js";

/** @typedef {import("./data.js").Years} Years */
/** @typedef {import("./data.js").Frame} Frame */

/** The first year drawn: hardly a block before it carries the name of a pool with a known beginning. */
const FROM = 2012, START = (FROM - FIRST) * 12;
/** The room over the first month, and the past week's strip under the last (px). */
const TOP = 46, WEEK = 84;
/** The lines on the lands, and the words. */
const PAPER = "#fff6dc", INK = "#14201f";
/** How far over the line, and under the middle of its figures, another word gives way to them (px). */
const OVER = 22, UNDER = 26;
const { CN, US } = COUNTRIES;
const monthly = new Intl.DateTimeFormat("en-US", { month: "long", year: "numeric", timeZone: "UTC" });
/** A lead shorter than this has its dates written on it (months): it's too thin to be read off the years. */
const BRIEF = 24;
const monthName = (/** @type {number} */ m) => monthly.format(Date.UTC(FIRST, m));

/** "January to May 2026", or "Jan to May 2026". */
const span = (/** @type {number} */ from, /** @type {number} */ to, form = monthly) => {
  const [first, end] = [from, to].map((m) => form.format(Date.UTC(FIRST, m)));
  return from === to ? end : `${first.replace(` ${end.split(" ")[1]}`, "")} to ${end}`;
};
const short = new Intl.DateTimeFormat("en-US", { month: "short", year: "numeric", timeZone: "UTC" });

/** Who leads, in words that hold whoever does. @returns {{ title: string, line: string }} */
export function lead(/** @type {Years} */ { countries }, /** @type {Frame} */ week) {
  const now = [shareOf(week, CN), shareOf(week, US)], level = percent(now[0]) === percent(now[1]);
  const from = countries[CN].findIndex((share, m) => share !== countries[US][m]);
  const ahead = countries[CN].flatMap((share, m) => (m < from ? [] : [Math.sign(share - countries[US][m])])), wins = ahead.filter((won) => won > 0).length;
  const china = level ? wins * 2 >= ahead.length : now[0] > now[1], [first, second] = china ? ["China’s", "America’s"] : ["America’s", "China’s"], month = (/** @type {number} */ m) => monthName(from + m);
  // Since when the first of them leads: always, but for one stretch of months, or since the last month it didn't. Months in which both were level are nobody's.
  const lost = ahead.flatMap((/** @type {number} */ won, m) => (won === (china ? 1 : -1) ? [] : [m])), start = lost[0], end = lost[lost.length - 1], last = ahead.length - 1;
  const since = level || end === last ? ahead[last] ? `${ahead[last] > 0 ? "China’s" : "America’s"} pools still led in ${month(last)}.` : `They were level in ${month(last)}.` : !lost.length ? `${first} pools have led since their first block, in ${month(0)}.` : end - start === lost.length - 1 && start ? `${first} pools have led since their first block, in ${month(0)}, except ${start === end ? `in ${month(end)}` : `from ${span(from + start, from + end)}`}.` : `${first} pools have led since ${month(end + 1)}.`;
  return { title: level ? `${first} pools and ${second} are level` : `${first} pools lead ${second}`, line: `China comes in from the left and America from the right, each as wide as the share of blocks its pools find. All others are between them. ${since}` };
}

/** @param {HTMLElement} box @param {Years} years @param {() => Frame} week */
export function drawShores(box, { countries }, week) {
  const canvas = /** @type {HTMLCanvasElement} */ (box.querySelector("canvas")), names = /** @type {HTMLElement} */ (box.querySelector(".names")), knob = /** @type {HTMLElement} */ (box.querySelector("b"));
  const last = countries[CN].length - START;
  let at = last, tall = 0;
  const down = (/** @type {number} */ i) => TOP + (i / last) * (tall - TOP - WEEK);
  function draw() {
    const { pen, width, height } = sized(canvas), now = week();
    if (!width) return;
    tall = height;
    const row = (/** @type {string} */ name) => [...countries[name].slice(START), shareOf(now, name)], [china, america] = [row(CN), row(US)];
    /** The stretches in which one of them is ahead, in turn; a month in which both are level goes on with the one before. */
    const leads = china.reduce((/** @type {{ leader: string, from: number, to: number }[]} */ all, share, i) => {
      const before = all.at(-1), leader = share > america[i] ? CN : share < america[i] ? US : (before?.leader ?? "");
      if (leader === before?.leader) before.to = i;
      else all.push({ leader, from: i, to: i });
      return all;
    }, []);
    // ── The lands, down to the past week, which goes on to the foot of the picture ──
    /** From one side of the picture to a coast. */
    const land = (/** @type {number} */ side, /** @type {number[]} */ coast) => {
      const path = new Path2D();
      path.moveTo(side, -40);
      path.lineTo(coast[0], -40);
      coast.forEach((x, i) => path.lineTo(x, down(i)));
      path.lineTo(coast[last], height + 40);
      path.lineTo(side, height + 40);
      path.closePath();
      return path;
    };
    const west = -40, east = width + 40;
    pen.fillStyle = lacquerOf(OTHERS)[1];
    pen.fillRect(0, 0, width, height);
    /** The brief leads that are over. */
    const brief = leads.filter(({ leader, from, to }) => leader && to < last && to - from < BRIEF - 1);
    for (const [name, path] of /** @type {const} */ ([[CN, land(west, china.map((share) => (share ? share * width : west)))], [US, land(east, america.map((share) => (share ? (1 - share) * width : east)))]])) {
      Object.assign(pen, { fillStyle: lacquerOf(name)[1], strokeStyle: PAPER, lineWidth: 1.5, lineJoin: "round" });
      pen.fill(path);
      // (A brief lead is a light band from the leader's edge to its coast, under its dates: as a tick at the edge no reader found it, 12-24.)
      pen.save();
      pen.clip(path);
      Object.assign(pen, { fillStyle: PAPER, globalAlpha: 0.75 });
      for (const { leader, from, to } of brief) if (leader === name) pen.fillRect(0, down(from - 0.5), width, down(to + 0.5) - down(from - 0.5));
      pen.restore();
      pen.stroke(path);
    }
    // ── The middle, marked each year, and the line at the month being read ──
    const middle = width / 2, y = down(at), under = Math.min(y + 53, height - 22);
    Object.assign(pen, { strokeStyle: INK, fillStyle: INK, lineWidth: 1.5 });
    pen.setLineDash([2, 5]);
    pen.beginPath();
    pen.moveTo(middle, TOP - 12);
    pen.lineTo(middle, down(last));
    pen.stroke();
    pen.setLineDash([]);
    for (let i = 0; i < last; i += 12) pen.fillRect(middle - 5, down(i) - 0.75, 10, 1.5);
    pen.fillStyle = PAPER;
    pen.fillRect(0, y - 0.75, width, 1.5);
    knob.style.translate = `${width - 30}px ${y}px`;
    // ── Words ──
    const wordAt = (/** @type {string} */ kind, /** @type {string} */ text, /** @type {number} */ top, side = "") => `<p class="${kind}" style="top:${top}px;${side}">${text}</p>`;
    /** A word that gives way to the line's own. */
    const word = (/** @type {string} */ kind, /** @type {string} */ text, /** @type {number} */ top, side = "") => wordAt(kind, text, top, `${side};${top < y - OVER || top > under + UNDER ? "" : "opacity:0"}`);
    /** A name stands where its country's land is widest, clear of the past week's figures and of a brief lead's dates. */
    const named = (/** @type {number[]} */ shares, /** @type {string} */ whose) => {
      const free = shares.map((share, i) => ({ share, top: down(i) })).filter(({ top }) => top < down(last) - 3 * OVER && !brief.some(({ leader, from, to }) => leader === whose && top > down(from) - 58 && top < down(to) + 14));
      return free.reduce((best, one) => (one.share > best.share ? one : best)).top;
    };
    const marks = china.map((_, i) => i).filter((i) => i % 36 === 0 && i < last - 18).map((i) => word("mark", String(FROM + i / 12), down(i), `left:${middle + 11}px`));
    const [own, theirs] = [china, america].map((shares) => Math.round(shares[at] * 100)), figures = [own, theirs, 100 - own - theirs].map((n) => `${n}%`);
    /** Whether America's land is too narrow for its whole name; and how near the others' figure may come to those at its sides (px, each a figure's width and its room). */
    const narrow = america[at] * width < 110 * grown, clear = [china[at] < 0.005 ? 44 : 106 * grown, america[at] < 0.005 ? 44 : narrow ? 112 * grown : 150 * grown];
    /** A share with its country's name over it. */
    const figure = (/** @type {string} */ kind, /** @type {string} */ name, /** @type {string} */ share, side = "") => wordAt(`figure ${kind}`, `<small>${name}</small>${share}`, under - 10, side);
    names.innerHTML = [
      word("half", "Half of all blocks", 18, `left:${middle}px`),
      word("land", CN, named(china, CN)), word("land right", US, named(america, US)), word("land sea", OTHERS, down(9), `left:${Math.min(width * 0.79, width - 84 * grown)}px`),
      ...marks,
      ...brief.map(({ leader, from, to }) => word(`mark${leader === US ? " right" : ""}`, `${shortly(leader)} led<br>${span(START + from, START + to, short)}`, down(from - 0.5) - 3 - 17 * grown)),
      wordAt("month", at === last ? "The past week" : monthName(START + at), y),
      china[at] < 0.005 ? "" : figure("", CN, figures[0]),
      america[at] < 0.005 ? "" : figure("right", narrow ? shortly(US) : US, figures[1]),
      figure("sea", REST, figures[2], `left:${Math.min(width - clear[1], Math.max(clear[0], ((1 + china[at] - america[at]) / 2) * width))}px`),
    ].join("");
    box.ariaValueNow = String(at);
    box.ariaValueText = `${at === last ? "The past week" : monthName(START + at)}: ${CN} ${figures[0]}, ${US} ${figures[1]}, ${OTHERS.toLowerCase()} ${figures[2]}`;
  }
  box.ariaValueMin = "0";
  box.ariaValueMax = String(last);
  const to = (/** @type {number} */ i) => {
    const next = Math.min(last, Math.max(0, Math.round(i)));
    if (next !== at) (at = next), draw();
  };
  // A press anywhere brings the line there; the knob is dragged, so that a finger elsewhere scrolls the page.
  const monthAt = (/** @type {number} */ clientY) => ((clientY - canvas.getBoundingClientRect().top - TOP) / (tall - TOP - WEEK)) * last;
  let off = 0;
  box.addEventListener("click", ({ target, clientY }) => target !== knob && to(monthAt(clientY)));
  knob.addEventListener("pointerdown", (event) => {
    if (!event.isPrimary) return;
    off = at - monthAt(event.clientY);
    knob.setPointerCapture(event.pointerId);
  });
  knob.addEventListener("pointermove", (event) => event.isPrimary && knob.hasPointerCapture(event.pointerId) && to(monthAt(event.clientY) + off));
  box.addEventListener("keydown", (event) => {
    const step = { ArrowLeft: at - 1, ArrowUp: at - 1, ArrowRight: at + 1, ArrowDown: at + 1, PageUp: at - 12, PageDown: at + 12, Home: 0, End: last }[event.key];
    if (step === undefined) return;
    event.preventDefault();
    to(step);
  });
  new ResizeObserver(draw).observe(box);
  return draw;
}
