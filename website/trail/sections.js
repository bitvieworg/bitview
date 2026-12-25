// @ts-check
// Under the land: how one hill was made, the land at each high and low, and the biggest hills. Always of all bitcoin, in
// bitcoin, whatever the menus say.
import { PLAIN } from "./choices.js";
import { coins, prices } from "./data.js";
import { inks, landColor } from "./inks.js";
import { FIRST, now, priceOn, rise, weeks } from "./land.js";
import { agesOn, lifeOf, placesOf } from "./places.js";
import { STEP, capital, dayOf, fromPrice, longDate, monthYear, percent, rangeInFull, short, sum, whole, yearOf } from "./words.js";

/** @typedef {import("./data.js").Coins} Coins */
/** @typedef {import("./places.js").Place} Place */
/** @typedef {import("./places.js").Stand} Stand */
/** @typedef {{ day: number, held: number }[]} Life */
const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));

/** A canvas at the screen's own pixels, its pen in CSS px. */
function sharp(/** @type {HTMLCanvasElement} */ canvas) {
  const ratio = Math.min(3, devicePixelRatio || 1), { clientWidth: width, clientHeight: height } = canvas, pen = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  canvas.width = width * ratio;
  canvas.height = height * ratio;
  pen.scale(ratio, ratio);
  return { pen, width, height };
}
/** An amount through the years in the land's colours, true to scale: a bar a week. */
function drawLife(/** @type {HTMLCanvasElement} */ canvas, /** @type {Life} */ life, foot = 0, head = 0) {
  const { pen, width, height } = sharp(canvas), start = life[0].day, days = Math.max(1, life[life.length - 1].day - start), most = Math.max(...life.map(({ held }) => held)) || 1, floor = height - foot;
  const x = (/** @type {number} */ day) => ((day - start) / days) * width, up = (/** @type {number} */ held) => (held / most) * (floor - head);
  life.forEach(({ day, held }, i) => {
    pen.fillStyle = landColor(rise(held / most));
    pen.fillRect(x(day), floor - up(held), (i + 1 < life.length ? x(life[i + 1].day) : width) - x(day) + 0.5, up(held));
  });
  pen.strokeStyle = inks.foreground;
  pen.lineWidth = 1.25;
  pen.beginPath();
  life.forEach(({ day, held }, i) => {
    if (i) pen.lineTo(x(day), floor - up(life[i - 1].held));
    pen.lineTo(x(day), floor - up(held));
  });
  pen.stroke();
  return { pen, width, height, x, up, floor, most };
}

// ── How a hill is made ──

/** The highest step of the hill last chosen; until one is, the tallest away from the price that has grown since 2018 is shown. */
let made = 0;
export const showMade = (/** @type {Place} */ { at }) => void (made = at || made);
/** The week a hill grew the most in, if it ever did. */
function growthIn(/** @type {Life} */ life) {
  const grown = life.slice(1).map(({ day, held }, i) => ({ day, held, by: held - life[i].held })), most = grown.reduce((best, week) => (week.by > best.by ? week : best), { day: 0, held: 0, by: 0 });
  return most.by > 0 ? most : undefined;
}
function drawMade(/** @type {Stand} */ stand, /** @type {Place[]} */ hills) {
  const { day, row } = stand, price = priceOn(row.now), tallest = hills.toSorted((a, b) => row.now.supply[b.at] - row.now.supply[a.at]), away = tallest.filter(({ lo, hi }) => lo * STEP > price * 1.1 || hi * STEP < price * 0.9);
  const hill = hills.find(({ lo, hi }) => lo <= made && made < hi) ?? [...away, ...tallest].find(({ lo, hi }) => growthIn(lifeOf(lo, hi, stand))) ?? tallest[0];
  if (!hill || !prices) return;
  // (From a month before it first held a hundredth of its most: before that there is nothing to see.)
  const { lo, hi } = hill, { low, high } = prices, all = lifeOf(lo, hi, stand), peak = Math.max(...all.map(({ held }) => held)), life = all.slice(Math.max(0, all.findIndex(({ held }) => held > peak / 100) - 4)), start = life[0].day, grew = growthIn(life);
  const canvas = /** @type {HTMLCanvasElement} */ ($("life")), { pen, width, height, x, up, floor, most } = drawLife(canvas, life, 30, 46);
  pen.fillStyle = inks.price;
  for (let at = start; at <= day; at++) if (low[at] < hi * STEP && high[at] >= lo * STEP) pen.fillRect(x(at), floor + 2, Math.max(1, width / Math.max(1, day - start)), 5);
  const write = (/** @type {string} */ text, /** @type {number} */ px, /** @type {number} */ py, /** @type {string} */ font, color = inks.muted) => {
    pen.font = `${font} Inter, sans-serif`;
    pen.fillStyle = color;
    pen.fillText(text, px, py);
  };
  write(`${short(most)} BTC at most`, 0, 14, "500 14px");
  if (grew) {
    const at = x(grew.day), left = at > width * 0.6;
    pen.beginPath();
    pen.moveTo(at, 24);
    pen.lineTo(at, floor - up(grew.held));
    pen.stroke();
    pen.textAlign = left ? "right" : "left";
    write(`+${short(grew.by)} BTC in a week`, at + (left ? -7 : 7), 36, "700 15px", inks.foreground);
    pen.textAlign = "left";
  }
  write(monthYear(start), 0, height - 4, "500 13px");
  const years = yearOf(day) - yearOf(start), every = years * 60 > width ? 2 : 1;
  for (let year = yearOf(start) + 1; year <= yearOf(day); year += every) {
    const at = x(dayOf(`${year}-01-01`));
    if (at > 76 && at < width - 32) write(String(year), at, height - 4, "500 13px");
  }
  canvas.setAttribute("aria-label", `Bitcoin standing at ${rangeInFull(lo, hi)}, week by week since ${monthYear(start)}`);
  $("life-text").textContent = `${capital(rangeInFull(lo, hi))}, week by week. ${grew ? "It only grows while the price is there, on the days marked in red; the rest of the time it wears away as coins move on." : "It stood there before 2018, where this page begins, and has only worn away since, as coins moved on."} ${whole(hill.held)} BTC stood there on ${longDate(day)}.`;
}

// ── The biggest hills ──

/**
 * Writes a list, a row copied from its template for each: its words in order, and what a press does. The rows stay from one
 * writing to the next, so a press keeps its button and its focus. @returns {HTMLCanvasElement[]} the canvas of each
 */
function list(/** @type {"hill" | "turn"} */ id, /** @type {{ words: (string | undefined)[], press: () => void }[]} */ entries) {
  const rows = $(`${id}s`).children;
  while (rows.length > entries.length) rows[rows.length - 1].remove();
  while (rows.length < entries.length) $(`${id}s`).append(/** @type {HTMLTemplateElement} */ ($(id)).content.cloneNode(true));
  return entries.map(({ words, press }, i) => {
    /** @type {NodeListOf<HTMLElement>} */ (rows[i].querySelectorAll("b, span, i")).forEach((element, k) => ((element.textContent = words[k] ?? ""), (element.hidden = words[k] === undefined)));
    /** @type {HTMLButtonElement} */ (rows[i].querySelector("button")).onclick = press;
    return /** @type {HTMLCanvasElement} */ (rows[i].querySelector("canvas"));
  });
}
/** The hills listed, the largest first. @type {Place[]} */
let largest = [];
function listHills(/** @type {Stand} */ stand, /** @type {(place: Place) => void} */ choose) {
  const { row, day } = stand, price = priceOn(row.now);
  $("hills-under").textContent = `All ${short(sum(row.now.supply))} BTC on ${longDate(day)}, the largest places first. Each is named for when most of its bitcoin last moved, and drawn from 2018 to that day.`;
  const canvases = list("hill", largest.map((place) => ({ words: [place.name || "…", `${whole(place.held)} BTC`, capital(rangeInFull(place.lo, place.hi)), place.hi > 1 ? fromPrice(place.lo, place.hi, price) : undefined], press: () => choose(place) })));
  canvases.forEach((canvas, i) => drawLife(canvas, lifeOf(largest[i].lo, largest[i].hi, stand)));
}

/** Marks the hill asked of the land in the list. */
export const markHill = (/** @type {{ lo: number, hi: number } | undefined} */ asked) => $("hills").querySelectorAll("button").forEach((button, i) => (button.ariaPressed = String(largest[i].lo === asked?.lo && largest[i].hi === asked.hi)));

// ── Each high and low ──

/** The days the price turned since 2018, each a doubling or a halving from the one before, and the last day. @returns {[day: number, kind: string][]} */
export function turnsOf(/** @type {number[]} */ close) {
  /** @type {[number, string][]} */
  const turns = [];
  let low = dayOf("2017-01-01"), high = low, going = 0;
  for (let day = low; day < close.length; day++) {
    if (close[day] > close[high]) high = day;
    if (close[day] < close[low]) low = day;
    if (going >= 0 && close[day] < close[high] / 2) {
      turns.push([high, "High"]);
      going = -1;
      low = day;
    } else if (going <= 0 && close[day] > close[low] * 2) {
      turns.push([low, "Low"]);
      going = 1;
      high = day;
    }
  }
  return [...turns.filter(([day]) => day >= FIRST && day < now.day), [now.day, "Today"]];
}
/** Lists them, all to one scale. */
function listTurns(/** @type {{ kind: string, its: Coins }[]} */ all, /** @type {(day: number) => void} */ go) {
  const wide = Math.max(...all.map(({ its: { supply } }) => supply.length)), most = Math.max(...all.map(({ its: { supply } }) => Math.max(...supply.subarray(1))));
  // (Today's price moves on: the page's head has it.)
  const canvases = list("turn", all.map(({ kind, its: { day, close, inProfit, inLoss } }) => ({ words: [longDate(day), day === now.day ? kind : `${kind}, $${whole(close)}`, inProfit && inLoss && `${percent(inProfit.supply / (inProfit.supply + inLoss.supply))} in profit`], press: () => go(day) })));
  all.forEach(({ its }, i) => {
    const { supply } = its;
    const { pen, width, height } = sharp(canvases[i]), step = width / wide, own = Math.max(...supply.subarray(1));
    for (let k = 1; k < supply.length; k++) {
      const up = rise(supply[k] / most) * height;
      pen.fillStyle = landColor(rise(supply[k] / own));
      pen.fillRect(k * step, height - up, step + 0.4, up);
    }
    pen.fillStyle = inks.foreground;
    pen.fillRect(0, height - 1, width, 1);
    pen.fillStyle = inks.price;
    pen.fillRect((priceOn(its) / STEP) * step - 1, 0, 2, height);
  });
}

// ── All three ──

let drawnFor = "";
/** Draws them for a day, again where what they show has changed. @returns {boolean} whether they stand: once every day they need is here */
export function drawSections(/** @type {number} */ day, /** @type {{ choose: (place: Place) => void, go: (day: number) => void }} */ { choose, go }) {
  const its = coins("all", "none", day);
  if (!its || !prices) return false;
  const key = [day, its.close, agesOn(PLAIN, day), made, innerWidth, inks.line, now.day, coins("all", "none", now.day)?.close].join();
  if (key === drawnFor) return true;
  const past = weeks().filter((week) => week < day).map((week) => ({ day: week, now: coins("all", "none", week) })), turns = turnsOf(prices.close).map(([turn, kind]) => ({ kind, its: coins("all", "none", turn) }));
  if (!past.every(({ now }) => now) || !turns.every(({ its }) => its)) return false;
  drawnFor = key;
  const stand = /** @type {Stand} */ ({ choice: PLAIN, day, complete: true, row: { day, now: its }, past });
  const hills = placesOf(stand);
  largest = hills.slice(0, 9);
  drawMade(stand, hills.filter(({ at }) => at > 0));
  listHills(stand, choose);
  listTurns(/** @type {{ kind: string, its: Coins }[]} */ (turns), go);
  return true;
}
