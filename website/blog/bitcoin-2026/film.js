// @ts-check
// Bitcoin's 2026 as one film: a color is as big as its number, and the words are stretched to fill it. Its screens in
// order, each with its own clock (u, seconds since it began), on the half-second beat. One dot of the rain is one request.
import { DARK, GREEN, INK, LEAF, LILAC, LIME, MONTHS, ORANGE, PINK, RED, SKY, VIOLET, W, WHITE, chance, clamp, clipped, dots, eye, fill, heap, mark, mix, out, part, rect, sign, smooth, spring, wide, words } from "./kit.js";
import { fee, questions, robots, runes, transactions, unmovedFor } from "./numbers.js";

/** @typedef {CanvasRenderingContext2D} C */
const H = 1440, M = 54, IN = W - 2 * M;
/** X lays the time left over the lower left corner: no word in the last of it. */
const FOOT = 132;
/** How long each screen stands: its words at a slow reader's pace, and a second to look. */
const LONG = { busy: 5.5, still: 4.5, rest: 3.5, cheap: 6, asked: 3.5, rain: 5, robots: 5, card: 5.5 };
/** @typedef {keyof typeof LONG} Screen */
const NAMES = /** @type {Screen[]} */ (Object.keys(LONG));
/** When each begins, and, inside a screen, when it turns. */
export const AT = /** @type {Record<Screen, number>} */ (Object.fromEntries(NAMES.map((k, i) => [k, NAMES.slice(0, i).reduce((a, n) => a + LONG[n], 0)]))), TURN = { busy: 1.75, still: 2.5, cheap: 3.5, rain: 1.3, robots: 0.45 };
export const END = NAMES.reduce((a, k) => a + LONG[k], 0);
/** Requests in an average second of January and of December. (Rounded as for the film on X: the balls then fall just as there.) */
export const RATE = { january: +(questions[0] / 31 / 86400).toFixed(2), december: +(questions[11] / 31 / 86400).toFixed(1) };
/** A request's radius, and January's, seen from close by until the year is drawn in; where January's words end; how high December's stand. */
const SEEN = 17.5, BALL = 70, JANUARY = 800, WORDS = 720;
/** A request starts right under the words, never behind them, pushed down at 950 pixels a second, and falls 3,800 faster each second: when it lands, h pixels lower. @param {number} h */
const lands = (h) => (Math.sqrt(950 ** 2 + 7600 * h) - 950) / 3800;
export const FALL = { january: lands(H - JANUARY - 18 - 2 * BALL), december: lands(H - M - WORDS - 18 - 2 * SEEN) };

const last = /** @type {number} */ (transactions.at(-1)), plain = 1 - /** @type {number} */ (runes.at(-1)) / last, still = Math.round(unmovedFor["1y"]), cents = `${Math.round(/** @type {number} */ (fee.at(-1)) * 100)}`, dear = Math.round(/** @type {number} */ (fee.at(-3))), machines = Math.round(robots * 100);
const M0 = (/** @type {number} */ v) => `${Math.round(v / 1e6)} MILLION`;
/** A small line under the big words. @param {C} c @param {string} text @param {number} y @param {string} color */
const note = (c, text, y, color) => words(c, text, M, y, 62, color, { face: "bold" });

/** December's requests as they fall and pile up, each picture's balls, and how big each is: worked out as far as they're asked for, 240 steps for each second. */
function rain() {
  // (It goes on while the next screen comes over it: .3. The balls lie a little apart: R is more than what is seen of one.)
  const R = 19.5, STEP = 1 / 240, span = LONG.rain - TURN.rain + 0.3, cell = 2 * R, kept = /** @type {number[][][]} */ ([]);
  const balls = Array.from({ length: Math.floor(RATE.december * span) }, (_, k) => ({ born: k / RATE.december, x: R + chance(k) * (W - 2 * R), y: M + WORDS + 18 + R, vx: (chance(k + 999) - 0.5) * 260, vy: 700 + chance(k + 77) * 500 }));
  const grid = /** @type {Map<number, typeof balls>} */ (new Map()), at = (/** @type {number} */ x, /** @type {number} */ y) => Math.floor(x / cell) * 1000 + Math.floor(y / cell);
  const step = (/** @type {number} */ s) => {
    const live = balls.filter((b) => b.born <= s * STEP);
    for (const b of live) (b.vy += 3800 * STEP), (b.x += b.vx * STEP), (b.y += b.vy * STEP);
    for (let pass = 0; pass < 6; pass++) {
      grid.clear();
      for (const b of live) { const k = at(b.x, b.y); (grid.get(k) ?? grid.set(k, []).get(k))?.push(b); }
      for (const b of live) {
        const home = at(b.x, b.y);
        for (let i = -1; i < 2; i++) for (let j = -1; j < 2; j++) for (const o of grid.get(home + i * 1000 + j) ?? []) {
          const dx = o.x - b.x, dy = o.y - b.y, d2 = dx * dx + dy * dy;
          if (o === b || d2 >= 4 * R * R || d2 === 0) continue;
          const d = Math.sqrt(d2), push = (2 * R - d) * 0.4, nx = dx / d, ny = dy / d, v = (o.vx - b.vx) * nx + (o.vy - b.vy) * ny;
          (b.x -= nx * push), (b.y -= ny * push), (o.x += nx * push), (o.y += ny * push);
          if (v < 0) { const e = v * 0.56; (b.vx += e * nx), (b.vy += e * ny), (o.vx -= e * nx), (o.vy -= e * ny); }
        }
        if (b.x < R) (b.x = R), (b.vx = Math.abs(b.vx) * 0.4);
        if (b.x > W - R) (b.x = W - R), (b.vx = -Math.abs(b.vx) * 0.4);
        if (b.y > H - R) (b.y = H - R), (b.vy = -Math.abs(b.vy) * 0.32), (b.vx *= 0.98);
      }
    }
    if (s % 4 === 0) kept.push(live.map((b) => [b.x, b.y, SEEN * Math.min(1, 0.2 + (s * STEP - b.born) / 0.05)]));
  };
  let s = 0;
  return (/** @type {number} */ picture) => { while (kept.length <= picture) step(s++); return kept[picture]; };
}
/** How high above the floor one of January's is, u seconds after it started. @param {number} u */
function bounce(u) {
  if (u < FALL.january) return H - JANUARY - 18 - 2 * BALL - 950 * u - 1900 * u * u;
  u -= FALL.january;
  for (let h = 290; h > 2; h *= 0.25) {
    const air = 2 * Math.sqrt((2 * h) / 3800);
    if (u < air) return 1900 * u * (air - u);
    u -= air;
  }
  return 0;
}

/** The film, drawn on a canvas of its shape. @param {C} c */
export async function film(c) {
  const all = questions.reduce((a, b) => a + b), upto = questions.map((_, i) => questions.slice(0, i).reduce((a, b) => a + b, 0)), fallen = rain();
  const few = [450, 790, 250].map((x, i) => ({ x, born: 0.97 - FALL.january + i / RATE.january }));
  // (A hundred bitcoin: those that move stand on the line, the others lie on the floor.)
  const r = IN / 30.56, EDGE = H * (1 - still / 100), lie = heap(still, 15, r, H - M), hop = heap(100 - still, 15, r, EDGE);
  /** Those that move, v seconds since the first one went: each column hops together, once a second, its upper ones higher, so that none covers another; no higher than `under`, where the words end. @param {number} v @param {number} far @param {number} floor @param {number} under */
  const hopping = (v, far, floor, under) =>
    dots(c, hop.map(([x, , , col, row]) => {
      const s = Math.max(0, v - chance(col) * 0.5), p = Math.min(1, s * 4), deep = hop.reduce((top, h) => (h[3] === col ? h[4] : top), 0), lot = chance(col + 5);
      const high = Math.min(70 + far * lot, ((floor - under - (deep + 1) * r * 2.04) / (1 + 0.3 * deep)) * mix(0.55, 1, lot));
      return [x - p * (row % 2) * r * 1.02, floor - r - row * r * mix(1.77, 2.04, p) - 4 * (s % 1) * (1 - (s % 1)) * high * (1 + 0.3 * row)];
    }), r, ORANGE);
  /** What lies still, and the words for it. @param {number} u */
  const ground = (u) => {
    rect(c, 0, EDGE, W, H - EDGE, DARK), dots(c, lie, r, ORANGE);
    sign(c, [[`BUT ${still} OF`, 1], ["100 BITCOIN", 0.9], ["DIDN’T MOVE", 1], ["ALL YEAR", 0.8]], M, EDGE + M, IN, 470, ORANGE, { t: u, from: 0, lift: 0.4 });
  };
  /** Draws with everything y further down. @param {number} y @param {() => void} what */
  const lowered = (y, what) => { c.save(), c.translate(0, y), what(), c.restore(); };

  /** January's field, y to y + h: the number has it alone, the rest makes room for itself; then it is drawn in with everything on it. @param {number} y @param {number} h @param {number} u */
  const january = (y, h, u) => {
    if (h < 160) return;
    const k = h / H;
    const rows = /** @type {import("./kit.js").Rows} */ ([[`${(questions[0] / 1e6).toFixed(1)} MILLION`, 1.5], ["REQUESTS", 0.8], ["IN JANUARY", 0.8]]).map(([s, big], i) => /** @type {[string, number]} */ ([s, big * (i ? out(part(u, 0.1 + i * 0.2, 0.4 + i * 0.2)) : 1)])).filter(([, big]) => big);
    dots(c, few.filter((b) => u > b.born).map((b) => [b.x, y + h - (BALL + bounce(u - b.born)) * k, BALL * k * Math.min(1, 0.2 + (u - b.born) / 0.1)]), 0, WHITE);
    sign(c, rows, M, y + M * k, IN, (JANUARY - 110 - M) * k, INK, { t: u, from: 0.1, gap: 30 * k, beat: 0.5, lift: 0.3 });
    if (u > 0.6) words(c, "to Bitview, which counts all this", M, y + (JANUARY - 24) * k, 62 * k, INK, { face: "bold" });
  };

  /** @type {Record<Screen, (u: number) => void>} */
  const draw = {
    // Under the words, every year a column as high as its transactions; the highest then takes the screen, and white takes back the part of it that had no Runes.
    busy(u) {
      const n = transactions.length, w = W / n, room = H / 2, grow = part(u, TURN.busy, TURN.busy + 0.25) ** 2, full = grow === 1;
      const high = (/** @type {number} */ i) => ((room * transactions[i]) / last) * spring(u + 0.25 - i * 0.04, 1.5, 7), h = room * Math.min(1, spring(u + 0.25 - n * 0.04, 1.2, 6) * 1.02), x = mix(W - w, 0, grow), y = mix(H - h, 0, grow);
      const say = (/** @type {string} */ color) => sign(c, [["2026 WAS", 0.55], ["BITCOIN’S", 0.8], ["BUSIEST YEAR", 1]], M, M, IN, 552, color, { t: u, from: 0, beat: 0.4 });
      if (!full) {
        rect(c, 0, 0, W, H, GREEN);
        for (let i = 0; i < n - 1; i++) { const tall = high(i); if (tall > 0) rect(c, i * w + 2, H - tall, w - 4, tall, LEAF); }
        if (!grow) words(c, "2009", M, H - FOOT, 62, WHITE);
        if (h > 0 && !grow) words(c, "2026", W - M, Math.min(y, H - Math.max(high(n - 3), high(n - 2))) - 22, 62, WHITE, { anchor: 1 });
        say(WHITE);
      }
      clipped(c, x, y, W - x, H - y, () => {
        rect(c, 0, 0, W, H, LIME);
        if (!grow) return;
        // (On every beat the white's edge jumps.)
        const v = u - TURN.busy - 1.25;
        if (v > 0) rect(c, 0, 0, W, H * plain * spring(v, 1.3, 7) - (v > 0.5 ? 14 * Math.exp(-7 * (v % 0.5)) : 0), WHITE);
        say(INK);
        if (full) sign(c, [[M0(last), 1.3], ["TRANSACTIONS", 1]], M, 668, IN, H - 668 - FOOT - 130, INK, { t: u, from: TURN.busy + 0.2, beat: 0.6 }), note(c, "Over half carried Runes tokens", H - FOOT - 36, INK);
      });
    },
    // One part lies dead still; the other can't.
    still(u) {
      rect(c, 0, 0, W, EDGE + 1, SKY), hopping(u - TURN.still, 190, EDGE, 20), ground(u);
    },
    // The line goes down with all that lies under it: room for those that move.
    rest(u) {
      const line = mix(EDGE, H + 8, out(part(u, 0, 0.5)));
      const rows = /** @type {import("./kit.js").Rows} */ ([["SO THE OTHER", 0.8], [`${100 - still} DID ALL`, 1.2], ["THE MOVING", 1]]).map(([s, k], i) => /** @type {[string, number]} */ ([s, k * out(part(u, i * 0.12, i * 0.12 + 0.3))])).filter(([, k]) => k), tall = 200 * rows.reduce((a, [, k]) => a + k, 0) + 30 * (rows.length - 1);
      rect(c, 0, 0, W, H, SKY), hopping(LONG.still - TURN.still + u, mix(190, 420, part(u, 0, 0.5)), Math.min(line, H), Math.max(20, M + tall + 24));
      if (line < H) lowered(line - EDGE, () => ground(u + LONG.still));
      if (rows.length) sign(c, rows, M, M, IN, tall, INK, { t: u, from: 0.3, beat: 0.6 });
    },
    // The old price fills the screen, and drops out of it.
    cheap(u) {
      const v = u - TURN.cheap, y = v < 0.4 ? H * Math.min(1, spring(v, 1.3, 7)) : H, room = H - M - FOOT - 118, runeless = (/** @type {string} */ color) => note(c, "Not counting Runes", H - FOOT - 24, color);
      if (v > 0) rect(c, 0, 0, W, H, LILAC), sign(c, [["IN 2026", 0.7], [cents, 1.5], ["CENTS", 0.9]], M, M, IN, room, INK, { t: v, from: 0.1, beat: 0.5 }), runeless(INK);
      if (y < H) lowered(y, () => { rect(c, 0, 0, W, H, RED), sign(c, [["SENDING", 0.8], ["USUALLY COST", 0.7], [`ABOUT $${dear}`, 1.25], ["IN 2024", 0.8]], M, M, IN, room, WHITE, { t: u, from: 0, beat: 0.5 }), runeless(WHITE); });
    },
    asked(u) {
      rect(c, 0, 0, W, H, PINK), january(0, H, u);
    },
    // The whole year has to fit; then December takes the screen for what falls into it. The months go by without their names: nobody could read them in time.
    rain(u) {
      const p = smooth(clamp(u / 1.1)), k = H / Math.exp(mix(Math.log(questions[0]), Math.log(all), p)), grow = smooth(part(u, 0.9, 1.35)), lift = upto[11] * k * grow;
      rect(c, 0, 0, W, H, ORANGE);
      questions.forEach((v, i) => {
        const at = upto[i] * k - lift, y = i === 11 && at < 8 ? 0 : at, h = v * k;
        if (y > H || y + h < 0 || h < 0.3) return;
        rect(c, 0, y, W, h + 1, MONTHS[i]);
        if (!i) return january(y, h, LONG.asked + u);
        if (i < 11 || H - y < 120) return;
        clipped(c, 0, y, W, H, () => {
          const fell = u - TURN.rain, late = out(part(u, 1.3, 1.7));
          if (fell > 0) dots(c, fallen(Math.floor(fell * 60)), SEEN, WHITE);
          sign(c, [["IN DECEMBER", 0.55], [M0(v), 1.1], ["REQUESTS", 0.6], .../** @type {import("./kit.js").Rows} */ (late ? [[" ", 0.1 * late], [`${Math.round(RATE.december)} EVERY SECOND`, 0.7 * late]] : [])], M, y + M, IN, mix(h - M - FOOT, WORDS - 200 * (1 - late), grow), INK, { t: u, from: 0.3, beat: 0.8, lift: 0.35 });
        });
      });
    },
    // The question, then its answer comes up under it: the robots' part of the requests is their part of the screen.
    robots(u) {
      const face = H * robots, v = u - TURN.robots, y = H - face * Math.min(1.02, spring(v + 0.1, 1.3, 8)), blink = [1.9, 2.1, 3.6].some((b) => u > b && u < b + 0.09) ? 0.12 : 1;
      rect(c, 0, 0, W, H, PINK), fill(c, "WHO ASKED?", M, M, IN, H - face - 2 * M, INK);
      if (y >= H) return;
      lowered(y, () => {
        rect(c, 0, 0, W, H, VIOLET), sign(c, [[`${machines} OF 100`, 1], ["WERE ROBOTS", 1]], M, M, IN, 440, WHITE, { t: v, from: 0, beat: 0.6 });
        const down = smooth(part(u, 3, 3.2)), open = Math.max(0.12, spring(v - 0.2, 1.4, 9)) * blink, say = spring(u - 2, 1.6, 7), w = mix(W * 0.42 + 240, IN, say), h = mix(30, 236, say);
        for (const x of [W * 0.29, W * 0.71]) eye(c, x, 662, 120, open, [26 * (smooth(part(u, 2.3, 2.5)) - down), 44 * down]);
        // (Its mouth opens, and says so.)
        rect(c, (W - w) / 2, 944 - h / 2, w, h, PINK);
        if (say > 0) fill(c, "HELLO, ROBOTS", M + 40, 944 - h * 0.285, IN - 80, h * 0.54, INK);
      });
    },
    // The picture to keep: five numbers, a field each.
    card(u) {
      const top = 240, foot = 200, more = 56, h = (H - top - foot - more) / 5, q = out(part(u, 1.5, 1.9)), beat = ((u - 2.5) % 0.5) / 0.3, hop = u > 2.5 && u < 4.9 && beat < 1 ? (u > 4.5 ? 88 : 56) * beat * (1 - beat) : 0;
      rect(c, 0, 0, W, H, WHITE), fill(c, "BITCOIN 2026", M, M, IN, top - 2 * M + 16, INK);
      /** @type {[string, string, string, string, string?][]} */ ([[LIME, INK, M0(last), "transactions, the most ever,", "over half with Runes tokens"], [DARK, ORANGE, `${still} OF 100`, "bitcoin didn’t move all year"], [LILAC, INK, `${cents} CENTS`, "usual cost of sending, not counting Runes"], [ORANGE, INK, M0(questions[11]), "requests to Bitview in December"], [VIOLET, WHITE, `${machines} OF 100`, "of those requests came from robots"]]).forEach(([color, ink, big, small, second], i) => {
        const x = (1 - out(part(u, 0.15 + i * 0.25, 0.65 + i * 0.25))) * W * (i % 2 ? -1 : 1), y = top + i * h + (i && more);
        rect(c, x, y, W, h + 1 + (i ? 0 : more), color), fill(c, big, M + x, y + 30, IN, h - 120, ink), words(c, small, M + x, y + h - 30, 46, ink, { face: "bold" });
        if (second) words(c, second, M + x, y + h - 30 + more, 46, ink, { face: "bold" });
      });
      rect(c, 0, H - foot, W, foot, WHITE);
      // (The sign hops on the last beats, the highest on the last chord.)
      if (q > 0) lowered(H - foot / 2 + foot * (1 - q), () => { const track = -4, half = (wide("Bitview", 124, track) + 128) / 2; words(c, "Bitview", W / 2 + half, 42, 124, INK, { anchor: 1, track }), mark(c, W / 2 + 52 - half, -hop, 116, INK); });
    },
  };
  /** Two go on from the picture before them; every other one comes up from below. */
  const joined = (/** @type {Screen} */ k) => k === "rest" || k === "rain";
  return {
    seconds: END,
    draw(/** @type {number} */ t) {
      const i = Math.max(0, NAMES.findLastIndex((k) => AT[k] - (joined(k) ? 0 : 0.12) <= t)), k = NAMES[i], u = t - AT[k], s = c.canvas.width / W;
      // (The last few pixels of its way up aren't worth a seam.)
      const low = i && !joined(k) ? H * (1 - out(part(u, -0.12, 0.28))) : 0;
      c.setTransform(s, 0, 0, s, 0, 0);
      if (low <= 5) return draw[k](u);
      draw[NAMES[i - 1]](LONG[NAMES[i - 1]] + u), lowered(low, () => draw[k](Math.max(0, u)));
    },
    sound: async (/** @type {number} */ rate) => (await import("./sound.js")).sound(rate),
  };
}
