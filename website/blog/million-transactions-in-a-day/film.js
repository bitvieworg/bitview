// @ts-check
// Bitcoin's first day above a million transactions, and what is left of it without Runes. Every day since 2009 is one bar; the
// camera pulls back through 100, 1,000, 10,000 and 100,000 a day, each painted ten times as big as the last, until a million holds.
// A picture depends on its second alone. The post plays it (/blog/film.js); the film on X is recorded from this same file.
/**
 * @param {CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D} c a canvas four wide and five high, of any size
 * @param {(id: string) => Promise<number[]>} read a served series by day, from 2009
 */
export async function film(c, read) {
  const W = 1080, H = 1350, FACE = "Strong, Arial, sans-serif", WHITE = "#fff", INK = "#0b0b0a", ORANGE = "#f46b00", BLUE = "#1c2ecc";
  const [all, runes] = await Promise.all(["tx_count", "op_return_runes_tx_count"].map(read));
  // (Lockdown Mode loads no face: Arial stands in.)
  await new FontFace("Strong", "url(/assets/home/fonts/strong.woff2)").load().then((face) => document.fonts.add(face), reportError);
  const day = (/** @type {string} */ date) => (Date.parse(date) - Date.parse("2009-01-01")) / 864e5;
  const LAST = day("2026-12-28"), T = all.slice(0, LAST + 1).map(Number), R = runes.slice(0, LAST + 1).map(Number), REST = T.map((n, k) => n - R[k]);
  const say = (/** @type {number} */ n) => n.toLocaleString("en-US");
  const date = (/** @type {number} */ k, /** @type {Intl.DateTimeFormatOptions} */ how) => new Date(Date.parse("2009-01-01") + k * 864e5).toLocaleDateString("en-US", { timeZone: "UTC", ...how });
  // The numbers the film leans on: if one no longer holds, there is no film.
  const first = REST[LAST] && T.findIndex((n) => n > REST[LAST]);
  if (T.findIndex((n) => n >= 1e6) !== LAST) throw new Error("28 December isn't the first day above a million");
  if (date(first, { year: "numeric", month: "short" }) !== "Sep 2015") throw new Error("not September 2015");
  const since = day("2016-01-01"); if ([T, REST].some((all) => all.slice(since, LAST).filter((n) => n > REST[LAST]).length <= (LAST - since) / 2)) throw new Error("not fewer than on most days since 2016");

  const clamp = (/** @type {number} */ x) => Math.max(0, Math.min(1, x)), mix = (/** @type {number} */ a, /** @type {number} */ b, /** @type {number} */ x) => a + (b - a) * x;
  const part = (/** @type {number} */ t, /** @type {number} */ from, /** @type {number} */ to) => clamp((t - from) / (to - from)), ease = (/** @type {number} */ x) => x * x * (3 - 2 * x);
  /** 0 to 1 with a little too much on the way, as something heavy lands. */
  const land = (/** @type {number} */ s, much = 1) => s <= 0 ? 0 : 1 - Math.exp(-14 * s) * (Math.cos(26 * s) + much * .3 * Math.sin(26 * s));
  /** A smooth curve through points that never turns back between two of them (Fritsch-Carlson). */
  const curve = (/** @type {number[][]} */ p) => {
    const s = p.slice(1).map((q, i) => (q[1] - p[i][1]) / (q[0] - p[i][0])), m = p.map((_, i) => !i ? s[0] : i === s.length ? s[i - 1] : s[i - 1] * s[i] <= 0 ? 0 : 2 * s[i - 1] * s[i] / (s[i - 1] + s[i]));
    return (/** @type {number} */ t) => {
      if (t <= p[0][0]) return p[0][1];
      const i = p.findIndex((q) => t < q[0]) - 1;
      if (i < 0) return p[p.length - 1][1];
      const h = p[i + 1][0] - p[i][0], x = (t - p[i][0]) / h;
      return p[i][1] * (1 + 2 * x) * (1 - x) ** 2 + h * m[i] * x * (1 - x) ** 2 + p[i + 1][1] * x * x * (3 - 2 * x) + h * m[i + 1] * x * x * (x - 1);
    };
  };

  // When what happens. The film opens on the last bar straining at the million, then starts over in 2009.
  const OPEN = .9, NEAR = 6.35, STEPS = 6.9, STEP = .27, PUSH = STEPS + 5 * STEP, BREAK = PUSH + .95, TURN = BREAK + 1.35, LIFT = TURN + 1.5, BACK = LIFT + .45, WIDE = BACK + .75, END = 14.9;
  const FLAGS = [["2017-12-14", 4.15], ["2024-04-23", 5.15], ["2026-11-15", 5.95]].map(([d, t]) => ({ k: day(/** @type {string} */ (d)), t: Number(t) }));
  const TOP = 1350 / 930; // how much of a number's height the picture shows when its line lies at y 420
  const high = curve([[OPEN, 2], [1.4, 2], [1.95, 3], [2.55, 4], [3.5, 5], [4.5, 6], [END, 6]]);
  const days = curve([[OPEN, 8.5], [1.4, 12], [1.95, 473], [2.55, 690], [3.5, 2176], [4.15, FLAGS[0].k + 1], [4.4, FLAGS[0].k + 1], [5.15, FLAGS[1].k + 1], [5.45, FLAGS[1].k + 1], [5.95, FLAGS[2].k + 1], [NEAR, FLAGS[2].k + 1], [STEPS, LAST - 5], [STEPS + .001, LAST - 5]]);
  const BANDS = [[0, INK], [100, "#00805c"], [1e3, "#d3195d"], [1e4, "#6d22c9"], [1e5, BLUE], [1e6, ORANGE]];

  const font = (/** @type {number} */ size) => { c.font = `${size}px ${FACE}`; };
  const fit = (/** @type {string} */ text, /** @type {number} */ wide, /** @type {number} */ most) => { font(100); return Math.min(most, 100 * wide / c.measureText(text).width); };

  /** Everything that a second decides. */
  const scene = (/** @type {number} */ t) => {
    const cold = t < OPEN, s = cold ? PUSH + .5 + t * .45 : t; // (the opening is the push itself, slower)
    const Y = TOP * 10 ** (cold ? 6 : high(t)), y = (/** @type {number} */ v) => H - v / Y * H;
    let a, b, d = cold ? LAST - 5 : days(t);
    if (s >= STEPS) {
      const out = ease(part(s, BACK, WIDE)); b = LAST + 1; a = b - 6 * (b / 6) ** out;
    } else if (s >= NEAR) {
      const x = ease(part(s, NEAR, STEPS)), from = FLAGS[2].k + 1; b = mix(from, LAST + 1, ease(clamp(x * 1.6))); a = b - from * (6 / from) ** x;
    } else { b = d; a = 8 * (1 - ease(part(t, 1.4, 1.8))); if (t < 1.4) b = 12; }
    /** How far the last bar pushes the million up, in pixels. */
    const strain = part(s, PUSH + .3, BREAK), push = s < BREAK && s > PUSH + .3 ? 66 * Math.sqrt(strain) + 3 * strain * Math.sin(s * 95) : 0;
    const tall = (/** @type {number} */ k) => {
      const n = s >= LIFT ? REST[k] : T[k];
      if (k < LAST - 5 || s >= TURN) return k < d || s >= STEPS ? n * (s < STEPS && d < 13 ? land((d - k) * .13) : 1) : 0;
      if (k < LAST) return n * land(s - STEPS - (k - LAST + 5) * STEP);
      if (s < PUSH) return 0;
      if (s < BREAK) return 1e6 * ease(part(s, PUSH, PUSH + .3)) ** 1.5 + push / H * Y;
      return n + 9e4 * Math.exp(-7 * (s - BREAK)) * Math.cos(17 * (s - BREAK));
    };
    return { t, s, a, b, Y, y, push, tall, turn: ease(part(s, TURN, TURN + .55)), lift: s < LIFT ? 0 : 1300 * part(s, LIFT, BACK + .1) ** 2 };
  };
  /** @typedef {ReturnType<typeof scene>} Scene */
  const X = (/** @type {Scene} */ q, /** @type {number} */ k) => (k - q.a) / (q.b - q.a) * W;
  /** The bars from one height to another, as one path. */
  const bars = (/** @type {Scene} */ q, /** @type {(k: number) => number} */ low, /** @type {(k: number) => number} */ top) => {
    const path = new Path2D(), w = W / (q.b - q.a), gap = w > 20 ? Math.min(8, w * .05) : 0, wide = Math.max(1.7, w - gap);
    // (Days narrower than half a pixel share a bar a pixel wide, the highest of them: years of days are never thousands of shapes.)
    if (w < .5) {
      for (let x = 0, k = Math.max(0, Math.floor(q.a)); x < W && k <= LAST; x++) {
        let most = 0, least = 0;
        for (; k <= LAST && X(q, k) < x + 1; k++) if (top(k) > most) (most = top(k)), (least = low(k));
        if (most > least) path.rect(x, q.y(most), wide, q.y(least) - q.y(most) + 1);
      }
      return path;
    }
    for (let k = Math.max(0, Math.floor(q.a)); k <= Math.min(LAST, Math.ceil(q.b)); k++) {
      const v = top(k), from = low(k);
      if (v > from) path.rect(X(q, k) + gap / 2, q.y(v), wide, q.y(from) - q.y(v) + 1);
    }
    return path;
  };

  /** A number and what it counts, standing on a line at y, as big as f. */
  const stand = (/** @type {string} */ number, /** @type {string[]} */ words, /** @type {number} */ y, as = 1) => {
    const f = Math.min(1, as); // (never wider than the picture)
    if (f < .34) return; // (a number long passed goes, before the years stand on it)
    const x = 20 + 35 * f, big = fit(number, 985, 236) * f, size = Math.min(...words.map((line) => fit(line, 970, 80))) * f; let at = y - 32 * f;
    c.globalAlpha = clamp((f - .34) / .1); font(size);
    for (const line of words.toReversed()) { c.fillText(line, x, at); at -= size * 1.12; }
    font(big); c.fillText(number, x - big * .03, at - big * .06); c.globalAlpha = 1;
  };
  const lockups = (/** @type {Scene} */ q, /** @type {(band: number) => string} */ color) => {
    const { s } = q;
    for (let p = 2; p < 6; p++) { if (s > BREAK) break; const f = TOP * 10 ** p / q.Y; if (f > 7) continue; c.fillStyle = color(p - 1); stand(say(10 ** p), ["Bitcoin transactions in a day"], q.y(10 ** p), f); }
    const f = TOP * 1e6 / q.Y; if (f > 7) return;
    c.fillStyle = color(5);
    if (s < BREAK) {
      c.save(); c.translate(40, q.y(1e6)); c.rotate(-Math.atan(q.push / 900)); c.translate(-40, -q.y(1e6)); stand("1,000,000", ["Bitcoin transactions in a day"], q.y(1e6), f); c.restore();
    } else if (s < TURN) {
      const u = s - BREAK, hop = 60 * Math.exp(-6 * u) * Math.cos(13 * u), big = 1 + .16 * Math.exp(-7 * u); c.save(); c.translate(540, 300 - hop); c.scale(big, big); c.rotate(-.09 * Math.exp(-7 * u) * Math.cos(16 * u)); c.translate(-540, -300);
      stand(say(T[LAST]), ["The first day above a million"], 412); c.restore();
    } else if (s < LIFT) {
      const u = s - TURN - .4, big = 1 + .1 * Math.exp(-9 * u); // (the number changes once the black has come down to it: none on the way is true)
      c.save(); c.translate(540, 300); if (u > 0) c.scale(big, big); c.translate(-540, -300);
      if (u > 0) stand(say(R[LAST]), ["carried Runes, a kind of token"], 412); else stand(say(T[LAST]), ["The first day above a million"], 412); c.restore();
    } else {
      c.save(); c.translate(0, -q.lift); stand(say(R[LAST]), ["carried Runes, a kind of token"], 412); c.restore();
    }
  };
  const left = () => stand(say(REST[LAST]), ["without Runes.", "Fewer than on most", "days since 2016."], 610);

  const years = (/** @type {Scene} */ q) => {
    const w = W / (q.b - q.a), show = clamp((60 - w) / 30) * (q.s < STEPS ? part(q.s, 1.85, 2.05) * (1 - part(q.s, NEAR, NEAR + .12)) : 1); if (!show) return;
    for (let year = 2009; year < 2027; year++) {
      const from = X(q, day(`${year}-01-01`)), to = X(q, day(`${year + 1}-01-01`)), wide = to - from; if (to < 0 || from > W) continue;
      const often = year % 6 === 2 && !(year === 2024 && q.s > BACK) ? 1 : clamp((wide - 125) / 30), size = Math.max(46, Math.min(150, wide * .36)), x = Math.max(24, from + 6); font(size);
      c.globalAlpha = show * often * clamp((Math.min(year % 6 === 2 && wide < 125 ? to + 3 * wide : to, W) - x - c.measureText(String(year)).width) / 20); c.fillText(String(year), x, 1212); c.globalAlpha = 1;
    }
  };
  const labels = (/** @type {Scene} */ q) => {
    const w = W / (q.b - q.a), show = clamp((w - 95) / 60); if (!show) return;
    c.textAlign = "center";
    for (let k = Math.floor(q.a); k < q.b; k++) {
      if (q.tall(k) <= 0 && q.s >= OPEN && q.s < STEPS) continue;
      if (q.s >= STEPS && q.tall(k) <= 0) continue;
      const x = X(q, k) + w / 2; font(46); c.globalAlpha = show; c.fillText(date(k, { month: "short", day: "numeric" }), x, 1206); if (k === 8 || k === LAST) c.fillText(date(k, { year: "numeric" }), x, 1254);
      c.globalAlpha = 1;
    }
    c.textAlign = "left";
  };

  const draw = (/** @type {number} */ t) => {
    const q = scene(t), { s, y } = q, k = c.canvas.width / W; c.setTransform(k, 0, 0, k, 0, 0); c.globalAlpha = 1;
    const shake = s > BREAK && s < BREAK + .5 ? 16 * Math.exp(-9 * (s - BREAK)) * Math.sin(70 * (s - BREAK)) : 0;
    // The bands, each its own color, the million's lower edge a skin that the last bar stretches; once it breaks, orange falls over all of it.
    c.fillStyle = s >= BREAK ? ORANGE : INK; c.fillRect(0, 0, W, H);
    const flood = s < BREAK ? 0 : ease(part(s, BREAK, BREAK + .26)), wall = new Path2D();
    if (flood < 1) for (let i = BANDS.length - 1; i >= 0; i--) {
      const edge = i + 1 < BANDS.length ? y(/** @type {number} */ (BANDS[i + 1][0])) : -9; if (edge > H) continue;
      c.fillStyle = /** @type {string} */ (BANDS[i][1]);
      if (i === 4) {
        wall.moveTo(0, H);
        for (let x = 0; x <= W; x += 6) { const off = Math.max(0, Math.abs(x - 990) - 86); wall.lineTo(x, edge - q.push * Math.exp(-off / 190) + flood * (H - edge) * (1.25 - .25 * Math.cos((x - 990) / 330))); }
        wall.lineTo(W, H); c.fill(wall);
      } else if (i === 5) c.fillRect(0, 0, W, H); else if (!flood) c.fillRect(0, Math.max(0, edge), W, H);
    }
    const jump = s > BREAK && s < BREAK + .6 ? 1 + .05 * Math.exp(-9 * (s - BREAK)) : 1;
    c.translate(990, H + shake); c.scale(jump, jump); c.translate(-990, -H);
    const band = (/** @type {number} */ i) => s >= BREAK ? ORANGE : /** @type {string} */ (BANDS[i][1]);
    lockups(q, () => WHITE); c.fillStyle = WHITE; years(q); labels(q);
    const body = bars(q, () => 0, q.tall); c.fillStyle = WHITE; c.fill(body);
    c.save(); c.clip(body); lockups(q, band); c.fillStyle = s >= BREAK ? ORANGE : INK; years(q); labels(q); c.restore();
    // Runes: from each bar's top down to what is left, black; then all of it goes up and out, and uncovers the last number.
    if (s >= TURN && s < BACK + .1) {
      c.save(); c.translate(0, -q.lift); c.fillStyle = INK; c.fill(bars(q, (k) => T[k] - R[k] * q.turn, (k) => T[k])); c.restore();
    }
    if (s >= LIFT) {
      c.save(); if (s < BACK + .1) { const swept = new Path2D(); for (let k = LAST - 5; k <= LAST; k++) swept.rect(X(q, k), y(REST[k]) - q.lift, W, H * 2); c.clip(swept); }
      c.fillStyle = WHITE; left(); c.restore();
      c.globalAlpha = part(s, WIDE - .1, WIDE + .1); font(46); c.fillStyle = WHITE; c.fillText("Every day since 2009, Runes left out", 55, 670); c.globalAlpha = 1;
    }
    // The day that is left, and its height carried back to the first day that had more.
    if (s >= BACK) {
      const go = ease(part(s, WIDE - .15, WIDE + .45)), w = Math.max(24, W / (q.b - q.a) - 8), at = y(REST[LAST]); c.fillStyle = BLUE; c.globalAlpha = part(s, BACK, BACK + .2); c.fillRect(W - w - (w > 24 ? 4 : 0), at, w, H); c.globalAlpha = 1;
      const to = mix(W, X(q, first), go); c.fillRect(to, at - 5, W - to, 10);
      if (go === 1) { c.globalAlpha = part(s, WIDE + .45, WIDE + .6); font(46); c.textAlign = "right"; c.fillStyle = WHITE; c.fillText("First passed", to - 18, at - 44); c.fillText("in Sept 2015", to - 18, at + 8); c.fillStyle = BLUE; c.fillText("Dec 28, 2026", W - 44, at + 54); c.textAlign = "left"; c.globalAlpha = 1; }
    }
    // The great days on the way, each a flag on its bar.
    for (const { k, t: at } of FLAGS) {
      const u = t - at + .04, on = t < OPEN ? 0 : Math.min(part(u, 0, .08), 1 - part(u, .55, .65)); if (on <= 0) continue;
      const lines = [`Record, ${date(k, { month: "short", year: "numeric" })}`, say(T[k])]; font(66); const wide = Math.max(c.measureText(lines[1]).width, (font(46), c.measureText(lines[0]).width)) + 60, right = Math.min(W, X(q, k)), top = y(T[k]);
      c.globalAlpha = on; c.fillStyle = INK; c.fillRect(right - wide, top, wide + 4, 142); c.fillStyle = WHITE; font(66); c.fillText(lines[1], right - wide + 28, top + 66); font(46); c.fillText(lines[0], right - wide + 28, top + 118); c.globalAlpha = 1;
    }
  };
  return { seconds: END, draw };
}
