/**
 * The waiting payments as stones on a beach, seen from above. Nearest the water goes first; a stone is as large as the bitcoin that passes through its payment, change included;
 * the wet ones stand in the next block; a block is the wave that takes them. The browser scrolls painted canvases; at rest no script runs.
 * Who waits comes from live.js every few seconds. The beach is laid out once, and again under the water of each block; between two blocks a small wave brings who came and takes who left.
 */
import { follow as listen } from "./live.js";
import { USUAL, usualFee } from "/assets/fee.js";
import { ceilRate, rateNum } from "/modules/fee-rate/index.js";
import { opened, told } from "/assets/moved.js";
import { monthDay } from "/modules/bitview-charts/dates.js";
import { GROUND, radius, reach, rnd, tone } from "./ground.js";
const $ = /** @param {string} id */ id => /** @type {HTMLElement} */ (document.getElementById(id));
const [beach, loose, stones, film, marks, drops, wash, sea, line, one, you, tall, find] = ["beach", "loose", "stones", "film", "marks", "drops", "wash", "sea", "line", "one", "you", "tall", "find"].map($);
const still = matchMedia("(prefers-reduced-motion: reduce)"), night = matchMedia("(prefers-color-scheme: dark)");
const sleep = /** @param {number} ms */ ms => new Promise(r => setTimeout(r, ms));

// ---------- who waits ----------
/** By number, as in the pool. @type {Float64Array} */ let value, /** @type {Float64Array} */ returned, /** @type {Float64Array} */ fee, /** @type {Float64Array} */ vsize;
let CAP = 0, /** @type {Float32Array} */ X, /** @type {Float32Array} */ Y, /** @type {Float32Array} */ R, /** @type {Float32Array} */ LOOK, /** @type {Float32Array} */ RATE, /** how many blocks' worth stands in front @type {Float32Array} */ DEEP, /** how many stand in front @type {Int32Array} */ POS, /** when it came, as far as seen here @type {Float64Array} */ SINCE, /** in which band it lies, from 1; 0: nowhere @type {Uint8Array} */ AT, /** @type {Int32Array} */ SEEN;
/** @param {number} n */
function grow(n) {
  if (n <= CAP) return; CAP = Math.max(65536, 2 * CAP, n); /** @template {{ set(from: any): void }} T @param {new (n: number) => T} T_ @param {T} was */ const more = (T_, was) => { const a = new T_(CAP); if (was) a.set(was); return a; };
  X = more(Float32Array, X); Y = more(Float32Array, Y); R = more(Float32Array, R); LOOK = more(Float32Array, LOOK); RATE = more(Float32Array, RATE); DEEP = more(Float32Array, DEEP); POS = more(Int32Array, POS); SINCE = more(Float64Array, SINCE); AT = more(Uint8Array, AT); SEEN = more(Int32Array, SEEN);
}

// ---------- words ----------
/** @param {number} sats */ const money = sats => {
  const d = sats / 1e8 * Number(pool.figures.usd);
  return d == 0 ? "nothing" : d < .01 ? "under 1 cent" : d < .995 ? (c => c + (c == 1 ? " cent" : " cents"))(Math.round(d * 100)) : d < 100 ? "$" + d.toFixed(2) : "$" + Math.round(d).toLocaleString("en-US");
};
/** What each payment touched was found to move, by its ID. @type {Map<string, import("/assets/moved.js").Moved>} */ const sums = new Map();
/** What a payment moves, at least, in a heading of its own. Where the list can't tell, the payment itself is asked for, the line's room being there before the answer; without one it says the most it can be. @param {number} i */
function moved(i) {
  const b = document.createElement("b"), id = pool.idOf(i), all = value[i], most = { least: all, single: true }, sum = told({ value: all, value_returned: returned[i] || 0 }) ?? sums.get(id);
  /** @param {import("/assets/moved.js").Moved} sum */ const say = ({ least, single }) => { b.textContent = !all ? "Moves no bitcoin" : !least ? "All goes back to its sender" : `${Up(money(least))} moved, at ${single ? "most" : "least"}`; };
  say(sum ?? most); if (!sum) { b.style.visibility = "hidden"; pool.open(id).then(opened).catch(() => undefined).then(sum => { if (sum) sums.set(id, sum), say(sum); b.style.visibility = ""; apart(); }); } return b;
}
/** @param {string} t */ const Up = t => t[0].toUpperCase() + t.slice(1);
/** @param {number} n */ const many = n => n.toLocaleString("en-US");
const NTH = ["next", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"];
/** @param {number} at in ms */ const ago = at => { const m = Math.floor((Date.now() - at) / 60000); return m > 2879 ? `${Math.floor(m / 1440)} days ago` : m > 119 ? `${Math.floor(m / 60)} hours ago` : m > 1 ? m + " minutes ago" : "just now"; };
/** Since when one waits, as a moment, so that it stays true while it's read. @param {number} at in ms */ const here = at => `Here\u00a0since\u00a0${Date.now() - at < 72e6 ? new Date(at).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }).replace(" ", "\u00a0") : monthDay(at).replace(" ", "\u00a0")}`;
/** @param {number} k blocks before it */ const wait = k => { const m = (k + 1) * 10; return m == 60 ? "an hour" : m + " minutes"; };

// ---------- where every stone lies ----------
/** The stones of one block to come, and those that came later with how far back they belong; `x`, `y`: where `ids` were laid; `bare`: the ground of those who left since; `over`: how many came without any; `floor`: how far down it and all before it go, column by column (lay.js); `grit`: how large its stones are. @typedef {{ ids: Int32Array, more: [number, number][], x: Float32Array, y: Float32Array, bare: [x: number, y: number][], over: number, first: number, wave: number, top: number, base: number, foot: number, floor: Float64Array | null, grit: number, there: boolean }} Band */
/** @type {Band[]} */ let bands = [];
let W = 0, H = 0, /** where all that is written begins and ends, clear of a clock at one side (--left and --right); sand, water and stones have the whole width */ LEFT = 0, RIGHT = 0, unit = 1, grit = 1, SHORE = 0, /** where the words after the next wave stand below SHORE, by the shape alone (shore.css); 0 where large letters leave no room for stones */ FOOT = 0, /** the beach's length before anybody is known, SHORE included */ long = 0, end = 0, strip = 0, turn = 0, waiting = 0, known = false, partial = true; // waiting: how many are sand; known: every block is, not the next one alone; partial: laid out before that
/** @type {number[]} */ let large = []; // the stones at the front that a new one shouldn't cover
/** @type {number[][]} */ let rows = []; // the stones that reach into each 512 px of the beach
const TILE = 512; /** @type {Promise<Worker> | null} */ let layer = null; // the packing's; one that fails is replaced when next needed
/** @param {number} i */ const enter = i => { for (let n = Math.max(0, Math.floor((Y[i] - R[i] * 1.2) / TILE)), e = Math.floor((Y[i] + R[i] * 1.8) / TILE); n <= e; n++) (rows[n] ??= []).push(i); };
/** Which blocks share a band: those of few and heavy payments, too thin for a line of their own, lie together. @param {number[]} counts of each block */
const joined = counts => counts.reduce((all, n, wave) => { const b = all.at(-1); if (wave > 1 && b && n < 700 && b.n < 700) { b.wave = wave; b.n += n; } else if (n) all.push({ first: wave, wave, n }); return all; }, /** @type {{ first: number, wave: number, n: number }[]} */ ([]));
/** @returns {Band} */ const EMPTY = () => ({ ids: new Int32Array(0), more: [], x: new Float32Array(0), y: new Float32Array(0), bare: [], over: 0, first: 0, wave: 0, top: 0, base: 0, foot: 0, floor: null, grit: 1, there: false });
/** Cuts the order into what each block takes. @param {number} [from] the bands before it stay, and whoever lies in them */
function share(from = 0) {
  const { order, ends, coming } = pool, last = coming.at(-1); partial = !known; waiting = !partial && last && coming.length > ends.length ? last.nTx : 0;
  bands = [...bands.slice(0, from), ...joined(ends.map((to, wave) => to - (ends[wave - 1] ?? 0))).filter(({ first }) => first >= from).map(({ first, wave }) => ({ ...EMPTY(), ids: order.slice(ends[first - 1] ?? 0, ends[wave]).filter(i => !from || !AT[i]), first, wave }))];
  if (!bands.length) bands.push(EMPTY());
}

/** The sand: a grain for each of those the server only counts, the cheapest. */
const MEAN = 1.65, SHEET = 200, GRAINS = 8000 / SHEET ** 2, SOFT = 33; // the ground a stone of a later wave takes, its radius squared: 1.5 to 1.7 on three recorded days; grains on a css px of the drawn sheet (make/stones.py), and what its soft edges take of its length
/** The sand fills what the stones leave of the beach, half a screen at most, with a grain for each: so they lie closer together or farther apart, down to 1.2 px from one to the next. With yet more payments a grain stands for several. @returns {number} */
const each = (n = waiting) => Math.ceil(n * .54 ** 2 / (GRAINS * W * (H / 2 - SOFT)));
/** The room it's sure to get, so that the stones before it lie as large as can be. @param {number} n */ const least = n => Math.max(H * .3, n / each(n) * .54 ** 2 / (GRAINS * W) + SOFT);
/** @param {number} left @returns {[h: number, scale: number]} */
const grains = left => { const n = waiting / each(), h = Math.max(90, Math.min(H / 2, left)), scale = Math.min(2.5 * unit, Math.max(.54, Math.sqrt((h - SOFT) * W * GRAINS / n))); return [n * scale ** 2 / (GRAINS * W) + SOFT, scale]; };
/** @type {{ top: number, base: number, words: number, last: number } | null} */ let sand = null; // where it lies, and the words before and after it
/** What one is looking at, said where the water will stop. */ const FIRST = [...marks.querySelectorAll("span")].map(s => String(s.textContent));
const COUNT = ["one", "two", "three", "four", "five", "six", "seven", "eight"];
/** The waves after the next one whose payments are known one by one. */ const LATER = () => bands.length > 2 || bands[1]?.wave > 1 ? `waves two to ${COUNT[bands[bands.length - 1].wave]}` : "the second wave";
/** What nearly everybody in them moves less than, in sats, when they are so much alike that it has to be said: 0 else. */ let alike = 0;
function compare() {
  const { usd } = pool.figures, later = Float64Array.from(bands.slice(1).flatMap(b => [...b.ids]), i => value[i]).sort(), at = /** @param {number} q */ q => later[Math.floor(q * later.length)] ?? 0; alike = 0; if (!usd || later.length < 1000 || radius(at(.95), 1) > 2 * radius(at(.5), 1)) return;
  const d = at(.95) / 1e8 * usd, ten = 10 ** Math.floor(Math.log10(d)); alike = [1, 2, 3, 5, 10].map(n => n * ten).find(n => n > d) ?? 0;
}
/** What stands in the sand below a band. @param {number} k */
const tide = k => k ? [`The ${bands[k].first < bands[k].wave ? `${NTH[bands[k].first]} ${bands[k].wave - bands[k].first > 1 ? "to" : "and"} ` : ""}${NTH[bands[k].wave]} wave, in about ${wait(bands[k].wave)}`, ...k == 1 && alike ? [`Nearly all in ${LATER()} move less than $${many(alike)}.`] : []] : pool.count ? FIRST : ["No payment is waiting now.", "The next wave is a block. It comes in about 10 minutes and takes whoever pays until then."];
const SAND = () => [`The last ${many(waiting)} are sand`, `A grain for ${each() > 1 ? `every ${each()}` : "each"}. New ones that pay more go in front of them, so some have been here for days.`];
const LAST = () => [`The very last of ${many(pool.count)}`, `Almost nobody pays less: ${price(pool.coming[pool.coming.length - 1].feeRange[0])} for one like yours. What no block takes in two weeks is dropped, as if never sent.`];
/** Words on the sand. @param {string[]} lines @param {number} x @param {number} y @param {number} [wide] beside a thing, so many px at most */
function words(lines, x, y, wide) { const p = document.createElement("p"); if (wide) { p.className = "stop"; p.style.maxWidth = wide + "px"; } p.style.left = x + "px"; p.style.top = y + "px"; p.append(...lines.map((t, i) => { const s = document.createElement(wide && !i ? "b" : "span"); s.textContent = t; return s; })); return p; }
/** @param {HTMLElement} p */ const size = p => { marks.append(p); const r = [p.offsetWidth, p.offsetHeight]; p.remove(); return r; };

/** The single payments one comes by further down, each in its place in its wave but on bare sand, with a few words. The one that takes most room is drawn by its room, not by its amount. `sunk`: it stands behind the last block read one by one, for now. @typedef {{ i: number, id: string, sunk: boolean, k: number, r: number, w: number, h: number, slab: number[] | null, title: string, claim: string, rest: string }} Isle */
/** @type {Isle[]} */ let isles = [];
const ROOM = 1e4, WORTH = 1e4; // vB, dollars: with less than that there's nothing to stop for
/** @param {number} part of a block */ const part = part => { const n = Math.round(1 / part); return n < 2 ? "nearly a whole block" : `${["half", "a third", "a quarter", "a fifth", "a sixth", "a seventh", "an eighth", "a ninth", "a tenth", "an eleventh", "a twelfth"][n - 2] ?? `${Math.round(part * 100)}%`} of a block`; };
function settleIsles() {
  const { largest, heaviest } = pool.named, usd = Number(pool.figures.usd); isles = [];
  /** @param {{ n: number, since?: number } | undefined} it @param {string} title @param {string} claim true until a larger one comes @param {string} rest @param {number[] | null} slab */ const isle = (it, title, claim, rest, slab) => {
    const k = it ? bands.findIndex((b, k) => k && b.ids.includes(it.n)) : -1; if (!it || k < 0) return;
    if (it.since) rest += ` ${here(it.since)}.`; const r = slab ? slab[0] / 2 : radius(value[it.n], grit), [w, h] = size(words([title, claim + rest], 0, 0, Math.min(330, RIGHT - LEFT - 2 * r - 14))), wide = 2 * r + 14 + w, high = Math.max(h, slab ? slab[1] : 2 * r);
    isles.push({ i: it.n, id: pool.idOf(it.n), sunk: false, k, r, w: wide, h: high, slab, title, claim, rest });
  };
  if (largest && value[largest.n] / 1e8 * usd >= WORTH) isle(largest, `The largest in ${LATER()}`, `Its fee: ${money(fee[largest.n])}.`, "", null);
  if (heaviest && vsize[heaviest.n] >= ROOM && heaviest.n != largest?.n) isle(heaviest, `Fills ${part(vsize[heaviest.n] / 1e6)}`, "", `As much room as ${many(Math.round(vsize[heaviest.n] / USUAL))} payments like yours.`, [440, 290].map(n => n * Math.sqrt(vsize[heaviest.n] / 1e6 * unit)));
}
/** One that stands at the edge of the last block read falls behind it and comes back every few seconds, each time with another number: it stays where it lies, words and all. @param {Int32Array} sunk */
function retain(sunk) {
  for (const s of isles) {
    if (sunk.includes(s.i)) s.sunk = true; const n = Object.values(pool.named).find(({ n }) => pool.idOf(n) == s.id)?.n; if (n === undefined) continue; s.sunk = false; if (n == s.i || !AT[s.i]) continue; // (one that was gone for a while is laid like any other, without its words, which have their room only where it lay)
    const was = s.i, { ids } = bands[s.k], j = ids.indexOf(was); s.i = n; if (j >= 0) ids[j] = n; X[n] = X[was]; Y[n] = Y[was]; R[n] = R[was]; lies(n, s.k); enter(n); AT[was] = 0; if (open == was) open = n;
  }
}
/** Is it still where it was laid? @param {Isle} s */ const lain = s => AT[s.i] == s.k + 1;
/** The slab is a picture of its own, not one of the drawn stones. @param {number} i */ const slab = i => isles.some(s => s.i == i && s.slab);

/** The room of the words before the sand and after it. */
const PIT = 40; // the hollow with the very last grain, and the way to its words
const ground = () => { const wide = Math.min(330, RIGHT - LEFT); return { said: size(words(SAND(), LEFT, 0, wide))[1] + 4, after: 14 + size(words(LAST(), LEFT, 0, Math.min(330, RIGHT - LEFT - PIT)))[1] + 36 }; };
const TYPICAL = 200; // px the two isles take before they are known, so that the first wave has its size for good
/**
 * How large the stones are drawn, those of the next wave and those of the later ones, all of a wave by the same factor. The beach is as long as shore.css says before anybody is known, and stays so: a day of many payments has smaller stones, a quiet one larger ones, and neither a page of another length.
 * It goes by how many each wave takes, which is known from the first answer on. The sand makes up for the rest (strew).
 */
const MOST = 1.6; // times `unit`: with larger ones the pictures of the largest payments would be drawn out
/** @returns {[own: number, grit: number]} */
function fit() {
  const { coming } = pool, sown = partial ? coming.length > 1 && coming[coming.length - 1].blockVSize > 1e6 : waiting > 0, later = joined(coming.slice(0, sown ? -1 : undefined).map(c => c.nTx)).slice(1), line = size(words(tide(0), LEFT, 0))[1], { said, after } = ground();
  const first = [...bands[0].ids].reduce((a, i) => a + radius(value[i], unit) ** 2, 0) * GROUND / W, rest = (strip ? bands.slice(1).reduce((a, b) => a + b.ids.reduce((a, i) => a + radius(value[i], 1) ** 2, 0), 0) : later.reduce((a, b) => a + b.n, 0) * MEAN) * unit ** 2 * GROUND / W; // (after a block all are laid anew, by their true ground: half an hour without one pushes larger stones back, twice the usual; before, by the usual one, so that the first wave keeps its size when the others get known)
  settleIsles(); const bare = later.length * (33 + 22 * unit + 20) + (later.length && line - 20) + (alike && 20) + (partial ? TYPICAL + 68 * unit : isles.reduce((a, s) => a + s.h + 34 * unit, 0)) + (sown ? 24 * unit + 20 + 20 * unit ** .3 + said + after + least(coming[coming.length - 1].nTx) : H * .4);
  // the next wave ends on the first screen, at its words, however much it takes (lay.js finds the size, this is its first guess); the later ones are never larger, and smaller on a day that has many of them
  const own = Math.min(MOST, Math.sqrt(Math.max(.01, ((FOOT ? FOOT - 25 * unit : H * .86 - SHORE) - strip) / first))), round = /** @param {number} n */ n => unit * Math.round(50 * n) / 50;
  return [round(own), round(Math.min(own, Math.sqrt(Math.max(.25, (long - SHORE - strip - bare) / (first + rest)))))];
}

/** Has the beach packed, from the water inland; the page goes on meanwhile. @param {number} [from] the first band to lay, below those that lie already */
function lay(from = 0) {
  turn++; if (!from) { grit = unit; isles = []; rows = []; large = []; sand = null; said = []; loose.replaceChildren(); AT.fill(0); }
  if (!from && !partial && bands.length == 1 && bands[0].ids.reduce((a, i) => a + (radius(value[i], grit) * 2) ** 2, 0) / W < H * .3) { // few: they lie apart, as after a block, on a beach as short as that takes
    const b = bands[0]; strip = FOOT ? FOOT - 26 * unit : H * .52; Object.assign(b, { top: 0, base: strip, foot: strip + 26 * unit, grit, there: true }); for (const [i, share] of [...[...b.ids].map(i => [i, 0]), ...b.more]) { lies(i, 0); settle(i, b, share); enter(i); } end = strip + H * .3; beach.style.minHeight = "0"; return done();
  }
  compare(); let own = grit; if (!from) [own, grit] = fit(); settleIsles(); end = long - SHORE;
  const ask = bands.slice(from).map((b, k) => { const [w, h] = k + from ? size(words(tide(k + from - 1), LEFT, 0)) : [0, 0]; return { ids: b.ids, sizes: Float64Array.from(b.ids, i => value[i]), words: w + LEFT, high: h, isles: isles.filter(s => bands[s.k] == b) }; });
  const order = { turn, W, LEFT, RIGHT, unit, grit, own, most: MOST * unit, start: strip, from, floor: from ? bands[from - 1].floor : null, at: FOOT, wide: size(words(tide(0), LEFT, 0))[0] + LEFT, after: LEFT + 330, you: from || strip ? null : mine(), bands: ask }; packer().then(it => it.postMessage(order));
}
/** The ground kept for you in the next wave: at whose turn, and how much. */
function mine() { if (!me.moved) me.rate = usual(); const [w, h] = tagged(); return { j: turnFor(bands[0], me.rate), x: spot(w), w, h, far: FAR(), r: FAR() - 7 }; }
/** Its middle: as far to the side as its words allow, so that the large stones have the rest. @param {number} w */ const spot = w => Math.max(LEFT + w / 2, W * .3);
const packer = () => layer ??= /** @type {any} */ (globalThis).startWorker("tide/lay.js").then((/** @type {Worker} */ it) => { it.onmessage = packed; it.onerror = e => { it.terminate(); layer = null; failed(new Error(`The beach wasn't laid: ${e.message ?? "lay.js didn't load"}`)); }; return it; });
/** Those in the order now, who are to lie on the beach. @param {number} i */ const alive = i => SEEN[i] == looks;
/** @param {number} i @param {number} k */ function lies(i, k) { AT[i] = k + 1; RATE[i] = fee[i] / vsize[i]; LOOK[i] = tone(RATE[i], pool.seed(i)); }
let hush = false; // laid out again: painted when all of it lies
/** @param {MessageEvent} answer a wave's stones, from lay.js */ const packed = ({ data: m }) => {
  if (m.turn != turn) return; const b = bands[m.k], { ids } = b, last = m.k == bands.length - 1;
  ids.forEach((i, j) => { X[i] = m.X[j]; Y[i] = m.Y[j]; R[i] = m.R[j]; lies(i, m.k); enter(i); });
  if (m.k) bands[m.k - 1].foot = m.foot; Object.assign(b, { x: m.X, y: m.Y, top: m.k ? m.top : 0, base: m.base, floor: m.floor, grit: m.grit, there: true });
  for (const { i, k, slab } of isles) if (slab && k == m.k) { const e = document.createElement("i"); e.style.cssText = `left:${X[i] - slab[0] / 2}px;top:${Y[i] - slab[1] / 2}px;width:${slab[0]}px;height:${slab[1]}px`; loose.append(e); }
  if (!m.k) large = Array.from(ids).filter(i => R[i] > 5 * unit); for (const [i, share] of b.more) { lies(i, m.k); settle(i, b, share); enter(i); }
  if (last) { b.foot = !m.k && FOOT || Math.max(b.base + 24 * unit, m.under + 11 * unit); strew(b.foot); } if (hush) return void (last && done()); if (last) place(); else mark(); dirty(b.top - 60, last ? end : b.base + 60); if (last) done();
};
/** @type {() => void} */ let done = () => {}; /** @type {(e: Error) => void} */ let failed = () => {};
packer(); // (it loads while the queue is read)
/** The very last: one grain in a hollow of its own, as the sand's are, since its place is known and its amount isn't. @param {number} y */
const pit = y => { const e = document.createElement("b"); e.style.top = y + "px"; return e; };
/** Lays the sand out below the last stones. @param {number} foot where the words before it stand */
function strew(foot) {
  if (!waiting) { end = bands[bands.length - 1].base + H * (partial ? 1 : .4); return; }
  const { said, after } = ground(), y = foot + size(words(tide(bands.length - 1), LEFT, 0))[1] + 20 * unit ** .3, top = y + said, [h, scale] = grains(long - SHORE - top - after), e = document.createElement("div");
  e.style.cssText = `top:${top}px;height:${h}px;background-size:${SHEET * scale}px;background-position-y:${-top}px`; loose.append(e, pit(top + h + 14)); sand = { top, base: top + h, words: y, last: top + h + 14 }; end = top + h + after;
}

/** After a block the water leaves a strip of bare wet sand, and the next block takes shape on it: whoever pays most lies nearest the water. @param {number} r */
const inStrip = r => strip * (Math.max(1, r) ** -.7 * .94 + .05);
/** @param {number} y */ const rateInStrip = y => Math.min(pool.coming[0]?.feeRange.at(-1) ?? 1, Math.max(.01, (y / strip - .05) / .94) ** (-1 / .7));
/** A place for one stone at its price: the freest of a few, so that it lies on small stones and not on large ones. Beside where one was laid that pays the same, as there is bare sand and writing in between.
 * In the later waves all pay nearly the same, and most who come are pushed out of the wave before, thousands in some minutes and all to the very front: they take the ground others left, of a few places the nearest to their turn (the nearest of all leaves stripes); without any they are spread over the whole wave, not heaped on its crest. @param {number} i @param {Band} v @param {number} share how far back in it; under 0: left behind by a block, strewn over the bare sand */
function settle(i, v, share) {
  const r = R[i] = radius(value[i], v.grit), k = bands.indexOf(v), bare = k ? 0 : strip, back = v.base - v.top - bare, high = bare && (RATE[i] >= 1 || back < 1 || share < 0), peers = v.ids.length - 1, spread = k ? peers : Math.min(400, peers); let least = Infinity;
  if (k && r <= 3 * unit && v.bare.length) { const want = v.top + share * (v.base - v.top), j = Array.from({ length: 8 }, (_, t) => Math.floor(rnd(i * 31 + t) * v.bare.length)).reduce((a, b) => Math.abs(v.bare[b][1] - want) < Math.abs(v.bare[a][1] - want) ? b : a); [[X[i], Y[i]]] = v.bare.splice(j, 1); return; } v.over++;
  for (let t = 0; t < 14; t++) {
    const j = Math.round(Math.max(0, Math.min(1, share)) * (peers - spread) + rnd(i * 31 + t * 2 + 1) * spread), o = v.ids[j], x = high ? r + rnd(i * 31 + t * 2) * (W - 2 * r) : Math.min(W - r, Math.max(r, v.x[j] + (rnd(i * 31 + t * 2) - .5) * 2 * R[o])), y = share < 0 && bare ? v.top + bare * (1 - .8 * rnd(i * 31 + t * 2 + 1) ** 1.7) : high ? v.top + Math.max(r + 4, inStrip(RATE[i]) + (rnd(i * 31 + t * 2 + 1) - (back < 1 ? .9 : .5)) * (back < 1 ? 60 : 34) * unit) : v.y[j]; let over = isles.some(s => s.i == o) ? 1e6 : 0;
    for (const o of large) { const d = Math.hypot(X[o] - x, Y[o] - y) - R[o] - r; if (d < 0) over -= d; }
    for (const [l, t, z, b] of r > 5 * unit ? [...said, ...yours] : said) if (x + r > l && x - r < z && y + r > t && y - r < b) over += 1e3;
    if (over < least) { least = over; X[i] = x; Y[i] = y; } if (!over) break;
  }
  if (r > 3 * unit || high && share >= 0) large.push(i);
}

// ---------- paint ----------
/** The stones by theme: a small sheet of the wet ones first, then the sharp one, every stone at the same place of both. @type {{light?: HTMLImageElement, dark?: HTMLImageElement}} */ const atlas = {};
/** The sea's edge, the open sea and the small wave, by theme. @type {Record<string, HTMLImageElement[]>} */ const water = {};
/** @type {HTMLCanvasElement} */ let shade, /** @type {HTMLCanvasElement} */ small, dpr = 1;
/** What it's painted in: the other one only once its pictures are here, as the phone may turn dark at any moment. */ let worn = "light"; const theme = () => /** @type {"light" | "dark"} */ (worn);
/** A picture's address: its preload's where the page has one, as the server writes a version into that and another address would load it twice. @param {string} file */
const address = file => /** @type {HTMLLinkElement | null} */ (document.querySelector(`link[rel=preload][href*="/${file}"]`))?.href ?? import.meta.resolve(`./${file}`);
/** @type {Record<string, Promise<HTMLImageElement>>} */ const pictures = {};
/** One picture, asked for once, and again until it comes. @param {string} file */
const picture = file => pictures[file] ??= (async () => { for (;;) try { const im = new Image(); im.src = address(file); await im.decode(); return im; } catch (e) { console.warn(file, e); await sleep(2000); } })();
const scheme = () => night.matches ? "dark" : "light";
/** The first stones, small, as every byte before them is a wait. @returns {Promise<void>} */ async function sketch() {
  const t = scheme(); atlas[t] ??= await picture(`early-stones-${t}.webp`); if (t != scheme()) return sketch(); worn = t; grind();
}
/** All that the theme is painted with, asked for in the order it's seen. */ const palette = (t = scheme()) => ["stones", "swash", "sea", "wash"].map(n => picture(`${n}-${t}.webp`));
/** Paints the sharp stones and then the sea, each once it's here, over the small ones in the same place. When the phone has turned light or dark all of it changes at once. */
async function dress() {
  const t = scheme(), [sharp, ...sea] = palette(t); if (worn != t) await Promise.all([sharp, ...sea]);
  atlas[t] = await sharp; if (t != scheme()) return dress(); for (const s of sheets) s.soft = worn == t; worn = t; grind(); dirty(0, end);
  water[t] = await Promise.all(sea); const soft = $("sea").firstElementChild?.tagName == "I" ? await picture(`early-swash-${t}.webp`) : undefined; if (t != scheme()) return dress(); pour(soft); glaze();
}
/** Shingle of one size is never of one colour: the smallest stones, thousands of them alike, are each of one of these kinds besides: washed over with a colour so much, and so much longer than high at the same area. By light and dark; the first is the stone as drawn. Never near your orange. @type {Record<string, [colour: string, much: number, long: number][]>} */
const KINDS = {
  light: [["#000", 0, 1], ["#c79a63", .46, .84], ["#fbf7ec", .5, 1.2], ["#3b464d", .46, 1.06], ["#8a6650", .44, 1.16], ["#75867a", .42, .9]],
  dark: [["#000", 0, 1], ["#8d7760", .42, .84], ["#a9b6bf", .4, 1.2], ["#05080c", .42, 1.06], ["#6b5144", .44, 1.16], ["#5d7070", .4, .9]],
};
const WIDE = 2048, HALF = 1440, CELL = 1.375, IN = .0625; // of the sharp atlas its width and where the wet half begins (the small one is that half alone); of the small ones a cell, with its shadow, and where the stone begins in it
/** The shadow, and the small stones each with its own, so that most of the beach takes one drawing a stone. */
function grind() {
  const sheet = /** @type {HTMLImageElement} */ (atlas[theme()]), z = sheet.width / WIDE, dark = theme() == "dark", s = document.createElement("canvas"); s.width = s.height = 64; const q = /** @type {CanvasRenderingContext2D} */ (s.getContext("2d")), f = q.createRadialGradient(32, 32, 0, 32, 32, 32);
  for (const [o, a] of [[0, 1], [.62, .95], [.78, .5], [1, 0]]) f.addColorStop(o, `rgb(${dark ? "0 2 5" : "24 34 38"} / ${a * (dark ? .85 : .56)})`); q.fillStyle = f; q.fillRect(0, 0, 64, 64); shade = s;
  const c = document.createElement("canvas"); c.width = 1408; c.height = 704 + 176 * KINDS.light.length; const g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d"));
  for (const wet of [0, 1]) for (let k = 0; k < 64; k++) for (const px of [64, 32]) {
    const [x, y] = cell(px, k, wet), m = px * (IN + .5), r = px / 2.13; shadow(g, x + m, y + m, r);
    g.drawImage(sheet, (px == 64 ? k % 32 * 64 : k * 32) * z, ((px == 64 ? 1280 + (k >> 5) * 64 : 1408) + wet * (sheet.height / z - HALF)) * z, px * z, px * z, x + px * IN, y + px * IN, px, px);
  }
  // the kinds: all the small ones again, dry and wet, washed together before each gets its shadow
  const all = document.createElement("canvas"); all.width = 2048; all.height = 64; const o = /** @type {CanvasRenderingContext2D} */ (all.getContext("2d"));
  for (const [n, [colour, much, long]] of KINDS[theme()].entries()) if (n) {
    o.globalCompositeOperation = "source-over"; o.globalAlpha = 1; o.clearRect(0, 0, 2048, 64); for (const wet of [0, 1]) o.drawImage(sheet, 0, (1408 + wet * (sheet.height / z - HALF)) * z, 2048 * z, 32 * z, 0, wet * 32, 2048, 32);
    o.globalCompositeOperation = "source-atop"; o.globalAlpha = much; o.fillStyle = colour; o.fillRect(0, 0, 2048, 64);
    for (const wet of [0, 1]) for (let k = 0; k < 64; k++) { const [x, y] = cell(32, k, wet, n), m = 32 * (IN + .5), w = 32 * Math.sqrt(long), h = 32 / Math.sqrt(long); shadow(g, x + m, y + m, 32 / 2.13); g.drawImage(all, k * 32, wet * 32, 32, 32, x + m - w / 2, y + m - h / 2, w, h); }
  }
  small = c;
}
/** Of which kind one is, if it's among the smallest. @param {number} i */ const kind = i => Math.floor(rnd(pool.seed(i) + 9) * KINDS.light.length);
/** @param {number} px @param {number} k @param {number} wet @param {number} [n] of which kind, of the smallest */ const cell = (px, k, wet, n = 0) => px == 64 ? [k % 16 * 88, ((k >> 4) + wet * 4) * 88] : [k % 32 * 44, 704 + n * 176 + ((k >> 5) + wet * 2) * 44];
/** @param {CanvasRenderingContext2D} g @param {number} x @param {number} y @param {number} r */
const shadow = (g, x, y, r) => g.drawImage(shade, x - r * 1.18, y - r * 1.08, r * 2.75, r * 2.75);
/** Which drawing: its colour by what it pays, its shape by chance. @param {number} i @param {number} colours */ const drawing = (i, colours) => Math.floor(LOOK[i] * colours) * 8 + Math.floor(rnd(pool.seed(i)) * 8);
/** One stone and its shadow, on a canvas whose unit is a device pixel. @param {CanvasRenderingContext2D} g @param {number} i @param {number} x @param {number} y @param {number} r @param {boolean} wet @param {boolean} [bare] no shadow */
function stamp(g, i, x, y, r, wet, bare) {
  const d = r * 2.13;
  if (r <= 30 && !bare) { const px = r > 13 ? 64 : 32, k = drawing(i, 8), [sx, sy] = cell(px, k, +wet, px == 32 ? kind(i) : 0), s = d * CELL; return g.drawImage(small, sx, sy, px * CELL, px * CELL, x - d * (.5 + IN), y - d * (.5 + IN), s, s); }
  const s = r > 30 ? 0 : r > 13 ? 1 : 2, [px, n, row, top] = [[256, 40, 8, 0], [64, 64, 32, 1280], [32, 64, 64, 1408]][s], k = drawing(i, n / 8), sheet = /** @type {HTMLImageElement} */ (atlas[theme()]), z = sheet.width / WIDE;
  if (!bare) shadow(g, x, y, r); g.drawImage(sheet, k % row * px * z, (top + Math.floor(k / row) * px + +wet * (sheet.height / z - HALF)) * z, px * z, px * z, x - d / 2, y - d / 2, d, d);
}
/** How far down it is wet. */ const wetTo = () => bands[0].base + 12 * unit;

/** Paints 512 px of the beach, a few hundred stones at a time: the page may stop it between them. @param {number} n @param {HTMLCanvasElement} c */
function* brush(n, c) {
  const g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d")), top = n * TILE, D = dpr, wet = wetTo();
  g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, c.width, c.height);
  if (bands[0].there && wet + 48 > top) { // the wet ground
    g.save(); g.scale(D, D); g.translate(0, -top); g.beginPath(); g.moveTo(-20, top - 40); g.lineTo(W + 20, top - 40); const edge = /** @param {number} x */ x => bands[0].base + 9 * unit + reach(x, 1, unit), low = large.filter(i => AT[i] == 1 && Y[i] + R[i] + 8 * unit > edge(X[i])); // (it bends around a large stone that reaches so far)
    for (let x = W + 20; x > -26; x -= 6) g.lineTo(x, edge(x) + low.reduce((a, i) => Math.max(a, Math.abs(x - X[i]) < 3 * R[i] ? (Y[i] + R[i] + 8 * unit - edge(X[i])) * (1 + Math.cos((x - X[i]) / R[i] * Math.PI / 3)) / 2 : 0), 0));
    g.closePath(); g.fillStyle = getComputedStyle(beach).getPropertyValue("--wet"); g.fill(); g.restore();
  }
  const mine = [...new Set(rows[n])]; // (one that took another place near its old one is listed twice)
  for (let j = 0; j < mine.length; j++) { const i = mine[j]; if (!AT[i] || slab(i)) continue; stamp(g, i, X[i] * D, (Y[i] - top) * D, R[i] * D, Y[i] < wet); if (j % 100 == 99) yield; }
}
/** Every 512 px has its canvas, up to 12; on a longer beach the one farthest away is painted again further on. @type {{ c: HTMLCanvasElement, n: number, stale: boolean, soft?: boolean, next?: HTMLCanvasElement }[]} */ let sheets = [];
/** @type {{ sheet: typeof sheets[0], steps: Generator } | null} */ let job = null, spare = document.createElement("canvas"), painting = false, before = 0, down = true;
/** @param {number} n */ const off = n => { const y = scrollY - SHORE + H / 2 - (n + .5) * TILE; return Math.abs(y - (down ? -H * .5 : H * .5)); };
function follow() {
  if (scrollY != before) { down = scrollY > before; before = scrollY; }
  const have = new Set(sheets.map(s => s.n)), want = Array.from({ length: Math.ceil(end / TILE) }, (_, n) => n).filter(n => !have.has(n)).sort((a, b) => off(a) - off(b));
  for (const n of want) {
    let s; if (sheets.length < 12) { const c = document.createElement("canvas"); c.width = Math.round(W * dpr); c.height = Math.round(TILE * dpr); c.style.cssText = `width:${W}px;height:${TILE}px`; stones.append(c); sheets.push(s = { c, n: -1, stale: false }); }
    if (!s) { s = sheets.reduce((a, b) => off(b.n) > off(a.n) ? b : a); if (off(s.n) < off(n) + TILE) break; }
    if (job?.sheet == s) job = null; s.next = undefined; if (s.n >= 0) /** @type {CanvasRenderingContext2D} */ (s.c.getContext("2d")).clearRect(0, 0, s.c.width, s.c.height); s.n = n; s.stale = true; s.c.style.top = n * TILE + "px";
  }
  if (!painting && sheets.some(s => s.stale)) { painting = true; requestAnimationFrame(work); }
}
/** Paints for some ms a picture, what's in sight first and without a pause. */
function work() {
  const t = performance.now(); let s;
  for (;;) {
    if (!job) { s = sheets.filter(s => s.stale && s.n >= 0).sort((a, b) => off(a.n) - off(b.n))[0]; if (!s) { painting = false; return; } s.stale = false; if (spare.width != s.c.width || spare.height != s.c.height) Object.assign(spare, { width: s.c.width, height: s.c.height }); job = { sheet: s, steps: brush(s.n, spare) }; }
    if (job.steps.next().done) { const { sheet } = job, was = sheet.c; job = null; if ((sheet.soft || sheet.next) && Math.abs(scrollY - SHORE - sheet.n * TILE + (H - TILE) / 2) < (H + TILE) / 2) { melt(sheet, spare); spare = document.createElement("canvas"); } else { spare.style.cssText = was.style.cssText; was.replaceWith(spare); sheet.c = spare; spare = was; sheet.next = undefined; } sheet.soft = false; } // (what's in sight is never seen half painted)
    if (performance.now() - t > 5) return requestAnimationFrame(work);
  }
}
/** What a canvas shows gives way to what's painted on `sharp`, in half a second, or as many pictures as that takes while the large ones are unpacked, mixed in the canvas itself: of two that fade over each other the sand would show through, and what adds them up (plus-lighter) adds the sand too in WebKit. Another one that comes meanwhile goes on from the mix. @param {{ c: HTMLCanvasElement, next?: HTMLCanvasElement, foam?: HTMLElement }} at `foam`: comes with it @param {HTMLCanvasElement} sharp */
function melt(at, sharp) {
  const g = /** @type {CanvasRenderingContext2D} */ (at.c.getContext("2d")); let last = performance.now(), mixed = 0; at.next = sharp;
  const step = () => {
    if (at.next != sharp) return; const now = performance.now(), t = Math.min(1, mixed + Math.min(50, now - last) / 500), part = (t - mixed) / (1 - mixed); last = now; mixed = t; if (at.foam) at.foam.style.opacity = String(t); g.save(); g.setTransform(1, 0, 0, 1, 0, 0); g.globalAlpha = part; g.fillStyle = "#000";
    g.globalCompositeOperation = "destination-out"; g.fillRect(0, 0, sharp.width, sharp.height); g.globalCompositeOperation = "lighter"; g.drawImage(sharp, 0, 0); g.restore(); if (t < 1) requestAnimationFrame(step); else at.next = undefined;
  }; requestAnimationFrame(step);
}
/** @param {number} from @param {number} to */ function dirty(from, to) { for (const s of sheets) if (s.n >= 0 && (s.n + 1) * TILE > from && s.n * TILE < to) { s.stale = true; if (job?.sheet == s) job = null; } follow(); }
/** The next picture first. */ const breath = () => new Promise(requestAnimationFrame);
const painted = async () => { while (painting) await new Promise(requestAnimationFrame); };
addEventListener("scroll", follow, { passive: true });
/** What Safari shows behind its bars past the page's ends is the root's colour: sea at the top, sand at the foot. */ addEventListener("scroll", () => document.documentElement.classList.toggle("ashore", scrollY > SHORE), { passive: true });
/** WebKit can empty every canvas of a page that waits, and says nothing: then all is painted again. */
function lost() { if (shade && !/** @type {CanvasRenderingContext2D} */ (shade.getContext("2d")).getImageData(32, 32, 1, 1).data[3]) { grind(); pour(); dirty(0, end); } }
document.addEventListener("visibilitychange", lost); addEventListener("pageshow", lost);
let met = 0; // when a hand was last here. The answer waits for the graphics chip, up to 0.2 s seen when that is busy: so a page in use isn't asked, only one left alone for a minute, and once the finger is up or the scroll over
for (const e of ["pointerup", "scrollend", "keyup"]) document.addEventListener(e, () => { const now = performance.now(), waited = now - met > 6e4; met = now; if (waited) lost(); });

/** The sheet of water, painted once and only moved after that. Its place is known before its pictures are: the small one stands there until then. @param {HTMLImageElement} [soft] that one, to give way to it */
function pour(soft) {
  const h = H + 380; sea.style.height = h + "px"; sea.style.top = SHORE + 26 - h + "px"; if (!water[theme()]) return;
  const [swash, open] = water[theme()], D = Math.min(devicePixelRatio, 2), slide = W > 700 ? 0 : -250;
  /** @param {HTMLElement} at @param {number} h @param {(g: CanvasRenderingContext2D) => void} draw */
  const sheet = (at, h, draw) => { const c = document.createElement("canvas"); c.width = Math.round(W * D); c.height = Math.round(h * D); c.style.cssText = `width:${W}px;height:${h}px`; const g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d")); g.scale(D, D); draw(g); if (!soft) return at.replaceChildren(c); const first = /** @type {HTMLCanvasElement} */ (c.cloneNode()), f = /** @type {CanvasRenderingContext2D} */ (first.getContext("2d")); f.scale(D, D); for (let x = slide; x < W; x += 1200) f.drawImage(soft, x, h - 300, 1200, 300); at.replaceChildren(first); melt({ c: first, foam: wash }, c); }; // (the soft one has the small wave painted in)
  sheet(sea, h, g => { for (let x = slide; x < W; x += 1200) { g.drawImage(swash, x, h - 300, 1200, 300); g.drawImage(open, 0, 0, open.width, open.height / 2, x, h - 600, 1200, 300.5); for (let y = h - 1200; y > -600; y -= 600) g.drawImage(open, x, y, 1200, 600.5); } });
  wash.dataset.high = "";
}

/** The small wave's sheet: as long as its way, so that it always hangs on the sea. */
function glaze() {
  if (!water[theme()]) return; const D = Math.min(devicePixelRatio, 2) * .75, h = Math.ceil(bands[0].base + 80), thin = water[theme()][2]; if (wash.dataset.high == h + theme() + W) return; wash.dataset.high = h + theme() + W;
  const c = document.createElement("canvas"); c.width = Math.round(W * D); c.height = Math.round(h * D); c.style.cssText = `width:${W}px;height:${h}px`; const g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d")); g.scale(D, D);
  for (let x = W > 700 ? 0 : -430; x < W; x += 1200) { g.drawImage(thin, x, h - 420, 1200, 420); if (h > 420) g.drawImage(thin, 0, 0, thin.width, 8, x, 0, 1200, h - 419.5); } wash.replaceChildren(c); wash.style.top = SHORE - h + 6 + "px"; wash.style.height = h + "px";
}

/** Lays all of it out. @param {boolean} [quietly] seen only when all of it lies there */
async function build(quietly) {
  beach.style.minHeight = ""; long = parseFloat(getComputedStyle(beach).minHeight);
  W = beach.clientWidth; H = tall.clientHeight; const { paddingLeft, paddingRight } = getComputedStyle(tall); LEFT = parseFloat(paddingLeft); RIGHT = W - parseFloat(paddingRight); unit = Math.sqrt(W * H) / 536; SHORE = line.offsetTop + line.offsetHeight + (W > H ? 58 : 66); FOOT = parseFloat(getComputedStyle(marks).paddingTop) - SHORE; if (FOOT < 80 * unit) FOOT = 0; dpr = Math.min(devicePixelRatio, 3);
  hush = !!quietly; if (!quietly) { sheets = []; job = null; stones.replaceChildren(); } const all = laid(); if (!quietly) { pour(); place(); } await all; place(); glaze(); if (quietly) dirty(0, end); else follow();
}
/** @param {number} [from] */ const laid = from => new Promise((r, no) => { done = () => r(0); failed = no; lay(from); });
/** The later waves, once they're read, below the next one, of which nothing moves: whoever came into it or left it meanwhile does so with the next small wave. */
async function extend() { share(1); hush = false; await laid(1); }
/** Puts the beach where its first stone meets the water */
function place() { beach.style.height = SHORE + end + "px"; for (const e of [loose, stones, marks, drops]) e.style.top = SHORE + "px"; mark(); }
function mark() {
  if (!FOOT && !bands[0].there) return; // (its words have no place before it)
  /** @param {string[]} t @param {number} y */ const low = (t, y, x = LEFT) => { const p = words(t, x, y, Math.min(330, RIGHT - x)); p.classList.add("low"); return p; };
  for (const [j, e] of [...loose.querySelectorAll("i")].entries()) e.hidden = !lain(isles.filter(s => s.slab)[j]);
  marks.replaceChildren(...isles.filter(s => bands[s.k].there && lain(s)).map(s => words([s.title, ((value[pool.named.largest?.n ?? s.i] > value[s.i] ? "" : s.claim) + s.rest).trim()].filter(Boolean), X[s.i] + s.r + 14, Y[s.i], s.w - 2 * s.r - 14)), ...bands.flatMap((b, k) => !k || bands[k + 1]?.there || k == bands.length - 1 && sand ? [words(tide(k), LEFT, !k && FOOT || b.foot)] : []), ...sand ? [low(SAND(), sand.words), low(LAST(), sand.last, LEFT + PIT)] : []);
  const o = marks.getBoundingClientRect(); said = [...marks.children].map(p => { const r = p.getBoundingClientRect(); return [r.left, r.top - o.top, r.right, r.bottom - o.top]; });
}
/** @type {number[][]} */ let said = []; // the ground of all words: left, top, right, bottom

// ---------- you ----------
const me = { x: 0, y: 0, rate: 0, moved: false, there: true };
/** Whose wave takes what lies there: past the edge of one it is the next one's. @param {number} y */ const bandAt = y => Math.max(0, bands.findLastIndex((b, k) => b.there && k > 0 && y > bands[k - 1].base + 24 * unit));
/** @param {number} y */ const onSand = y => !!sand && y > bands[bands.length - 1].base + 20 * unit;
/** The place in its band's order of who lies there: each lies below the one before, but for a few px. @param {Band} b @param {number} y */
function turnAt(b, y) { const { ids } = b; let a = 0, z = ids.length - 1; while (a < z) { const m = a + z >> 1; if (Y[ids[m]] < y) a = m + 1; else z = m; } return a; }
/** What it costs to stand there: the middle of five, as one of them may be pulled along by another that pays for it. @param {Band} b @param {number} j */
const around = (b, j) => { const five = [...b.ids.subarray(Math.max(0, j - 2), j + 3)].map(i => fee[i] / vsize[i]).sort((p, q) => p - q); return five[five.length >> 1] ?? usual(); };
/** Whose turn is that of one who pays so much. @param {Band} b @param {number} r */ const turnFor = (b, r) => { const last = Math.max(0, b.ids.length - 1); let j = 0; while (j < last && around(b, j) > r) j += 4; return Math.min(j, last); };
/** How far down in vB one is on the sand, the nearest and the farthest known. @param {number} y */
function depthAt(y) { const [from, to] = sands(), s = /** @type {NonNullable<typeof sand>} */ (sand); return from + Math.min(1, Math.max(0, (y - s.top) / (s.base - s.top))) * (to - from); }
const sands = () => { const { coming, ends } = pool, from = coming.slice(0, ends.length).reduce((a, c) => a + c.blockVSize, 0); return [from, from + (coming.at(-1)?.blockVSize ?? 0)]; };
/** What is paid so far down. @param {number} v in vB */ function paidAt(v) { let sum = 0; const rates = pool.figures.rates ?? []; for (const [r, size] of rates) if ((sum += size) >= v) return r; return rates.at(-1)?.[0] ?? .1; }
/** What a place on the beach costs. @param {number} y */ const rateAt = y => { if (strip && y < strip) return rateInStrip(y); if (onSand(y)) return paidAt(depthAt(y)); const b = bands[bandAt(y)]; return around(b, turnAt(b, y)); };
/** Where one lies who pays so much. @param {number} r */
function placeOf(r) {
  if (strip && inStrip(r) < strip * .985) return Math.min(strip - 40 * unit, inStrip(r));
  for (const b of bands) if (b.there && b.ids.length && (around(b, b.ids.length - 1) <= r || !sand && b == bands[bands.length - 1])) return Math.max(24 * unit, Math.min(b.base - 30 * unit, Y[b.ids[turnFor(b, r)]]));
  if (!sand) return Math.max(24 * unit, bands[0].base - 40 * unit); let v = 0; for (const [q, size] of pool.figures.rates ?? []) { if (q < r) break; v += size; } return onSandAt(v);
}
/** @param {number} v in vB */ const onSandAt = v => { const [from, to] = sands(), s = /** @type {NonNullable<typeof sand>} */ (sand); return s.top + 12 + Math.min(1, Math.max(0, (v - from) / (to - from || 1))) * (s.base - s.top - 24); };
/** How many blocks' worth lies in front. @param {number} y */ const deep = y => { if (strip && y < strip) return 0; if (onSand(y)) return depthAt(y) / 1e6; const b = bands[bandAt(y)]; return DEEP[b.ids[turnAt(b, y)]] || 0; };
/** When one goes who lies there. @param {number} y */ const goes = y => onSand(y) ? "this can take days" : `the ${NTH[bands[bandAt(y)].wave]} wave`;
/** @param {number} r */ const price = r => money(Math.ceil(ceilRate(r) * USUAL - 1e-9));
/** How far below your middle they begin. */ const FAR = () => 19 * Math.sqrt(unit) + 7;
/** The ground of your stone and of your words, while you're there: left, top, right, bottom; large stones that come lie clear of both. @type {number[][]} */ let yours = [];
/** Writes them. @returns {[w: number, h: number]} */ function tagged() { const t = me.moved ? `${Up(price(me.rate))}, ${goes(me.y)}` : `A fee of ${price(me.rate)} puts you here`, s = /** @type {HTMLElement} */ (you.lastElementChild); you.hidden = !me.there; if (s.textContent != t) s.textContent = t; return [s.offsetWidth, s.offsetHeight]; }
function show(anim = 0) {
  const [w, h] = tagged(), y = me.y + SHORE; you.style.transform = `translate(${me.x}px, ${y}px)`;
  you.style.setProperty("--size", 38 * Math.sqrt(unit) + "px");
  const [left, top] = beside_(w, h); you.style.setProperty("--lean", left + "px"); you.style.setProperty("--drop", top + "px"); const far = FAR(); yours = me.there ? [[me.x - far, me.y - far, me.x + far, me.y + far], [me.x + left, me.y + top, me.x + left + w, me.y + top + h]] : []; apart();
  if (anim && !still.matches) you.animate([{ transform: you.dataset.from }, { transform: you.style.transform }], { duration: anim, easing: "cubic-bezier(.3, 0, .1, 1)" }); you.dataset.from = you.style.transform;
}
/** From where a card of so much width lies that wants to begin at `x`: its paper a little nearer the sides than what is written on it. @param {number} x @param {number} w */ const card = (x, w) => Math.min(RIGHT + 6 - w, Math.max(LEFT - 6, x));
/** Where your words stand, from your middle: below you, else above or beside you, wherever they cover no large stone and no other words, and how much of those they still cover. While you're moved they stay below. @param {number} w @param {number} h @param {number} [x0] if you stood there @returns {number[]} */
function beside_(w, h, x0 = me.x) {
  const far = FAR(), within = /** @param {number} x */ x => card(x, w) - x0, spots = [far, -far - h, far + h / 2, -far - h * 1.5].flatMap(y => [.5, .8, .2, .65, .35, .95, .05].map(part => [within(x0 - w * part), y])).concat([far, -far - w].filter(x => Math.abs(within(x0 + x) - x) < 1).flatMap(x => [[x, -h / 2], [x, -h], [x, 0]])); if (held) return [...spots[0], 0];
  const stones = [...new Set([-1, 0, 1].flatMap(d => rows[Math.floor(me.y / TILE) + d] ?? []))].filter(i => AT[i] && R[i] > 7 * unit).map(i => [X[i] - R[i], Y[i] - R[i], X[i] + R[i], Y[i] + R[i], (R[i] / (7 * unit)) ** 2]), all = [...stones, ...said.map(p => [...p, 4])];
  const covers = /** @param {number[]} at */ ([x, y]) => all.reduce((a, [l, t, r, b, much]) => a + much * Math.max(0, Math.min(r, x0 + x + w) - Math.max(l, x0 + x)) * Math.max(0, Math.min(b, me.y + y + h) - Math.max(t, me.y + y)), 0);
  return spots.map(at => [...at, covers(at)]).reduce((a, b) => b[2] < a[2] ? b : a);
}
/** Your words step aside for a card that lies over them. */
function apart() {
  const s = /** @type {HTMLElement} */ (you.lastElementChild), p = one.querySelector("p"); if (one.hidden || !p || you.hidden) { s.style.visibility = ""; return; }
  const a = s.getBoundingClientRect(), b = p.getBoundingClientRect(); s.style.visibility = a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom ? "hidden" : "";
}
/** @param {number} x @param {number} y in the beach @param {number} [anim] @param {number} [r] the rate it was said to cost */
function move(x, y, anim, r) { me.x = Math.min(RIGHT + 2, Math.max(LEFT - 2, x)); me.y = Math.min(end - 40, Math.max(14, y)); me.rate = r ?? rateAt(me.y); me.moved = true; show(anim); }
/** The place in the next block that costs what the first line says. @param {boolean} [stay] no further along the water than it takes to lie free */
function stand(stay) {
  me.rate = usual(); me.moved = false; me.there = true; me.y = placeOf(me.rate);
  /** How much it hides there of those the packing keeps from under it (lay.js), about, in px². @param {number} x */
  const hides = x => large.reduce((a, o) => R[o] > 6 * unit ? a + R[o] * Math.max(0, R[o] + FAR() - 7 - Math.hypot(X[o] - x, Y[o] - me.y)) : a, 0);
  const read = open >= 0 ? X[open] : NaN, words = tagged(); if (stay && !hides(me.x)) return;
  const at = stay ? me.x : spot(words[0]), places = [at, ...Array.from({ length: 37 }, (_, n) => (.14 + n * .02) * W).sort((a, b) => Math.abs(a - at) - Math.abs(b - at))].filter(x => x > LEFT && x < RIGHT - 18), clear = places.filter(x => !(Math.abs(x - read) < Math.min(190, W * .42))); // clear of an open card, where the beach is wide enough for both
  let least = Infinity; for (const x of clear.length ? clear : places) { const own = hides(x); if (own >= least - 3) continue; const all = own + beside_(...words, x)[2]; if (all < least - 3) { least = all; me.x = x; } } // (its words' places are tried only where it could hide less itself)
}
/** @type {{dx:number, dy:number, cy:number, from:number, far:boolean, x:number} | null} */ let held = null;
you.onpointerdown = e => { close(); you.setPointerCapture(e.pointerId); you.classList.add("held"); held = { dx: me.x - e.pageX, dy: me.y - e.pageY, cy: e.clientY, from: e.clientY, x: e.clientX, far: false }; edge(); };
you.onpointermove = e => { if (!held) return; held.cy = e.clientY; if (Math.hypot(e.clientX - held.x, e.clientY - held.from) > 6) held.far = true; if (held.far) move(e.pageX + held.dx, e.pageY + held.dy); };
you.onpointerup = you.onpointercancel = () => { const h = held; held = null; you.classList.remove("held"); if (h?.far) show(); else if (h) odds(); };
you.onkeydown = e => { const s = { ArrowUp: -12, ArrowDown: 12, PageUp: -H / 2, PageDown: H / 2 }[e.key]; if (s) { e.preventDefault(); close(); move(me.x, me.y + s); you.scrollIntoView({ block: "nearest" }); } if (e.key == "Enter" || e.key == " ") { e.preventDefault(); odds(); } };
/** While you're pulled towards an edge of the screen the beach goes on under you. */
function edge() {
  if (!held) return; const low = held.cy - (innerHeight - 90), high = 90 - held.cy, pull = held.cy - held.from, d = low > 0 && pull > 8 ? low ** 1.4 / 12 : high > 0 && pull < -8 ? -(high ** 1.4) / 12 : 0, was = scrollY;
  if (d) { scrollBy(0, d); if (scrollY != was) move(me.x, me.y + scrollY - was); } requestAnimationFrame(edge);
}

// ---------- one touched ----------
let open = -1;
function close() { one.hidden = true; open = -1; apart(); }
beach.onclick = e => {
  const t = /** @type {HTMLElement} */ (e.target); if (busy && !dry || t.closest("#you, #one, header")) return;
  const x = e.pageX, y = e.pageY - SHORE, n = Math.floor(y / TILE); let best = 14, hit = -1;
  for (const i of new Set([n - 1, n, n + 1].flatMap(n => rows[n] ?? []))) { if (!AT[i]) continue; const d = Math.hypot(X[i] - x, Y[i] - y) - R[i]; if (d < best) best = d, hit = i; }
  if (hit < 0 && sand && y > sand.top && y < sand.base) return open == -3 ? close() : grain(x, y);
  if (hit < 0 || hit == open) return close(); pick(hit);
};
addEventListener("keydown", e => { if (e.key == "Escape") { close(); seek(false); } });
/** Words on paper beside a place. @param {number} x @param {number} y @param {number} r @param {(Node | string)[]} lines @param {HTMLElement} [thing] lies at the place itself */
function paper(x, y, r, lines, thing) {
  const p = document.createElement("p"); p.append(...lines.flatMap((l, i) => i && typeof l == "string" && typeof lines[i - 1] == "string" ? [document.createElement("br"), l] : [l])); one.replaceChildren(...thing ? [thing] : [], p); one.hidden = false;
  one.style.left = x + "px"; one.style.top = y + SHORE + "px"; const w = p.offsetWidth, h = p.offsetHeight, top = y + SHORE - scrollY, left = card(x - w / 2, w), over = me.x > left - 20 && me.x < left + w + 20 ? me.y - y : 0; // where you are, if the card could lie on you
  const below = top < H * .55 ? !(over > r - 14 && over < r + h + 30 && top - r - h > 20) : over < -r + 14 && over > -r - h - 30 && top + r + h + 20 < H;
  p.style.left = left - x + "px"; p.style.top = (below ? r + 10 : -r - 10 - h) + "px"; apart(); if (!still.matches) p.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 160, delay: 60, fill: "backwards" });
}
/** @param {string} text */ const bold = text => { const b = document.createElement("b"); b.textContent = text; return b; };
/** The sand touched: what those there pay, whom the server only counts. @param {number} x @param {number} y */
function grain(x, y) { const there = rateAt(y); close(); open = -3; paper(x, y, 6, [bold(`One of ${many(waiting)}`), `Here they pay ${rateNum(ceilRate(there))} sat/vB`, "This can take days", beside(x, y, 0, there)]); one.classList.remove("lit"); }
/** @param {number} x @param {number} y @param {number} r @param {number} there the rate */
function beside(x, y, r, there) { const go = document.createElement("button"); go.textContent = `Go next to it for ${price(there)}`; go.onclick = () => { close(); me.there ||= (me.y = y, me.x = x, true); move(x + (x > W / 2 ? -1 : 1) * (r + 20), y, 620, there); }; return go; }
/** The touched stone comes up from the beach, large enough to look at, with what its payment is. @param {number} i @param {boolean} [sought] @param {string} [news] */
function pick(i, sought, news) {
  open = i; const b = bands[AT[i] - 1], nth = pool.ends.findIndex(e => POS[i] < e), wave = nth < 0 ? b.wave : nth, back = onSand(Y[i]), rock = isles.find(s => s.i == i)?.slab, r = rock ? rock[1] / 2 : Math.max(R[i] * 1.12, 27 * Math.sqrt(unit)), D = Math.min(devicePixelRatio, 3), c = document.createElement("canvas"), z = r * 3; c.width = c.height = z * D; c.style.cssText = `width:${z}px;height:${z}px;margin:${-z / 2}px`;
  const g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d")), [colour, much, long] = KINDS[theme()][R[i] * dpr > 13 ? 0 : kind(i)]; // (as it lies there: the smallest washed and stretched, stamp)
  g.save(); g.translate(z * D / 2, z * D / 2); g.scale(Math.sqrt(long), 1 / Math.sqrt(long)); stamp(g, i, 0, 0, r * D, Y[i] < wetTo(), true); g.restore();
  g.globalCompositeOperation = "source-atop"; g.globalAlpha = much; g.fillStyle = colour; g.fillRect(0, 0, c.width, c.height); g.globalCompositeOperation = "destination-over"; g.globalAlpha = .75; shadow(g, z * D / 2 + 1.5 * D, z * D / 2 + 3 * D, r * D);
  const came = document.createElement("span"); came.style.display = "block"; came.textContent = `Came ${SINCE[i] ? ago(SINCE[i]) : "10 hours ago"}`; if (!SINCE[i]) { came.style.visibility = "hidden"; pool.since(i).catch(() => undefined).then(at => { if (at) { came.textContent = `Came ${ago(at)}`; came.style.visibility = ""; } }); } // (its line's room is there before the answer)
  const j = b.ids.indexOf(i), there = back || j < 0 ? rateAt(Y[i]) : around(b, j), room = vsize[i] / USUAL;
  paper(X[i], Y[i], r, [moved(i), ...news ? [news] : [], ...sought ? [back ? "Far back: this can take days" : `Goes with the ${NTH[wave]} wave, in about ${wait(wave)}`] : [], room >= 1.15 ? `Takes ${room < 10 ? room.toFixed(1).replace(".0", "") : many(Math.round(room))} times your room in the block` : room > .87 ? "Takes as much room in the block as yours" : "Takes less room in the block than yours", `Pays ${money(fee[i])}, yours ${price(me.rate)}`, POS[i] ? `About ${many(POS[i])} payments go before it` : "No payment goes before it", came, beside(X[i], Y[i], R[i], there)], rock ? undefined : c); one.classList.toggle("lit", !!sought);
  if (!rock && !still.matches) c.animate([{ transform: `scale(${R[i] / r})` }, { transform: "scale(1)" }], { duration: 260, easing: "cubic-bezier(.2, .8, .2, 1)" });
}
/** @param {number} p */ const often = p => p < 1 / 12 ? "hardly ever" : (([n, of]) => `${n} ${n == 1 ? "time" : "times"} in ${of}`)([[1, 10], [1, 5], [1, 3], [1, 2], [2, 3], [3, 4], [4, 5], [6, 7], [9, 10], [19, 20]].reduce((a, b) => Math.abs(b[0] / b[1] - p) < Math.abs(a[0] / a[1] - p) ? b : a));
/** Your own stone touched: what it pays and how often that is enough. */
function odds() {
  const sure = pool.quote(me.rate, deep(me.y) * 1e6); if (!sure) return;
  const t = document.createElement("table"); t.append(...(deep(me.y) < 2 ? [[10, "10 minutes"], [30, "half an hour"], [60, "an hour"]] : [[60, "an hour"], [1440, "a day"], [4320, "3 days"]]).map(([m, w]) => { const r = t.insertRow(); r.insertCell().textContent = `Within ${w}`; r.insertCell().textContent = often(sure.share(+m * 60)); return r; }));
  open = -2; paper(me.x, me.y, 22 * Math.sqrt(unit), [bold(`${Up(price(me.rate))}, ${goes(me.y)}`), t]);
}

// ---------- find a payment ----------
const [seekButton, field] = /** @type {[HTMLButtonElement, HTMLInputElement]} */ ([...find.children]);
/** @param {boolean} on */ function seek(on) { find.classList.toggle("on", on); seekButton.setAttribute("aria-expanded", String(on)); field.disabled = !on; field.setCustomValidity(""); if (on) { close(); field.value = ""; field.focus({ preventScroll: true }); } }
seekButton.onclick = () => seek(!find.classList.contains("on"));
field.oninput = async () => {
  field.setCustomValidity(""); const id = field.value.trim().toLowerCase(); if (!/^[0-9a-f]{64}$/.test(id)) return;
  const left = () => field.disabled || field.value.trim().toLowerCase() != id, unlaid = () => partial || busy && !dry; // closed, or another asked for; the beach not there, or being laid out
  while (unlaid() && pool.state != "silent") { await sleep(200); if (left()) return; }
  const answer = await pool.find(id).catch(() => null), { n, state } = answer ?? {}; if (left()) return;
  if (state != "waiting" || unlaid()) { field.setCustomValidity(!answer || state == "waiting" ? "Our server doesn’t answer. Try again." : answer.block ? `It’s in block ${many(answer.block.height)} already.` : state == "replaced" ? "It was replaced by another that pays more." : state == "gone" ? "It isn’t waiting any more: it was dropped." : "It isn’t waiting here. Is the ID right?"); return void field.reportValidity(); }
  seek(false); /** @param {number} y */ const see = y => scrollTo(0, Math.max(0, y + SHORE - H * .45));
  if (n !== undefined && AT[n]) { see(Y[n]); return pick(n, true); }
  // known, and not on the beach: far back in the sand, or so new that no wave has brought it yet
  const rate = answer?.rate ?? .1, ahead = answer?.ahead ?? NaN, far = sand && ahead >= sands()[0], y = far ? onSandAt(ahead) : placeOf(rate); let k = 0, v = 0; for (const { blockVSize } of pool.coming.slice(0, -1)) if ((v += blockVSize) <= ahead) k++;
  see(y); close(); open = -3; paper(W * .5, y, 6, [bold(far ? "It’s here in the sand" : "It’s waiting here"), `Pays ${rateNum(Math.round(rate * 100) / 100)} sat/vB`, ...far ? ["Far back: this can take days"] : ahead >= 0 ? [`Goes with the ${NTH[k]} wave, in about ${wait(k)}`] : []]);
};

// ---------- time ----------
/** Compares the beach with who waits now: who left is taken off, who came or moved into another wave gets a place. A few near a wave's edge stay where they are, else they'd go back and forth. @returns {[come: number[], tiles: number[]]} to be put down, and the places to be painted again */
function gather() {
  const { order, ends } = pool, come = /** @type {number[]} */ ([]), /** @type {[number, number, number][]} */ news = [], from = /** @type {number[]} */ ([]);
  bands.forEach((b, k) => { const a = ends[b.first - 1] ?? 0, z = k == bands.length - 1 ? order.length : ends[Math.min(b.wave, ends.length - 1)] ?? 0, slack = (z - a) * .02; for (let p = Math.min(a, order.length); p < z; p++) { const i = order[p]; if (AT[i] == k + 1 || AT[i] && (p - a < slack || z - p < slack || k && isles.some(s => s.i == i))) continue; news.push([i, k, (p - a) / (z - a)]); } });
  /** Its ground is free for others, in the later waves (settle): a large one's for as many small ones as lie on it. @param {number} i */
  const off = i => { const b = bands[AT[i] - 1], n = AT[i] == 1 || slab(i) ? 0 : Math.max(1, Math.round((R[i] / (1.9 * grit)) ** 2 * .8)); for (let m = 0; m < n; m++) { const d = R[i] * Math.sqrt(m / n); b.bare.push([X[i] + d * Math.cos(m * 2.4), Y[i] + d * Math.sin(m * 2.4)]); } from.push(Y[i]); AT[i] = 0; };
  bands.forEach((b, k) => { for (const i of [...b.ids, ...b.more.map(m => m[0])]) if (AT[i] == k + 1 && !alive(i) && !isles.some(s => s.sunk && s.i == i)) off(i); });
  /** Where one lies who belongs in a wave: there, or, as a later one may be a few heavy payments and take hundreds of light ones, in the nearest later one with room: bare ground, or fewer than half as many over its stones as it has. @param {number} k */
  const roomy = k => k ? bands.map((_, j) => j).filter(j => j && bands[j].there && (bands[j].bare.length || bands[j].over < bands[j].ids.length / 2)).sort((a, b) => Math.abs(a - k) - Math.abs(b - k))[0] ?? k : 0;
  // the last wave first, so that whoever leaves a wave makes room for those pushed into it; in a later wave without room one stays where it lies, at the end of the wave before, until the next block
  for (const [i, k, share] of news.sort((a, b) => b[1] - a[1])) { if (!bands[k].there || AT[i] > 1 && !bands[k].bare.length) continue; const to = roomy(k), b = bands[to]; if (AT[i]) off(i); b.more.push([i, share]); lies(i, to); settle(i, b, share); come.push(i); }
  bands.forEach((b, k) => { b.more = b.more.filter(([i]) => AT[i] == k + 1); });
  mark(); return [come, from];
}
/** @param {number} i */
function put(i) {
  if (!AT[i]) return; enter(i); for (const s of sheets) if (s.n >= 0 && !s.stale && (s.n + 1) * TILE > Y[i] - 2 * R[i] && s.n * TILE < Y[i] + 2 * R[i]) { const g = /** @type {CanvasRenderingContext2D} */ (s.c.getContext("2d")), x = X[i] * dpr, y = (Y[i] - s.n * TILE) * dpr; stamp(g, i, x, y, R[i] * dpr, Y[i] < wetTo()); if (job?.sheet == s || s.next) { s.stale = true; follow(); } }
}
const UP = 3000, BACK = 4800, REST = 5000, risen = /** @param {number} p */ p => 1 - (1 - p) ** 2.2, RISE = `linear(${Array.from({ length: 25 }, (_, i) => risen(i / 24).toFixed(4))})`; // how a small wave runs up: fast, then slower and slower
/** One small wave up to the tide line: it keeps the stones wet, and what came in meanwhile lies there once its foam has passed. @param {boolean} [you_] it brings you too */
async function ripple(you_) {
  stirred = false; const [now, off] = gather(), clean = () => { for (const y of off) dirty(y - 40, y + 40); }; const way = bands[0].base + 9 * unit; if (you_) { stand(); show(); priced(); }
  if (still.matches || document.hidden || scrollY > way + SHORE || !water[theme()]) { clean(); now.forEach(put); return show(); }
  setTimeout(clean, UP * .8); glaze(); const run = wash.animate([{ transform: "none", opacity: 1, easing: RISE }, { transform: `translateY(${way}px)`, opacity: 1, offset: UP / (UP + BACK), easing: "cubic-bezier(.5, 0, .8, .7)" }, { transform: "none", opacity: .15 }], UP + BACK);
  /** When the foam has come as far as a place, ms. @param {number} y */ const when = y => Math.max(120, UP * (1 - Math.max(0, 1 - (y + 10) / way) ** (1 / 2.2)));
  for (const i of now) {
    const at = when(Y[i]); if (R[i] < 7 * unit) { setTimeout(put, at, i); continue; } // small ones lie there when the lip has passed; a large one is seen coming
    const r = R[i], D = Math.min(devicePixelRatio, 3), z = r * 3, c = document.createElement("canvas"); c.width = c.height = Math.ceil(z * D); c.style.cssText = `width:${z}px;height:${z}px`; const g = /** @type {CanvasRenderingContext2D} */ (c.getContext("2d")); stamp(g, i, c.width / 2, c.width / 2, r * D, true); drops.append(c);
    bring(c, X[i] - z / 2, -z, Y[i] - z / 2, at).then(() => { put(i); c.remove(); });
  }
  setTimeout(show, UP); if (you_) { bring(you, me.x, SHORE - 10, me.y + SHORE, when(me.y)); you.animate([{ opacity: 0 }, { opacity: 0, offset: .55 }, { opacity: 1 }], { duration: Math.max(260, when(60)) }); } await run.finished;
}
/** Carried in by a small wave's foam, at its own pace. @param {HTMLElement} e @param {number} x @param {number} from @param {number} to @param {number} at when the foam has come so far, ms */
const bring = (e, x, from, to, at) => e.animate(Array.from({ length: 13 }, (_, j) => { const q = risen(at / UP * j / 12) / risen(at / UP); return { transform: `translate(${x - 16 * (1 - q)}px, ${from + (to - from) * q}px)` }; }), { duration: at, fill: "backwards" }).finished;
async function lap() { for (;;) { await sleep(REST); if (!busy && stirred && document.documentElement.dataset.ready) await ripple(); } }

const usual = () => ceilRate(pool.figures.fees?.fastestFee ?? 1);
/** The first line: what a usual payment costs now, as on every page. */
function priced() {
  const { usd, fees } = pool.figures; if (!usd || !fees) return;
  const p = money(Math.round(usualFee(fees) * 1e8)), at = new Date(pool.heard).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  say(pool.state == "silent" ? pool.node ? `Our server’s Bitcoin node is silent. These waited at ${at}` : `No answer from our server since ${at}` : `${p.startsWith("under") ? Up(p) : `About ${p}`} gets you into the next block`); costs();
}
/** @param {string} t */ const say = t => { if (line.textContent != t) line.textContent = t; };
/** The figures in the words below the beach. */
function costs() { const r = usual(); for (const [id, t] of [["rate", rateNum(r)], ["whole", Number.isInteger(r) ? ", a whole number that any wallet takes" : `, or ${Math.ceil(r)} if it takes only whole numbers`], ["extra", money(r * 68)]]) $(id).textContent = t; $("after").classList.add("told"); }
/** At the same price on a beach laid out anew. */
const again = () => { if (me.moved) me.y = placeOf(me.rate); else if (me.there) stand(); show(); };
/** `dry`: after a block, once the sea is back: what lies there can be touched though the small wave with those who came is still to run. */ let busy = false, dry = false;
/** The block: the sea comes in over everything that was wet, and when it draws back the next ones lie at the water. @param {import("./pool.js").Block[]} found @param {Int32Array} came */
async function wave(found, came) {
  const { height } = found[found.length - 1], count = found.reduce((a, b) => a + b.count, 0), took = new Set(found.flatMap(b => [...b.took ?? []])), stayed = new Set(found.flatMap(b => [...b.stayed ?? []]));
  const kept = open >= 0 ? open : -1, keptY = kept < 0 ? 0 : Y[kept], front = bands[0].base, mine = me.there && me.rate >= (pool.figures.past?.at(-1)?.tenth ?? Infinity); close();
  const far = scrollY > front + SHORE - 60, D = scrollY + H - SHORE + 330, run = /** @param {string} a @param {string} b @param {number} ms @param {string} easing */ (a, b, ms, easing) => sea.animate([{ transform: a }, { transform: b }], { duration: still.matches ? 1 : ms, easing, fill: "forwards" }).finished;
  const said = `${found.length > 1 ? `${found.length} blocks` : `Block ${many(height)}`} took ${count < 200 ? count : `about ${many(Math.round(count / 100) * 100)}`} payments${mine ? ", yours would be in it" : ""}`;
  if (!far) { await run("none", "translateY(-26px)", 900, "cubic-bezier(.4, 0, .6, 1)"); if (mine) setTimeout(() => you.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 260, fill: "forwards" }), 200 + 900 * me.y / H); setTimeout(say, 650, said); await run("translateY(-26px)", `translateY(${D}px)`, 1750, "cubic-bezier(.4, .1, .65, .92)"); } else say(said);
  // everything in sight is under water: the beach is laid out again, with a strip of bare wet sand for those who come now
  const hold = far ? anchor() : null, fresh = new Set([...came, ...stayed]); share(); strip = FOOT ? FOOT * .4 : H * .2; { const b = bands[0], n = b.ids.length; b.more = [...b.ids].flatMap((i, j) => fresh.has(i) ? [/** @type {[number, number]} */ ([i, stayed.has(i) ? -1 : j / n])] : []); b.ids = b.ids.filter(i => !fresh.has(i)); }
  await build(true); if (mine) { me.there = false; me.moved = false; held = null; you.classList.remove("held"); } you.getAnimations().forEach(a => a.cancel()); again(); hold?.();
  film.style.top = SHORE + bands[0].base + "px"; film.style.height = H * 1.5 + "px"; await painted(); await breath();
  if (!far) { film.animate([{ opacity: 1 }, { opacity: 1, offset: .35 }, { opacity: 0 }], { duration: 7000 }); await sleep(120); const back = run(`translateY(${D}px)`, "none", 2800, "cubic-bezier(.3, .1, .2, 1)"); await sleep(1500); if (kept >= 0) keep(kept, keptY, height, took.has(kept)); await back; sea.getAnimations().forEach(a => a.cancel()); }
  dry = true; await sleep(3500); if (mine) await ripple(true); priced(); dry = false;
}
/** The payment you had touched, after the block. @param {number} i @param {number} y where it lay @param {number} height @param {boolean} went */
function keep(i, y, height, went) { if (AT[i] && !went) return pick(i, false, `Block ${many(height)} left it for the next`); open = i; paper(X[i], y, 0, [moved(i), went ? `went into block ${many(height)}` : "isn’t waiting any more"]); one.classList.remove("lit"); }
/** One who is far down sees nothing move while the beach before it, or the heading, changes. The stones in the middle of the screen stay where they are, by their median: a wave laid out anew mixes them a little. */
function anchor() {
  const y = scrollY + H / 2 - SHORE, foot = () => beach.offsetHeight, edge = y + SHORE > foot() ? foot : sand && y > sand.top ? (y > (sand.top + sand.base) / 2 ? () => SHORE + (sand?.base ?? NaN) : () => SHORE + (sand?.top ?? NaN)) : null;
  if (edge) { const was = edge(); return () => scrollBy(0, edge() - was || 0); }
  const seen = [-1, 0, 1].flatMap(d => rows[Math.floor(y / TILE) + d] ?? []).filter(i => AT[i] && alive(i) && Math.abs(Y[i] - y) < 150), from = seen.map(i => SHORE + Y[i]);
  return () => { const by = seen.flatMap((i, j) => AT[i] ? [SHORE + Y[i] - from[j]] : []).sort((a, b) => a - b); if (by.length) scrollBy(0, by[by.length >> 1]); };
}

let looks = 0, stirred = false, begun = false;
/** What the beach still has to do: blocks to tell, who came with them, the later waves to be laid, or all of it anew. */ const due = { rest: false, blocks: /** @type {import("./pool.js").Block[]} */ ([]), came: /** @type {number[]} */ ([]), whole: false };
const pool = listen(news => {
  const lost = !pool.order.length && !pool.heard; document.body.classList.toggle("lost", lost);
  if (lost) return say(`${pool.node ? "Our server hears nothing from its Bitcoin node" : "Our server doesn’t answer"}. Trying again…`), drawn();
  ({ value, returned, fee, vsize } = pool); grow(Math.max(1, value.length)); looks++; let sum = 0; const { order } = pool; for (let p = 0; p < order.length; p++) { const i = order[p]; SEEN[i] = looks; POS[i] = p; DEEP[i] = sum / 1e6; sum += vsize[i]; }
  retain(news.sunk); for (const i of news.came) SINCE[i] = news.first || news.missed ? 0 : Date.now(); for (const i of news.rose) SINCE[i] = 0;
  if (news.came.length + news.rose.length + news.left.length + news.sunk.length) stirred = true;
  if (pool.state == "live") known = !news.first || pool.coming.length < 2;
  if (!begun) { if (pool.figures.usd && pool.figures.fees) begin(); return; }
  if (news.missed || news.undone.length || partial && (news.blocks.length || pool.ends.length < 2 || !bands[0]?.ids.length)) due.whole = true; else if (partial) due.rest = true; else if (news.blocks.length) { due.blocks.push(...news.blocks); due.came.push(...news.came, ...news.rose); }
  if (!busy) { priced(); if (me.there && !me.moved && !held && usual() != me.rate) { stand(true); show(620); } } act();
}, () => priced());
/** Our word to who takes pictures of the page: all of it is there. */ const drawn = () => document.documentElement.removeAttribute("data-drawing");
/** The pictures of 1.4 MB wait until all payments lie there, in small stones: on a slow line they would hold them up. @type {Promise<void> | null} */ let dressed = null;
/** One thing at a time lays the beach out. One that fails doesn't stop the page: the next look lays all of it out anew. @param {() => Promise<void>} step */
async function alone(step) {
  busy = true;
  try { await step(); } catch (e) { due.whole = me.there = true; dry = false; for (const it of [sea, you]) it.getAnimations().forEach(a => a.cancel()); throw e; } finally { busy = false; }
}
async function act() {
  if (busy) return;
  await alone(async () => { while (due.whole || due.rest || due.blocks.length) {
    const { whole, rest, blocks } = due, came = Int32Array.from(due.came); Object.assign(due, { whole: false, rest: false, blocks: [], came: [] });
    if (!whole && rest) { await extend(); continue; }
    if (!whole && !still.matches && water[theme()] && blocks.every(b => b.took)) { await wave(blocks, came); continue; }
    const hold = anchor(); share(); strip = 0; close(); await build(true); again(); hold(); priced();
  } }); if (!partial || pool.state == "silent") dressed ??= dress(); if (!partial) dressed?.then(painted).then(drawn);
}
async function begin() {
  begun = true;
  try { await alone(async () => { priced(); await Promise.all([sketch(), document.fonts.load("20px Gabarito").catch(e => console.warn(e))]); Object.assign(due, { whole: false, rest: false }); share(); const hold = anchor(); await build(); hold(); stand(); show(); await painted(); document.documentElement.dataset.ready = "1"; /** @type {any} */ (window).bitviewLaunch?.ready(); }); } catch (e) { begun = false; throw e; } // (the next look begins again)
  act(); lap();
}
/** Turned, resized, or the text made larger: the same moment on a beach of the new measures, you at the same price. */ let soon = 0, letters = tall.offsetWidth;
new ResizeObserver(() => { if (!begun || beach.clientWidth == W && tall.offsetWidth == letters) return; clearTimeout(soon); soon = setTimeout(async () => { while (busy) await sleep(200); await alone(async () => { close(); const x = me.x / W; letters = tall.offsetWidth; share(); strip = 0; await build(); again(); if (me.moved) move(x * W, me.y, 0, me.rate); }); act(); }, 150); }).observe(tall);
night.addEventListener("change", () => { if (document.documentElement.dataset.ready) dress(); }); // (before that, begin looks what it is)
