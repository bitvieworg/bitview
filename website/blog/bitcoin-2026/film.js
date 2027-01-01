// @ts-check
// Bitcoin's 2026 as one film: a color is as big as its number, and the words are stretched to fill it. Its screens in
// order, each with its own clock (u, seconds since it began), on the half-second beat. One dot of the rain is one request.
import { DARK, GREEN, INK, LEAF, LILAC, LIME, MONTHS, ORANGE, PINK, RED, SKY, TAU, VIOLET, W, WHITE, chance, clamp, clipped, dots, eye, fill, heap, mark, mix, out, part, rect, sign, smooth, spring, words } from "./kit.js";
import { fee, questions, robots, transactions, unmovedFor } from "./numbers.js";

/** @typedef {CanvasRenderingContext2D} C */
const H = 1440, M = 54, IN = W - 2 * M;
/** X lays the time left over the lower left corner: no word in the last of it. */
const FOOT = 132;
/** How long each screen stands: its words at a slow reader's pace, and a second to look. */
const LONG = { busy: 5.5, still: 4.5, rest: 3.5, cheap: 6, asked: 5.5, rain: 5, robots: 5, card: 5.5 };
/** @typedef {keyof typeof LONG} Screen */
const NAMES = /** @type {Screen[]} */ (Object.keys(LONG));
/** When each begins, and, inside a screen, when it turns. */
export const AT = /** @type {Record<Screen, number>} */ (Object.fromEntries(NAMES.map((k, i) => [k, NAMES.slice(0, i).reduce((a, n) => a + LONG[n], 0)]))), TURN = { busy: 1.75, still: 2.5, cheap: 3.5, rain: 0.5 };
export const END = NAMES.reduce((a, k) => a + LONG[k], 0);
/** Requests in an average second of January and of December. */
export const RATE = { january: questions[0] / 31 / 86400, december: questions[11] / 31 / 86400 };

const last = /** @type {number} */ (transactions.at(-1)), still = Math.round(unmovedFor["1y"]), cents = `${Math.round(/** @type {number} */ (fee.at(-1)) * 100)} CENTS`, dear = /** @type {number} */ (fee.at(-3)), machines = Math.round(robots * 100), NOTE = "Not counting transactions with Runes.";
const M0 = (/** @type {number} */ v) => `${Math.round(v / 1e6)} MILLION`;

/** December's requests as they fall and pile up, each picture's balls: worked out as far as they're asked for, 240 steps for each second. */
function rain() {
  const R = 23, STEP = 1 / 240, span = LONG.rain - TURN.rain, cell = 2 * R, kept = /** @type {number[][][]} */ ([]);
  const balls = Array.from({ length: Math.floor(RATE.december * span) }, (_, k) => ({ born: k / RATE.december, x: R + chance(k) * (W - 2 * R), y: -R - 6, vx: (chance(k + 999) - 0.5) * 260, vy: 700 + chance(k + 77) * 500 }));
  const grid = /** @type {Map<number, typeof balls>} */ (new Map()), at = (/** @type {number} */ x, /** @type {number} */ y) => Math.floor(x / cell) * 1000 + Math.floor(y / cell);
  const step = (/** @type {number} */ s) => {
    const live = balls.filter((b) => b.born <= s * STEP);
    for (const b of live) (b.vy += 3800 * STEP), (b.x += b.vx * STEP), (b.y += b.vy * STEP);
    for (let pass = 0; pass < 3; pass++) {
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
    if (s % 4 === 0) kept.push(live.map((b) => [b.x, b.y]));
  };
  let s = 0;
  return { R, fallen: (/** @type {number} */ picture) => { while (kept.length <= picture) step(s++); return kept[picture]; } };
}
/** How high a ball is, u seconds after it began to fall from over the picture. @param {number} u @param {number} R */
function bounce(u, R) {
  const g = 3800, high = H + R, down = Math.sqrt((2 * high) / g);
  if (u < down) return high - (g / 2) * u * u;
  u -= down;
  for (let h = 300; h > 2; h *= 0.25) {
    const air = 2 * Math.sqrt((2 * h) / g);
    if (u < air) return (g / 2) * u * (air - u);
    u -= air;
  }
  return 0;
}

/** The film, drawn on a canvas of its shape. @param {C} c */
export async function film(c) {
  const all = questions.reduce((a, b) => a + b), upto = questions.map((_, i) => questions.slice(0, i).reduce((a, b) => a + b, 0)), most = last, { R, fallen } = rain();
  const few = [810, 250, 620].map((x, i) => ({ x, born: 0.1 + i / RATE.january }));
  // (A hundred bitcoin: those that move stand on the line, the others lie on the floor.)
  const r = 33, EDGE = H * (1 - still / 100), lie = heap(still, 15, r, H - 26), hop = heap(100 - still, 15, r, EDGE);
  const hopping = (/** @type {number} */ t, /** @type {number} */ on, /** @type {number} */ far, /** @type {number} */ floor) =>
    dots(c, hop.map(([x, y], i) => [x + Math.sin(TAU * (t * 0.5 + chance(i + 9))) * 16 * on, y + floor - EDGE - Math.abs(Math.sin(Math.PI * (t * 2 + chance(i) * 0.5))) * (70 + far * chance(i + 5)) * on]), r, ORANGE);

  /** January's field, y to y + h: it fills the picture, and is then drawn in with everything on it. @param {number} y @param {number} h @param {number} u */
  const january = (y, h, u) => {
    if (h < 160) return;
    const k = h / H;
    dots(c, few.filter((b) => u > b.born).map((b) => [b.x, y + h - (R + bounce(u - b.born, R)) * k]), R * k, WHITE);
    sign(c, [["WHO KEEPS COUNT?", 0.8], ["BITVIEW.", 1.1], ["A FREE SITE.", 0.8], [`${(questions[0] / 1e6).toFixed(1)} MILLION`, 1.2], ["REQUESTS", 0.8], ["IN JANUARY", 0.8]], M, y + M * k, IN, h - (M + FOOT) * k, INK, { t: u, from: 0, gap: 30 * k, beat: 0.55, lift: 0.9 });
  };

  /** @type {Record<Screen, (u: number) => void>} */
  const draw = {
    // Every year a column as high as its transactions; the highest then takes the screen.
    busy(u) {
      const n = transactions.length, w = W / n, wide = smooth(part(u, TURN.busy, TURN.busy + 0.45)), x = mix(W - w, 0, wide);
      const say = (/** @type {string} */ color) => sign(c, [["2026 WAS", 0.55], ["BITCOIN'S", 0.8], ["BUSIEST YEAR", 1]], M, M, IN - w * (1 - wide), 560, color, { t: u, from: 0, beat: 0.4 });
      rect(c, 0, 0, W, H, GREEN);
      transactions.forEach((v, i) => { const h = ((H * v) / most) * spring(u + 0.25 - i * 0.04, 1.5, 7); if (h > 0 && i < n - 1) rect(c, i * w + 2, H - h, w - 4, h, LEAF); });
      if (!wide) words(c, "2009", M / 2, H - FOOT, 50, WHITE);
      say(WHITE);
      const h = H * Math.min(1, spring(u + 0.25 - n * 0.04, 1.2, 6) * 1.02);
      clipped(c, x, H - h, W - x, h, () => {
        rect(c, 0, 0, W, H, LIME);
        if (!wide) return c.save(), c.translate(W - 14, H - M), c.rotate(-TAU / 4), words(c, "2026", 0, 0, 50, INK), c.restore();
        say(INK), sign(c, [[M0(last), 1.5], ["TRANSACTIONS", 1]], M, 660, IN, H - 660 - FOOT - 130, INK, { t: u, from: TURN.busy + 0.2, beat: 0.6 });
        words(c, "Over half carried Runes, a token.", M, H - FOOT - 36, 62, INK, { face: "bold" });
      });
    },
    // One part lies dead still; the other can't.
    still(u) {
      const v = u - TURN.still;
      rect(c, 0, 0, W, EDGE + 1, SKY), hopping(u, part(v, 0, 0.12), 190, EDGE), rect(c, 0, EDGE, W, H - EDGE, DARK);
      sign(c, [[`BUT ${still} OF`, 1], ["100 BITCOIN", 0.9], ["DIDN'T MOVE", 1], ["ALL YEAR", 0.8]], M, EDGE + M, IN, 470, ORANGE, { t: u, from: 0, lift: v < 0 ? 0.4 : 0 }), dots(c, lie, r, ORANGE);
    },
    // The line goes down and takes the still ones along: room for those that move.
    rest(u) {
      const p = out(part(u, 0, 0.5)), floor = mix(EDGE, H - 26, p), a = out(part(u, 0, 0.4));
      rect(c, 0, 0, W, H, SKY), hopping(u + LONG.still, 1, mix(190, 420, p), floor);
      if (p < 1) rect(c, 0, floor, W, H, DARK), dots(c, lie.map(([x, y]) => [x, y + floor - EDGE]), r, ORANGE);
      sign(c, [["SO THE OTHER", 0.8], [`${100 - still} DID ALL`, 1.2], ["THE MOVING", 1]], M, M - 900 * (1 - a), IN, 780, INK, { t: u, from: 0.3, beat: 0.6 });
    },
    // The old price fills the screen; today's is as much smaller as it is.
    cheap(u) {
      const now = /** @type {number} */ (fee.at(-1)) / dear, v = u - TURN.cheap, p = v < 0 ? 1 : mix(1, now, clamp(spring(v, 1.3, 7), 0, 1.02)), y = H * (1 - p), room = H * p - M - FOOT - 100;
      rect(c, 0, 0, W, H, LILAC);
      if (v > 0) sign(c, [["IN 2026", 0.7], [cents, 1.6]], M, M, IN, H - M - H * now - 220, INK, { t: v, from: 0.1, beat: 0.5 }), words(c, NOTE, M, H - H * now - 60, 54, INK, { face: "bold" });
      clipped(c, 0, y, W, H, () => {
        rect(c, 0, y, W, H, RED);
        if (room > 200) words(c, NOTE, M, H - FOOT - 24, 54, WHITE, { face: "bold" }), sign(c, [["SENDING", 0.8], ["USUALLY COST", 0.7], [`ABOUT $${Math.round(dear)}`, 1.5], ["IN 2024", 0.8]], M, y + M, IN, room, WHITE, { t: u, from: 0, beat: 0.5 });
      });
    },
    asked(u) {
      rect(c, 0, 0, W, H, PINK), january(0, H, u);
    },
    // The whole year has to fit; then December takes the screen for what falls into it. The months go by without their names: nobody could read them in time.
    rain(u) {
      const p = smooth(clamp(u / 1.1)), k = H / Math.exp(mix(Math.log(questions[0]), Math.log(all), p)), grow = smooth(part(u, 0.9, 1.35)), lift = upto[11] * k * grow;
      rect(c, 0, 0, W, H, ORANGE);
      questions.forEach((v, i) => {
        const y = upto[i] * k - lift, h = v * k;
        if (y > H || y + h < 0 || h < 0.3) return;
        rect(c, 0, y, W, h + 1, MONTHS[i]);
        if (!i) return january(y, h, LONG.asked + u);
        if (i < 11 || H - y < 120) return;
        clipped(c, 0, y, W, H, () => {
          const fell = u - TURN.rain - 0.6, late = out(part(u, 1.5, 1.9));
          if (fell > 0) dots(c, fallen(Math.floor(fell * 60)), R, WHITE);
          sign(c, [["IN DECEMBER", 0.5], [M0(v), 1.1], .../** @type {import("./kit.js").Rows} */ (late ? [[`${Math.round(RATE.december)} REQUESTS`, 0.6 * late], ["EVERY SECOND", 0.6 * late]] : [])], M, y + M, IN, mix(h - M - FOOT, 800, grow), INK, { t: u, from: 0.3, beat: 0.8, lift: 0.35 });
        });
      });
    },
    // The programs' part of the requests is their part of the screen.
    robots(u) {
      const y = H * (1 - robots), closed = [1.9, 2.1, 3.6].some((b) => u > b && u < b + 0.09) ? 0.12 : 1, open = spring(u - 0.5, 1.6, 6), look = 26 * smooth(part(u, 2.3, 2.5)) - 52 * smooth(part(u, 3, 3.2)), h = 220 * spring(u - 2, 1.6, 7);
      rect(c, 0, 0, W, y + 1, PINK), rect(c, 0, y, W, H, VIOLET);
      sign(c, [["WHO ASKED?", 0.9], [`${machines} OF 100`, 1.1], ["WERE PROGRAMS", 1]], M, y + M, IN, 440, WHITE, { t: u, from: 0, beat: 0.6 });
      for (const x of [W * 0.29, W * 0.71]) eye(c, x, y + 645, 120 * open, closed, [look, 0]);
      if (h > 0) rect(c, M, y + 940 - h / 2, IN, h, WHITE), fill(c, "HELLO, ROBOTS", M + 40, y + 940 - h * 0.3, IN - 80, h * 0.6, VIOLET);
    },
    // The picture to keep: five numbers, a field each.
    card(u) {
      const top = 240, foot = 176, more = 56, h = (H - top - foot - more) / 5, q = spring(u - 1.6, 1.6, 7);
      rect(c, 0, 0, W, H, WHITE), fill(c, "BITCOIN 2026", M, M, IN, top - 2 * M + 16, INK);
      /** @type {[string, string, string, string?][]} */ ([[LIME, M0(last), "transactions, the most in any year.", "Over half carried Runes, a kind of token."], [SKY, `${still} OF 100`, "bitcoin didn't move all year"], [LILAC, cents, "the usual cost of sending, without Runes"], [ORANGE, M0(questions[11]), "requests to Bitview in December"], [VIOLET, `${machines} OF 100`, "of them from programs"]]).forEach(([color, big, small, second], i) => {
        const x = (1 - out(part(u, 0.3 + i * 0.25, 0.7 + i * 0.25))) * W * (i % 2 ? -1 : 1), y = top + i * h + (i && more), ink = color === VIOLET ? WHITE : INK;
        rect(c, x, y, W, h + 1 + (i ? 0 : more), color), fill(c, big, M + x, y + 30, IN, h - 120, ink), words(c, small, M + x, y + h - 30, 46, ink, { face: "bold" });
        if (second) words(c, second, M + x, y + h - 30 + more, 46, ink, { face: "bold" });
      });
      rect(c, 0, H - foot, W, foot, WHITE);
      if (q > 0) mark(c, W - M - words(c, "Bitview", W - M, H - foot + 124, 124, INK, { anchor: 1 }) - 84, H - foot + 82, 116 * q, INK);
    },
  };
  /** Two go on from the picture before them; every other one comes up from below. */
  const joined = (/** @type {Screen} */ k) => k === "rest" || k === "rain";
  return {
    seconds: END,
    draw(/** @type {number} */ t) {
      const i = Math.max(0, NAMES.findLastIndex((k) => AT[k] - (joined(k) ? 0 : 0.12) <= t)), k = NAMES[i], u = t - AT[k], p = i && !joined(k) ? out(part(u, -0.12, 0.28)) : 1, s = c.canvas.width / W;
      c.setTransform(s, 0, 0, s, 0, 0);
      if (p === 1) return draw[k](u);
      draw[NAMES[i - 1]](LONG[NAMES[i - 1]]), c.save(), c.translate(0, H * (1 - p)), draw[k](Math.max(0, u)), c.restore();
    },
    sound: async (/** @type {number} */ rate) => (await import("./sound.js")).sound(rate),
  };
}
