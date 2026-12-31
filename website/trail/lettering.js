// @ts-check
// The words and marks over the land: the board, the hills' names, the price, the scales, and what a finger asks for.
import { inks, landColor } from "./inks.js";
import { FIRST, crestOf, fall, marks, now, place, rise } from "./land.js";
import { priceMark, wash } from "./paint.js";
import { amount, placesOf } from "./places.js";
import { STEP, clamp, dayOf, kilo, yearOf } from "./words.js";

/** @typedef {import("./land.js").Frame} Frame */
/** @typedef {import("./places.js").Place} Place */
/** @typedef {CanvasRenderingContext2D} Pen */
/** @typedef {{ x: number, y: number, w: number, h: number }} Box */
/** @typedef {{ x: number, y: number }} Point */
/** What the reader asks of the land: a step of price, a range of steps, or a hill by its name. @typedef {{ lo: number, hi: number, kind: "price" | "range" | "place" }} Ask */

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
const app = $("app"), ink = /** @type {HTMLCanvasElement} */ ($("ink")), pen = /** @type {Pen} */ (ink.getContext("2d")), brand = /** @type {HTMLElement} */ (document.querySelector(".brand")), top = /** @type {HTMLElement} */ (document.querySelector(".top")), view = $("view");
/** A phone on its side, as the page's own styles have it: a finger's screen up to 660 px, so Safari's bar never crosses it. */
const onItsSide = matchMedia("(orientation: landscape) and (min-width: 560px) and ((max-height: 599px) or ((max-height: 660px) and (pointer: coarse)))");
const type = (/** @type {number} */ size, weight = 500) => (pen.font = `${weight} ${size}px Inter, system-ui, sans-serif`);
const hits = (/** @type {Box} */ a, /** @type {Box} */ b, pad = 0) => a.x < b.x + b.w + pad && b.x < a.x + a.w + pad && a.y < b.y + b.h + pad && b.y < a.y + a.h + pad;

// ── The board ──

/** The board, in hundredths of a capital's height: a pointed plank with the title routed through it, a bolt at each end, and the post it stands on in the land: `thick`, and `post` of it seen. */
const BOARD = { text: ($("title").textContent ?? "").toUpperCase(), track: 9, pad: 67, high: 172, tip: 70, line: 136, post: 50, thick: 26 };
let cut = { fonts: "", font: "", letters: /** @type {{ letter: string, x: number }[]} */ ([]), plank: 1, wide: 1 };
/** Where each letter stands on it, in the face there is. */
function routed() {
  if (cut.fonts === document.fonts.status) return cut;
  const set = (/** @type {number} */ size) => (pen.font = `700 ${size}px "National Park", sans-serif`), wide = (/** @type {string} */ text) => pen.measureText(text).width;
  set(100);
  // (A height is measured from the pen's baseline, which the last mark drawn has moved.)
  pen.textBaseline = "alphabetic";
  set(1e4 / pen.measureText("H").actualBoundingBoxAscent);
  const letters = [...BOARD.text].map((letter, i) => ({ letter, x: BOARD.pad + wide(BOARD.text.slice(0, i + 1)) - wide(letter) + BOARD.track * i })), end = /** @type {{ letter: string, x: number }} */ (letters.at(-1)), plank = end.x + wide(end.letter) + BOARD.pad;
  return (cut = { fonts: document.fonts.status, font: pen.font, letters, plank, wide: plank + BOARD.tip });
}
const boardHeight = (/** @type {number} */ width) => (width * BOARD.high) / routed().wide;
/** Its two bolts, from its left end. */
const bolts = () => [BOARD.pad / 2, routed().plank + 12];
/** The two posts it is bolted to where the land is seen flat: from a little above it down to `foot`. @returns {Box[]} */
const postsOf = (/** @type {Box} */ { x, y, w }, /** @type {number} */ foot) => {
  const size = w / routed().wide, wide = BOARD.thick * size, top = y - 20 * size;
  return bolts().map((bolt) => ({ x: x + bolt * size - wide / 2, y: top, w: wide, h: foot - top }));
};
/** Draws it from its top left corner, `w` long, its length running `along`: upright stays up. */
function drawBoard(/** @type {{ x: number, y: number, w: number }} */ { x, y, w }, along = { x: 1, y: 0 }, post = false) {
  const { font, letters, plank, wide } = routed(), { high, tip, line } = BOARD, size = w / wide;
  pen.save();
  pen.transform(along.x * size, along.y * size, 0, size, x, y);
  pen.fillStyle = inks.foreground;
  pen.beginPath();
  for (const [px, py] of [[0, 0], [plank, 0], [plank + tip, high / 2], [plank, high], [0, high]]) pen.lineTo(px, py);
  pen.closePath();
  if (post) pen.rect((plank - BOARD.thick) / 2, high - 1, BOARD.thick, BOARD.post + 1);
  pen.fill();
  pen.fillStyle = inks.background;
  pen.font = font;
  pen.textAlign = "left";
  pen.textBaseline = "alphabetic";
  for (const { letter, x: at } of letters) pen.fillText(letter, at, line);
  pen.beginPath();
  for (const bolt of bolts()) {
    pen.moveTo(bolt + 8, high / 2);
    pen.arc(bolt, high / 2, 8, 0, 7);
  }
  pen.fill();
  pen.restore();
}

// ── The room ──

let measured = { key: "", width: 1, height: 1, wide: false, low: false, large: false, board: /** @type {(Box) | null} */ (null), band: 0, margin: 0, head: 0, brandEnd: 0, viewAt: 0, says: 0 };
/**
 * The screen the land has, measured once a layout: reading it back every frame would lay the page out every frame. `wide`
 * is wider than a phone held upright, `low` a phone on its side, `large` neither phone; the board `stands` in the land when
 * it is seen in depth and there is room, else hangs in the head of the page: in depth at the right, over the dear prices, as the old
 * years rise at its left; flat in the middle, between the logo and the views or right under them; `band` is where the land may begin, `says` where what is asked is said.
 */
function screen(/** @type {boolean} */ flat) {
  const key = [app.clientWidth, app.clientHeight, onItsSide.matches, flat, document.fonts.status].join();
  if (measured.key === key) return measured;
  const width = app.clientWidth, height = app.clientHeight, low = onItsSide.matches, wide = low || width >= 600, stands = !flat && wide, margin = brand.offsetLeft, head = top.offsetTop + top.offsetHeight, brandEnd = margin + brand.offsetWidth, viewAt = view.offsetLeft;
  let board = null;
  if (!stands) {
    const between = flat ? 2 * (Math.min(width / 2 - brandEnd, viewAt - width / 2) - 24) : 0, beside = between > 290, w = Math.min(width >= 1000 ? 560 : wide ? 400 : 290, beside ? between : width - margin * 2), h = boardHeight(w);
    board = { x: flat ? (width - w) / 2 : width - margin - w, y: beside ? Math.max(12, top.offsetTop + (top.offsetHeight - h) / 2) : head + (flat ? 4 : -2), w, h };
  }
  const band = board && !flat ? board.y + board.h + 8 : head;
  // (What is asked is said beside the board, or under it where the two have no room side by side.)
  const says = board && board.x < 280 ? Math.max(head, board.y + board.h + 4) : head;
  app.style.setProperty("--says", `${says}px`);
  for (const label of labels.values()) label.size = undefined;
  return (measured = { key, width, height, wide, low, large: wide && !low, board, band, margin, head, brandEnd, viewAt, says });
}
/** The room the lettering leaves the land. @returns {import("./land.js").Room} */
export function roomOf(/** @type {Omit<Frame, "layout">} */ frame) {
  const flat = frame.choice.dimension === "2d", { width, height, wide, low, large, band, board, margin } = screen(flat), room = { width, height, fine: width < 1000 ? 11 / 16 : 3 / 4 };
  if (flat) {
    // (From edge to edge, and as tall as leaves the board clear, and a hill's name under one as wide as the screen. A change has the board's whole row: it falls and rises anywhere.)
    const { x, y, w, h } = /** @type {Box} */ (board), bottom = large ? 30 : 24, floor = height - bottom, under = y + h + (x > margin ? 10 : 50), crest = crestOf(frame), bin = (/** @type {number} */ at) => clamp((at / width) * crest.length, 0, crest.length), tallest = Math.max(0.01, ...crest.subarray(Math.floor(bin(x - 12)), Math.ceil(bin(x + w + 12))));
    const top = frame.choice.mode === "value" ? floor - clamp((floor - under) / tallest, height * 0.4, floor - band - (low ? 8 : 16)) : under;
    return { ...room, top, right: 0, bottom, left: 0, alignX: 0.5, alignY: 1, posts: postsOf(/** @type {Box} */ (board), floor) };
  }
  // (The board stands up from the land's far edge: it has its height above it.)
  if (low) return { ...room, top: 8 + width * 0.022, right: 44, bottom: 26, left: 40, alignX: 0.6, alignY: 0.4 };
  // (Down to the sentence under it; on a short screen, as far as leaves the hill's name its place: some 102 px under a foot that
  // stands a fifth of the land's height over its front corner.)
  if (!wide) return { ...room, top: band + 4, right: Math.min(62, width * 0.2), bottom: Math.max(14, 102 - (height - band) * 0.21), left: 16, alignX: 0.5, alignY: 0.5 };
  return width < 1000 ? { ...room, top: 92, right: 92, bottom: 56, left: 28, alignX: 0.5, alignY: 0.5 } : { ...room, top: 72, right: 84, bottom: 40, left: 72, alignX: 0.5, alignY: 0.5 };
}

// ── All of it ──

export function letter(/** @type {Frame} */ frame, /** @type {Ask | undefined} */ asked, /** @type {(place: Place) => void} */ choose) {
  const { layout, row, price, choice, reach } = frame, { flat } = layout, space = screen(flat), { width, height, large, band, margin, head, brandEnd, viewAt, board, says } = space, ratio = Math.min(3, devicePixelRatio || 1);
  if (ink.width !== Math.round(width * ratio) || ink.height !== Math.round(height * ratio)) (ink.width = Math.round(width * ratio)), (ink.height = Math.round(height * ratio));
  pen.setTransform(ratio, 0, 0, ratio, 0, 0);
  pen.clearRect(0, 0, width, height);
  // (First what lies on the land itself: the price on the day's face, then a range or a hill asked for.)
  priceMark(pen, frame);
  if (asked && asked.kind !== "price" && asked.lo > 0) wash(pen, frame, asked.lo, asked.hi);
  pen.lineJoin = "round";

  const small = large ? 14 : 12, pad = Math.max(4, margin - 12), end = layout.bins;
  const heightAt = (/** @type {number} */ step) => row.heights[clamp(step - 1, 0, end - 1)];
  /** Where a price stands on the day, and its foot. */
  const at = (/** @type {number} */ steps, height = 0) => place(layout, frame.day, clamp(steps - 1, 0, end), height), foot = (/** @type {number} */ steps) => ({ x: at(steps).x, y: flat ? layout.floor : at(steps).y });
  const line = (/** @type {Point[]} */ points, /** @type {number} */ wide, /** @type {string} */ color) => {
    pen.strokeStyle = color;
    pen.lineWidth = wide;
    pen.beginPath();
    for (const { x, y } of points) pen.lineTo(x, y);
    pen.stroke();
  };
  /** A line with the page's ground round it. */
  const cased = (/** @type {Point[]} */ points, /** @type {number} */ casing, /** @type {number} */ wide) => (line(points, casing, inks.background), line(points, wide, inks.foreground));

  const heads = [{ x: 0, y: 0, w: brandEnd, h: head }, { x: viewAt, y: 0, w: width - viewAt, h: head }, ...(board ? [board] : standBoard(frame))];
  if (board) drawBoard(board);

  // The price on the day: one line at its place, named at its foot. Its figures stand under the land.
  const priceFoot = foot(price / STEP), lineTop = Math.max(Math.min(at(price / STEP, heightAt(Math.floor(price / STEP))).y, priceFoot.y) - (large ? 40 : 26), flat && board && priceFoot.x > board.x && priceFoot.x < board.x + board.w ? board.y + board.h : band), lineEnd = priceFoot.y + (flat ? 6 : 10);
  line([{ x: priceFoot.x, y: lineTop }, { x: priceFoot.x, y: lineEnd }], 2, inks.price);
  type(small, 700);
  const priceWord = frame.day === now.day ? "Price now" : "Price then", priceWide = pen.measureText(priceWord).width, priceX = clamp(priceFoot.x + (flat ? -priceWide / 2 : 2), pad, width - pad - priceWide);
  const priceBoxes = [{ x: priceFoot.x - 1, y: lineTop, w: 2, h: lineEnd - lineTop }, { x: priceX, y: lineEnd, w: priceWide, h: small + 8 }];

  // (Seen flat, names keep off the place where what is asked is said, asked or not: none moves or goes when a finger comes down.)
  const keptOff = flat ? [...heads, { x: 0, y: says, w: margin + (large ? 236 : 190), h: large ? 84 : 68 }] : heads;
  const seats = seatNames(frame, space, keptOff, priceBoxes, at, foot, heightAt);
  showNames(seats, asked, choose);
  for (const { pole, top: summit } of seats) {
    cased([{ x: summit.x, y: pole.y }, { x: summit.x, y: pole.y + pole.h }], 4, 1.25);
    dot(summit, 3, 4);
  }

  // The scales, upright: prices along the land's foot, years along its side in depth, amounts at its right end.
  const taken = [...heads, ...seats.flatMap(({ spot, pole }) => [spot, pole])];
  /** The box a mark would fill, if it is clear. */
  const clear = (/** @type {string} */ text, /** @type {number} */ x, /** @type {number} */ y, /** @type {"left" | "right" | "center"} */ align, weight = 500) => {
    type(small, weight);
    const w = pen.measureText(text).width, box = { x: x - { left: 0, center: w / 2, right: w }[align], y: y - small / 2 - 1, w, h: small + 2 };
    return box.x < pad || box.x + w > width - pad || taken.some((other) => hits(box, other, 3)) ? undefined : box;
  };
  /** Writes a mark where it is clear; `cut`, the land under it is broken for it, as contours are for theirs. */
  const mark = (/** @type {string} */ text, /** @type {number} */ x, /** @type {number} */ y, /** @type {"left" | "right" | "center"} */ align, { cut = false, color = inks.muted, weight = 500 } = {}) => {
    const box = clear(text, x, y, align, weight);
    if (!box) return false;
    taken.push(box);
    if (cut) {
      pen.fillStyle = inks.background;
      pen.beginPath();
      pen.roundRect(box.x - 4, box.y - 2, box.w + 8, box.h + 4, 4);
      pen.fill();
    }
    pen.textBaseline = "middle";
    pen.textAlign = align;
    pen.lineWidth = 4;
    pen.strokeStyle = inks.background;
    pen.strokeText(text, x, y);
    pen.fillStyle = color;
    pen.fillText(text, x, y);
    return true;
  };
  const tick = (/** @type {Point} */ { x, y }) => ((pen.fillStyle = inks.muted), pen.fillRect(x - 0.5, y + 2, 1, 5));

  mark(priceWord, priceX, priceFoot.y + (flat ? 6 + small : 14 + small / 2), "left", { color: inks.price, weight: 700 });
  taken.push(...priceBoxes);
  if (!flat) {
    const shown = Math.max(1, (frame.day - FIRST) / 365.25), start = place(layout, FIRST, 0), a_year = Math.hypot(at(1).x - start.x, at(1).y - start.y) / shown, every = [1, 2, 4].find((years) => a_year * years > (large ? 44 : 34)) ?? 4;
    for (let year = yearOf(frame.day); year >= yearOf(FIRST); year -= every) {
      const point = place(layout, dayOf(`${year}-01-01`), 0);
      if (mark(String(year), point.x - 7, point.y + 6 + small / 2, "right")) tick(point);
    }
  }
  if (choice.mode === "value") amounts();
  const span = Math.hypot(foot(reach + 1).x - foot(1).x, foot(reach + 1).y - foot(1).y) / reach, every = [5, 10, 20, 25, 50].find((steps) => steps * span > (large ? 92 : flat ? 58 : 46)) ?? 50;
  for (let steps = every; steps <= reach + 1; steps += every) {
    const point = foot(steps);
    if (flat ? mark(kilo(steps), point.x, point.y + 6 + small, "center") : mark(kilo(steps), point.x + 7, point.y + 6 + small / 2, "left")) tick(point);
  }
  // (In depth, which way the prices run: past the last of them, a little higher or lower where that one stands close.)
  if (!flat) [1.5, 0.4, 3, 4].some((lines) => mark("Price →", foot(reach + 1).x + 7, foot(reach + 1).y + 14 + small * lines, "left"));

  /** The amounts, up a post at the land's far corner; flat, in from the screen's edge. In the post, the land's colours at the heights they stand at. */
  function amounts() {
    const corner = place(layout, flat ? frame.day : layout.last, end), x = flat ? width - 5 : corner.x + 12, reachIn = flat ? Math.max(6, margin - 12) : 9, side = flat ? "right" : "left", from = flat ? x - reachIn - 4 : x + 13;
    const word = (/** @type {number} */ value) => (choice.data === "supply" ? amount(choice, value).replace(" BTC", "") : amount(choice, value)).replace(/\.0+(?=[MBT])/, "");
    let ticks = marks(frame, large ? 40 : 28).reverse().map((its) => ({ text: word(its.amount), y: corner.y - its.height * layout.tall }));
    if (!flat) {
      const stop = ticks.findIndex(({ text, y }) => !clear(text, from, y, side) || taken.some((other) => hits({ x, y, w: 1, h: corner.y - y }, other, 3)));
      if (stop >= 0) ticks = ticks.slice(0, stop);
    }
    const last = ticks.at(-1);
    if (!last) return;
    const highest = Math.max(...row.heights), top = Math.max(flat ? 0 : last.y - 6, corner.y - highest * layout.tall);
    if (!flat) {
      pen.fillStyle = inks.muted;
      pen.fillRect(x + 2, last.y, 1, corner.y - last.y);
      ticks.unshift({ text: word(0), y: corner.y });
    }
    // (Coins that all last moved under $1,000 raise no hill: nothing to colour.)
    if (highest && !frame.together) {
      const colors = pen.createLinearGradient(0, corner.y, 0, corner.y - highest * layout.tall);
      for (let i = 0; i <= 12; i++) colors.addColorStop(i / 12, landColor(rise(fall((i / 12) * highest) / fall(highest))));
      pen.fillStyle = colors;
      pen.fillRect(x, top, 5, corner.y - top);
    }
    // (Dollars say so themselves. Over the highest mark; under the views beside it.)
    if (choice.data === "supply") mark("BTC", from, last.y - small * 1.6, side) || mark("BTC", flat ? from - 40 : x - 6, last.y, "right");
    for (const { text, y } of ticks.reverse()) {
      if (!mark(text, from, y, side, { cut: flat })) continue;
      pen.fillStyle = inks.foreground;
      pen.fillRect(flat ? x - reachIn : x, y - 0.5, reachIn, 1);
    }
  }

  // What is asked: a step by its rod, a range by a bar along the land's foot and a rod at each end.
  if (asked?.kind === "price") {
    const middle = asked.lo + 0.5, summit = at(middle, heightAt(asked.lo));
    // (On the price's own step its line is the rod.)
    if (asked.lo !== Math.floor(price / STEP)) cased([foot(middle), { x: summit.x, y: summit.y - 16 }], 5, 2);
    dot(summit, 5, 5);
  } else if (asked?.kind === "range") {
    const [a, b] = [foot(asked.lo), foot(asked.hi)];
    cased([{ x: a.x, y: at(asked.lo, heightAt(asked.lo)).y - 14 }, { x: a.x, y: a.y + 2 }, { x: b.x, y: b.y + 2 }, { x: b.x, y: at(asked.hi, heightAt(asked.hi - 1)).y - 14 }], 7, 3.5);
  }
}
function dot(/** @type {Point} */ { x, y }, /** @type {number} */ size, /** @type {number} */ casing) {
  pen.beginPath();
  pen.arc(x, y, size, 0, 7);
  pen.lineWidth = casing;
  pen.strokeStyle = inks.background;
  pen.stroke();
  pen.fillStyle = inks.foreground;
  pen.fill();
}
/** Stands the board on the land's far edge, where no hill is, whatever the day. @returns {Box[]} the boxes it fills there */
function standBoard(/** @type {Frame} */ { layout }) {
  const from = place(layout, FIRST, 0), to = place(layout, FIRST, layout.bins), length = Math.hypot(to.x - from.x, to.y - from.y), along = { x: (to.x - from.x) / length, y: (to.y - from.y) / length }, w = length * 0.6, high = ((BOARD.high + BOARD.post) * w) / routed().wide;
  const x = from.x + along.x * length * 0.32, y = from.y + along.y * length * 0.32 - high;
  drawBoard({ x, y, w }, along, true);
  return Array.from({ length: Math.ceil(w / 20) }, (_, i) => ({ x: x + along.x * i * 20, y: y + along.y * (i + 1) * 20, w: 20, h: high }));
}

// ── The names ──

/** @typedef {{ place: Place, spot: Box, pole: Box, top: Point }} Seat */
/** @typedef {HTMLButtonElement & { size?: { w: number, h: number } }} Label */
/** The button of each hill named. @type {Map<string, Label>} */
const labels = new Map();
const keyOf = (/** @type {Place} */ { at, lo }) => `${at}:${lo}`;
/** A hill's button, its words as they are now. */
function labelOf(/** @type {Place} */ place) {
  const key = keyOf(place);
  let label = labels.get(key);
  if (!label) {
    label = /** @type {Label} */ (document.createElement("button"));
    label.type = "button";
    label.append(document.createElement("b"), document.createElement("span"));
    $("names").append(label);
    labels.set(key, label);
  }
  const [name, figure] = /** @type {[HTMLElement, HTMLElement]} */ (/** @type {unknown} */ (label.children));
  if (name.textContent !== (place.name || " ") || figure.textContent !== place.figure) {
    name.textContent = place.name || " ";
    figure.textContent = place.figure;
    label.size = undefined;
  }
  return label;
}
let seated = { key: "", seats: /** @type {Seat[]} */ ([]) };
/**
 * Seats the names of the tallest hills, two where there is room, one on a phone: each on clear ground by the end of a pole
 * from its hill, over it seen flat (over the years behind, never the day's own hills), under it in depth. The price names its
 * own hill, so that one is named only when no other finds room; and when none does, one takes the place of the price's word.
 */
function seatNames(/** @type {Frame} */ frame, /** @type {typeof measured} */ { width, height, large, low, band, margin }, /** @type {Box[]} */ heads, /** @type {Box[]} */ priceBoxes, /** @type {(steps: number, height?: number) => Point} */ at, /** @type {(steps: number) => Point} */ foot, /** @type {(step: number) => number} */ heightAt) {
  const { choice, layout, price, row } = frame, { flat } = layout;
  if (choice.mode !== "value" || choice.data === "unrealized_pnl") return [];
  const all = placesOf(frame).filter(({ at: step }) => step > 0).sort((a, b) => heightAt(b.at) - heightAt(a.at)), own = all.filter(({ lo, hi }) => lo * STEP <= price && hi * STEP > price);
  // (Every word is written before any is measured: the page is laid out once.)
  const sized = (/** @type {Place[]} */ places) => places.map((place) => ({ place, label: labelOf(place) })).map(({ place, label }) => ({ place, ...(label.size ??= { w: label.offsetWidth, h: label.offsetHeight }) }));
  const hills = sized(all.filter((place) => !own.includes(place)).slice(0, large ? 5 : 4));
  const key = [width, height, frame.day, ...Object.values(layout), document.fonts.status, frame.most, ...[...heads, ...priceBoxes].map(({ x, y }) => `${Math.round(x)} ${Math.round(y)}`), ...hills.map(({ place, w }) => `${place.at} ${w}`), ...own.map(({ name, figure }) => name + figure)].join();
  if (key === seated.key) return seated.seats.map((seat) => ({ ...seat, place: hills.find(({ place }) => place.at === seat.place.at)?.place ?? seat.place }));
  const edge = Math.max(large ? 20 : 10, margin - 6), tops = flat ? [...row.heights.subarray(0, layout.bins)].map((its, bin) => at(bin + 1.5, its)) : [], sky = flat ? skyline(frame) : undefined;
  const poles = /** @type {Box[]} */ ([]), seats = /** @type {Seat[]} */ ([]), { posts } = layout;
  /** Seats these clear of what is there already, as far as there is room. */
  const seat = (/** @type {typeof hills} */ some, /** @type {Box[]} */ filled) => some.forEach(({ place: hill, w, h }) => {
    if (seats.length === (width >= 600 ? 2 : 1)) return;
    const top = at(hill.at + 0.5, heightAt(hill.at)), base = flat ? top : foot(hill.at + 0.5), slope = Math.abs(layout.binY / layout.binX);
    /** @type {(Seat & { cost: number }) | undefined} */
    let best;
    for (const [rank, x] of [clamp(top.x - 16, edge, width - edge - w), top.x - 5, top.x - w + 16, top.x - w / 2, edge, ...posts.flatMap((post) => [post.x - w - 3, post.x + post.w + 3])].entries()) {
      if (x < edge || x + w > width - edge || top.x < x + 3 || top.x > x + w - 3) continue;
      const ground = Math.min(height, ...tops.filter((its) => its.x > x - 8 && its.x < x + w + 8).map(({ y }) => y));
      for (let step = 0; step < 90; step++) {
        const y = flat ? top.y - h - 9 - step * 4 : base.y + 34 + step * 4;
        if (y < band - (low ? 6 : 0) || y + h > height - (flat ? 34 : 6)) break;
        if (y + h > ground - 4 || (!flat && y < base.y + 32 + (top.x - x) * slope)) continue;
        const tip = flat ? y + h : y, spot = { x, y, w, h }, pole = { x: top.x - 1, y: Math.min(tip, top.y), w: 2, h: Math.abs(tip - top.y) };
        if (filled.some((other) => hits(spot, other, 8) || hits(pole, other, 1)) || poles.some((other) => hits(spot, other, 5))) continue;
        let over = 0;
        if (sky) for (let px = x; px < x + w; px += 6) over += Math.max(0, y + h + 4 - (sky[Math.round(px / 4)] ?? height));
        const cost = over * 0.3 + step + rank * 3 + (posts.some((post) => hits(spot, post, 2)) ? 40 : 0);
        if (!best || cost < best.cost) best = { cost, place: hill, spot, pole, top };
      }
    }
    if (!best) return;
    filled.push(best.spot);
    poles.push(best.pole);
    seats.push(best);
  });
  seat(hills, [...heads, ...priceBoxes]);
  // (Its words are made and measured only now: as the days are dragged that would be a third more work, for nothing.)
  if (!seats.length) seat(sized(own), [...heads, ...priceBoxes]);
  if (!seats.length) seat([...hills, ...sized(own)], [...heads]);
  seated = { key, seats };
  return seats;
}
/** The top of the years behind across the screen, every 4 px. */
function skyline(/** @type {Frame} */ frame) {
  const { layout, day } = frame, line = /** @type {number[]} */ ([]);
  for (const [bin, height] of crestOf(frame).entries()) {
    const { x, y } = place(layout, day, bin, height);
    for (let at = Math.round(x / 4); at <= Math.round((x + layout.binX) / 4); at++) line[at] = Math.min(line[at] ?? Infinity, y);
  }
  return line;
}
function showNames(/** @type {Seat[]} */ seats, /** @type {Ask | undefined} */ asked, /** @type {(place: Place) => void} */ choose) {
  const shown = new Set(seats.map(({ place: hill, spot }) => {
    const label = /** @type {Label} */ (labels.get(keyOf(hill)));
    label.style.transform = `translate(${spot.x.toFixed(1)}px, ${spot.y.toFixed(1)}px)`;
    label.setAttribute("aria-pressed", String(asked?.kind === "place" && asked.lo === hill.lo && asked.hi === hill.hi));
    label.onclick = () => choose(hill);
    return label;
  }));
  for (const [key, label] of labels) if (!shown.has(label)) label.remove(), labels.delete(key);
}
document.fonts.addEventListener("loadingdone", () => (measured.key = ""));
