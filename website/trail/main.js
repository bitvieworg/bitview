// @ts-check
// The Satoshi Trail: every bitcoin standing at the price it last moved at, day by day since 2018.
// What the reader does and what comes in, put together: data.js reads, land.js works out the land, paint.js and lettering.js
// draw it, sections.js draws what is under it.
import { failed } from "/assets/read.js";
import { asks, choice, differ, modeName, onChoice, remember, restore, togetherOf } from "./choices.js";
import { arrivals, coins, fill, needCoins, readAgain, readCoins, readPrice, readPrices } from "./data.js";
import { ageColor, onInks, rampStops } from "./inks.js";
import { FIRST, binOf, layoutOf, needs, now, place, ready, standing, weeks } from "./land.js";
import { letter, roomOf } from "./lettering.js";
import { paint } from "./paint.js";
import { amount, mostly, movedIn, needAges } from "./places.js";
import { drawSections, markHill, showMade, turnsOf } from "./sections.js";
import { STEP, capital, clamp, dayOf, fromPrice, longDate, percent, range, shortDollars, sum, whole, yearOf } from "./words.js";

/** @typedef {import("./land.js").Frame} Frame */
/** @typedef {import("./places.js").Place} Place */
const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
const say = (/** @type {Element} */ element, /** @type {string} */ text) => element.textContent !== text && (element.textContent = text);

const app = $("app"), screen = /** @type {HTMLElement} */ (app.parentElement), canvas = /** @type {HTMLCanvasElement} */ ($("land")), pen = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), slider = /** @type {HTMLInputElement} */ ($("day"));

/** What the land is drawn from: the choice and the day last read whole, or the day under the reader's hand as it `moves`. */
let shown = { choice: { ...choice }, day: 0, moves: false };
/** The day asked for: the one shown, once its coins are in. */
let goal = 0;
/** What the reader asks of the land: a step of price, a range, or a hill. @type {import("./lettering.js").Ask | undefined} */
let asked;
/** The frame last drawn. @type {Frame | undefined} */
let frame;
/** Whether what is asked for is still on its way: until it is in, all that stands is of the day and the choice before. */
const awaits = () => goal !== shown.day || differ(shown.choice, choice);

// ── Drawing ──

let drawing = 0;
const redraw = () => void (drawing ||= requestAnimationFrame(draw));
function draw() {
  drawing = 0;
  // (Something has come in since the last failure.)
  if (arrivals !== failedAt) $("trouble").hidden = true;
  const { clientWidth: width, clientHeight: height } = app, stands = now.day ? standing(shown.choice, shown.day) : undefined;
  if (!width || !height || !stands) return;
  // (As sharp as the screen, within what a phone holds.)
  const ratio = Math.min(devicePixelRatio || 1, Math.sqrt(6e6 / (width * height)));
  if (canvas.width !== Math.round(width * ratio) || canvas.height !== Math.round(height * ratio)) {
    canvas.width = Math.round(width * ratio);
    canvas.height = Math.round(height * ratio);
    pen.setTransform(ratio, 0, 0, ratio, 0, 0);
    pen.imageSmoothingEnabled = false;
  }
  frame = { ...stands, layout: layoutOf(stands, roomOf(stands)) };
  paint(pen, frame);
  app.toggleAttribute("data-open", true);
  letter(frame, asked, choose);
  writeCaption(frame);
  writeReading(frame);
  writeFigures(frame);
  writeDay();
  /** @type {any} */ (window).bitviewLaunch?.ready();
  if (shown.moves) return;
  // (Both open what they name on the land, up the page.)
  const up = () => scrollTo({ top: 0, behavior: "instant" }), stand = drawSections(shown.day, { choose: (place) => (choose(place), asked && up()), go: (day) => (go(day), up()) });
  markHill(asked?.kind === "place" ? asked : undefined);
  if (stand && frame.complete) document.documentElement.removeAttribute("data-drawing");
}
new ResizeObserver(redraw).observe(app);
document.fonts.ready.then(redraw);
onInks(() => {
  captioned = "";
  redraw();
});

/** The sentence under the land, and with a change or ages together, what its colours are. */
let captioned = "";
function writeCaption(/** @type {Pick<Frame, "day" | "choice">} */ { day, choice: { mode, data, weight, cohort, dimension, past } }) {
  // (What stands where: the day's own outline was taken for a price chart, and the price's trail for nothing at all.)
  $("where").hidden = dimension === "2d" && past === "off";
  say($("where").children[0], day === now.day ? "Today in front" : "That day in front");
  const key = [mode, data, weight, cohort].join();
  if (key === captioned) return;
  captioned = key;
  const left = "Up is what came to each price, down is what left it.", weighed = { none: "bitcoin that", wakefulness: "bitcoin in use,", mobility: "mobile bitcoin" }[weight];
  say($("say").children[0], {
    supply: [`Each hill is ${weighed} last moved at that price.`, left],
    realized_cap: ["Each hill is the dollars that bitcoin last moved for.", left],
    unrealized_pnl: ["What each hill would gain or lose if sold.", "Up, profit grew or loss shrank; down, the reverse."],
  }[data][mode === "value" ? 0 : 1]);
  const swatch = (/** @type {string} */ of, /** @type {string} */ background) => {
    const element = document.createElement("i");
    element.className = of;
    element.style.background = background;
    return element;
  };
  const parts = togetherOf({ mode, cohort }), ramp = (below = false) => swatch("ramp", `linear-gradient(90deg, ${rampStops(below)})`);
  $("key").replaceChildren(...(mode !== "value" ? ["Fell", ramp(true), ramp(), "Rose"] : !parts ? [] : parts.length === 2 ? parts.flatMap(({ name, age }) => [swatch("one", ageColor(age)), name]) : [parts[0].name, ...parts.map(({ age }) => swatch("age", ageColor(age))), parts[parts.length - 1].name]));
}

/** What is asked of the land, in words, at its head while it is. */
function writeReading(/** @type {Frame} */ { choice: its, row, price, day }) {
  const reading = $("reading"), [head, middle, when, lower] = reading.children;
  reading.hidden = !asked || row.day !== day;
  if (!asked || reading.hidden) return;
  const { lo, hi } = asked, all = row.now[its.data], held = sum(all, lo, hi);
  say(head, `${capital(range(lo, hi))}, ${fromPrice(lo, hi, price)}`);
  if (its.mode !== "value") {
    const change = held - sum(row.before?.[its.data] ?? [], lo, hi);
    say(middle, `${change < 0 ? "−" : "+"}${amount(its, Math.abs(change), true)}, ${modeName(its.mode)}`);
    say(when, "");
    return say(lower, "");
  }
  const sizes = all.map(Math.abs), total = sum(sizes) || 1, here = Math.floor(price / STEP), gains = its.data === "unrealized_pnl";
  // (Across the price a range holds both, and their sum would be neither.)
  const both = [1, -1].map((side) => shortDollars(sum(all.map((its) => Math.max(0, its * side)), lo, hi))), said = both.flatMap((its, i) => (its === "$0" ? [] : [`${its} of ${["profit", "loss"][i]}`]));
  say(middle, gains ? said.join(", ") || "$0" : `${amount(its, held, true)}, ${percent(held / total)} of all`);
  const moved = its.data === "supply" && held > 0 && frame ? movedIn(lo, hi, frame) : undefined;
  say(when, moved ? mostly(moved.name) : "");
  // (What stands lower; for profit and loss, what stands between there and the price, unless that is where it is.)
  const under = gains ? sum(sizes, Math.min(lo, here), Math.max(lo, here)) : sum(all, 0, lo);
  say(lower, lo > 0 && !(gains && lo <= here && here < hi) ? `${Math.round((under / total) * 100)}% ${gains ? "from here to the price" : "at lower prices"}` : "");
}

/** The day's figures under the land: what is in profit, the price, what is in loss, and all of it; of the week drawn, greyed, while the day moves. */
function writeFigures(/** @type {Frame} */ { choice: its, row, price, day }) {
  const figures = $("figures"), ask = asks(its), found = coins(ask.cohort, ask.weight, row.day);
  figures.toggleAttribute("data-stale", row.day !== day);
  const write = (/** @type {number} */ side, /** @type {string} */ figure, /** @type {string} */ words) => [...figures.children[side].children].forEach((element, i) => say(element, [figure, words][i]));
  write(1, `$${whole(price)}`, day === now.day ? "price now" : "price then");
  const sides = [found?.inProfit, found?.inLoss].map((side) => side?.[ask.data]), total = (sides[0] ?? 0) + (sides[1] ?? 0);
  sides.forEach((held, i) => {
    const words = ["in profit", "in loss"][i];
    if (held === undefined) write(i * 2, "–", words);
    else if (ask.data === "unrealized_pnl") write(i * 2, shortDollars(held), words);
    else write(i * 2, total ? percent(held / total) : "–", `${words}, ${ask.data === "supply" && held >= 1e6 ? `${(held / 1e6).toFixed(1)}M BTC` : amount(ask, held)}`);
  });
  const all = sum(row.now[ask.data]);
  say($("total"), ask.data === "unrealized_pnl" ? `${shortDollars(all)} net ${all < 0 ? "loss" : "profit"}` : `${amount(ask, all, true)} in all`);
}

/** The day on its slider, and the way back to the last; whatever still stands of another is greyed. */
function writeDay() {
  screen.toggleAttribute("data-awaits", awaits());
  if (+slider.max !== now.day) {
    slider.min = String(FIRST);
    slider.max = String(now.day);
    slider.disabled = false;
    $("years").replaceChildren(...Array.from({ length: yearOf(now.day) - yearOf(FIRST) + 1 }, (_, i, year = yearOf(FIRST) + i) => {
      const mark = document.createElement("span");
      if (i === 0 || year === yearOf(now.day)) mark.textContent = String(year);
      mark.style.setProperty("--at", String((dayOf(`${year}-01-01`) - FIRST) / (now.day - FIRST)));
      return mark;
    }));
  }
  if (!shown.moves) slider.value = String(goal);
  slider.setAttribute("aria-valuetext", longDate(goal));
  say($("day-label"), longDate(goal));
  $("today").hidden = goal === now.day;
}

// ── Reading ──

/** What had come in when something last failed: the message goes as soon as more does. */
let failedAt = -1;
let trying = 0;
/** Says what failed, over the land, with a way to try again; it is tried again by itself too, every few seconds. */
function trouble(/** @type {unknown} */ error) {
  console.error(error);
  const notice = $("trouble"), words = failed(error, again);
  // (The same words stay as they are: written again they would be read out again, and the button lose its focus.)
  if (notice.hidden || notice.firstChild?.textContent !== words[0].textContent) notice.replaceChildren(...words);
  notice.hidden = false;
  failedAt = arrivals;
  trying ||= setTimeout(again, 4000);
}
/** Goes on from where the reading stopped. */
function again() {
  clearTimeout(trying);
  trying = 0;
  if (!now.day) open();
  else if (shown.moves || awaits()) go(goal, heading);
  else readRest();
}
addEventListener("online", again);
document.addEventListener("visibilitychange", () => !document.hidden && !shown.moves && again());
/** Reads the last day there is: with it, everything else to read is known. */
async function open() {
  try {
    const last = await readCoins("all", choice.weight, "last");
    now.day = last.day;
    await go(opensOn === undefined ? now.day : opensOn);
  } catch (error) {
    trouble(error);
  }
}
/** Which way the days last moved, a day at a time: the next ones are read ahead. */
let heading = 0;
/** Moves the land to a day, and to the choice as it is now, once the day's coins are in: until then it stands as it was. */
async function go(/** @type {number} */ day, step = 0) {
  goal = clamp(day, FIRST, now.day);
  heading = step;
  const at = goal, its = { ...choice }, left = () => at !== goal || differ(its, choice);
  if (frame) writeDay();
  if (!ready(its, at)) {
    try {
      await Promise.all(needs(its, at).map((need) => needCoins(...need)));
    } catch (error) {
      if (!left()) trouble(error);
      return;
    }
    if (left()) return;
  }
  if (asked?.kind === "place" && at !== shown.day) asked = undefined;
  shown = { choice: its, day: at, moves: false };
  $("trouble").hidden = true;
  remember(at === now.day ? undefined : at);
  redraw();
  readRest();
}
/** Reads what the shown day still lacks: the prices, the ages shown together, the days under the land, the weeks behind it, then its hills' ages. */
function readRest() {
  const { choice: its, day } = shown, plain = (/** @type {number[]} */ days) => days.map((at) => /** @type {[string, string, number]} */ (["all", "none", at]));
  const need = (/** @type {[string, string, number][]} */ list) => void (list.some((one) => !coins(...one)) && Promise.all(list.map((one) => needCoins(...one))).then(redraw, trouble));
  readPrices().then(({ close }) => (redraw(), need(plain([day, ...turnsOf(close).map(([turn]) => turn)]))), trouble);
  need((togetherOf(its) ?? []).map(({ cohort }) => [cohort, its.weight, day]));
  // (The next days the reader is heading to, then the weeks from the day back, then those after it, which set the scale.)
  const ahead = heading ? Array.from({ length: 8 }, (_, i) => clamp(day + heading * (i + 1), FIRST, now.day)) : [], past = weeks(), behind = past.filter((week) => week < day).reverse(), after = past.filter((week) => week >= day);
  fill([...[...ahead, ...behind].flatMap((at) => needs(its, at)), ...[...after, now.day].flatMap((at) => needs(its, at).filter(([cohort]) => cohort === "all")), ...plain(behind)], cameIn, trouble);
  clearTimeout(settling);
  settling = setTimeout(() => needAges(its, day).then(redraw, trouble), heading ? 300 : 0);
}
let settling = 0;
/** While the weeks come in the land grows back through them: a few times a second, not once each. */
let growing = 0;
const cameIn = () => void (growing ||= setTimeout(() => ((growing = 0), redraw()), frame?.complete ? 0 : 300));

/** Asks again and again while the page is in sight, each time once the last ask is answered. */
function keepAsking(/** @type {() => Promise<unknown>} */ ask, /** @type {number} */ wait) {
  let timer = 0, asking = false;
  const turn = async () => {
    clearTimeout(timer);
    if (document.hidden || asking) return;
    asking = true;
    // (One that fails is asked again at its next turn.)
    await ask().catch((error) => console.warn(error));
    asking = false;
    timer = setTimeout(turn, wait);
  };
  document.addEventListener("visibilitychange", turn);
  addEventListener("online", turn);
  timer = setTimeout(turn, wait);
}
keepAsking(async () => {
  if (!now.day || shown.day !== now.day) return;
  const price = await readPrice();
  if (price > 0 && price !== now.price) (now.price = price), redraw();
}, 1000);
keepAsking(async () => {
  if (!now.day || shown.moves) return;
  const last = await readCoins("all", "none", "last"), ended = last.day === now.day ? undefined : now.day;
  await Promise.all(needs(shown.choice, last.day).filter(([cohort, weight, day]) => day === last.day && `${cohort}:${weight}` !== "all:none").map((need) => readCoins(...need)));
  if (ended === undefined) return redraw();
  // (The day that ended was last read before its end.)
  await Promise.all([readPrices(true), readAgain(ended)]);
  now.day = last.day;
  if (shown.moves) redraw();
  else await go(goal === ended ? now.day : goal);
}, 60_000);

// ── What the reader does ──

const menus = /** @type {const} */ (["data", "mode", "weight", "cohort"]);
onChoice((was) => {
  // (Another land: what was asked of the last one is let go, but a range is measured in both.)
  if (asked?.kind !== "range" && menus.some((key) => was[key] !== choice[key])) asked = undefined;
  if (now.day) go(goal);
});

/** A hill, chosen by its name or in the list; chosen again, let go. */
function choose(/** @type {Place} */ { lo, hi, at, ...rest }) {
  asked = asked?.kind === "place" && asked.lo === lo && asked.hi === hi ? undefined : { kind: "place", lo, hi };
  showMade({ lo, hi, at, ...rest });
  redraw();
}

// The day: under the hand the land moves through the weeks it has; let go, or still for a moment, it reads that very day.
let resting = 0;
slider.addEventListener("input", () => {
  if (asked?.kind === "place") asked = undefined;
  goal = +slider.value;
  shown = { ...shown, day: goal, moves: true };
  redraw();
  clearTimeout(resting);
  resting = setTimeout(rest, 900);
});
function rest() {
  clearTimeout(resting);
  if (shown.moves) go(goal);
}
slider.addEventListener("change", rest);
$("today").addEventListener("click", () => {
  slider.focus({ preventScroll: true });
  go(now.day);
});

// The land: point at a price to read it, or touch it; drag, or hold a finger then drag, to measure a range; tap to clear.
/** A press on the land, until it ends: `measures` once it is a range's, by a mouse at once, by a finger that stayed. @type {{ id: number, step: number, x: number, y: number, moved: boolean, measures: boolean } | undefined} */
let press;
let touching = 0, holding = 0;
/** The step of price under a point of the land, anywhere across it once pressed. */
function stepAt(/** @type {PointerEvent} */ { offsetX, offsetY }, pressed = false) {
  if (!frame) return;
  const { layout, day, choice: { mode } } = frame, bin = (offsetX - place(layout, day, 0).x) / layout.binX, { last, bins, tall } = layout;
  const ys = [place(layout, FIRST, 0), place(layout, FIRST, bins), place(layout, last, 0), place(layout, last, bins)].map(({ y }) => y);
  if (!pressed && (bin < 0 || bin > bins || offsetY < Math.min(...ys) - tall - 8 || offsetY > Math.max(...ys) + (mode === "value" ? 16 : tall + 16))) return;
  return clamp(Math.floor(bin), 0, bins - 1) + 1;
}
const ask = (/** @type {typeof asked} */ what) => {
  if (asked?.kind === what?.kind && asked?.lo === what?.lo && asked?.hi === what?.hi) return;
  asked = what;
  redraw();
};
const askStep = (/** @type {number | undefined} */ step) => ask(step === undefined ? undefined : { kind: "price", lo: step, hi: step + 1 });
canvas.addEventListener("pointerdown", (event) => {
  if (event.button !== 0 || !event.isPrimary) return;
  const step = stepAt(event), mouse = event.pointerType === "mouse";
  if (step === undefined) return ask(undefined);
  press = { id: event.pointerId, step, x: event.offsetX, y: event.offsetY, moved: false, measures: mouse };
  canvas.setPointerCapture(event.pointerId);
  if (mouse) return;
  // (A touch reads once it has stayed, so a swipe that scrolls the page reads nothing; one that clears a range reads nothing.)
  if (!asked || asked.kind === "price") touching = setTimeout(() => ((touching = 0), askStep(step)), 90);
  holding = setTimeout(() => {
    if (!press) return;
    press.measures = true;
    ask({ kind: "range", lo: step, hi: step + 1 });
  }, 450);
});
canvas.addEventListener("pointermove", (event) => {
  // (A range or a hill stays until a press lets it go.)
  if (!press) return event.pointerType === "mouse" && (!asked || asked.kind === "price") ? askStep(stepAt(event)) : undefined;
  if (event.pointerId !== press.id) return;
  press.moved ||= Math.hypot(event.offsetX - press.x, event.offsetY - press.y) > 6;
  if (!press.moved) return;
  const step = stepAt(event, true) ?? press.step;
  if (press.measures) return ask({ kind: "range", lo: Math.min(step, press.step), hi: Math.max(step, press.step) + 1 });
  clearTimeout(holding);
  if (!touching && asked?.kind === "price") askStep(step);
});
for (const end of ["pointerup", "pointercancel"]) canvas.addEventListener(end, (/** @type {any} */ event) => {
  if (!press || event.pointerId !== press.id) return;
  const { moved, step, measures } = press, still = touching;
  release();
  if (end === "pointercancel") return asked?.kind === "price" ? ask(undefined) : undefined;
  if (still) askStep(step);
  else if (!moved && asked && asked.kind !== "price" && (event.pointerType === "mouse" || !measures)) ask(undefined);
});
function release() {
  clearTimeout(touching);
  clearTimeout(holding);
  touching = 0;
  press = undefined;
}
canvas.addEventListener("pointerleave", (event) => event.pointerType === "mouse" && !press && asked?.kind === "price" && ask(undefined));
// (A long press is a range's, not the browser's menu; and once it measures, the page stays still under it.)
canvas.addEventListener("contextmenu", (event) => press && event.preventDefault());
canvas.addEventListener("touchmove", (event) => press?.measures && event.preventDefault(), { passive: false });

addEventListener("keydown", (event) => {
  const { key, target, repeat } = event;
  if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || !frame) return;
  if (key === "Escape" && asked) return release(), ask(undefined);
  // (The arrows are the land's while it is mostly in sight and nothing else takes them.)
  const steps = { ArrowLeft: -1, ArrowRight: 1 }[key], days = { ArrowUp: -1, ArrowDown: 1 }[key], box = canvas.getBoundingClientRect();
  if (!(steps || days) || (target instanceof Element && target.closest("input, select")) || box.top + box.bottom < 0) return;
  event.preventDefault();
  if (steps) askStep(clamp((asked?.lo ?? Math.floor(binOf(frame.price)) + 1) + steps, 1, frame.layout.bins));
  // (Held down, a day waits for the one before it.)
  else if (days && !(repeat && goal !== shown.day)) go(goal + days, days);
});

const opensOn = restore();
writeCaption({ day: opensOn ?? now.day, choice });
open();
