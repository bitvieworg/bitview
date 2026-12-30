// @ts-check
// Every bitcoin there will ever be as sand in an hourglass: all 21 million above in January 2009, all below around 2140, at the pace they come.
// The sand is drawn beforehand, 33 moments of it on one sheet (sand.webp); two that follow each other are blended, so its level never steps.
// A picture depends on its second alone. Its day is the post's: December 29, 2026.
const SHEET = "/blog/how-many-bitcoin-exist/";
/** The moments on the sheet, as numbers of the whole drawing: 10 to 160 are evenly from the end of 2009 to that of 2026, 186 is the end. */
const KEPT = [0, 1, 4, 7, 10, 14, 18, 23, 28, 33, 38, 43, 48, 53, 58, 63, 69, 75, 81, 87, 93, 99, 106, 113, 120, 128, 136, 144, 152, 160, 167, 175, 186];
/** How far the room's light is from the first picture's to today's, at each. */
const LIGHT = [0, 0, 0, 0, 0, 0.13, 0.32, 0.5, 0.66, 0.76, 0.82, 0.85, 0.88, 0.9, 0.93, 0.94, 0.95, 0.96, 0.97, 0.98, 0.98, 0.99, 0.99, 0.99, 0.99, 0.99, 0.99, 0.98, 0.99, 0.99, 0.98, 0.98, 1];
/** Where the stream ends on the heap, at each. */
const TIPS = [963, 963, 953, 942, 940, 913, 717, 715, 721, 724, 721, 747, 763, 762, 747, 744, 746, 724, 723, 724, 714, 719, 718, 715, 715, 714, 714, 713, 713, 713, 713, 713, 713];
const ACROSS = 11, FRAME = [370, 854], GRAINS = [158, 366];

/**
 * @param {CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D} c a canvas four wide and five high, of any size
 * @param {(id: string) => Promise<number[]>} read a served series by day, from 2009
 */
export async function film(c, read) {
  const W = 1080, H = 1350, AXIS = 2085, NECK = 846, BOX = [1809, 301, 528, 1220], ROOM = [1382, 150, 1400, 1700];
  const picture = async (/** @type {string} */ name) => createImageBitmap(await (await fetch(import.meta.resolve(`${SHEET}${name}`))).blob());
  const [supply, sand, grains, first, today] = await Promise.all([read("circulating_supply"), ...["sand.webp", "grains.webp", "first.webp", "today.webp"].map(picture)]);
  // (Lockdown Mode loads no face: Arial stands in.)
  await new FontFace("Condensed", `url(${import.meta.resolve("/assets/fonts/Archivo.core.woff2")})`, { weight: "100 900", stretch: "62% 125%" }).load().then((face) => /** @type {any} */ (globalThis.document ?? self).fonts.add(face), reportError);
  const face = (/** @type {number} */ size, width = "condensed") => `900 ${width} ${size}px Condensed, "Arial Narrow", Arial, sans-serif`;
  const day = (/** @type {string} */ date) => Date.parse(date) / 864e5, START = day("2009-01-03"), LAST = day("2026-12-29"), END_OF_ALL = day("2140-06-01"), HALVED = ["2012-11-28", "2016-07-09", "2020-05-11", "2024-04-20"].map(day), DREW = [day("2009-12-31"), day("2026-12-27")];
  const by = supply.slice(0, LAST - day("2009-01-01") + 1).map(Number), out0 = by[by.length - 1], left0 = 21e6 - out0;
  if (Math.floor(out0 / 1e4) !== 2013) throw new Error(`${out0} isn't the post's 20.13 million`);

  const clamp = (/** @type {number} */ x) => Math.max(0, Math.min(1, x)), mix = (/** @type {number} */ a, /** @type {number} */ b, /** @type {number} */ x) => a + (b - a) * x;
  const part = (/** @type {number} */ t, /** @type {number} */ from, /** @type {number} */ to) => clamp((t - from) / (to - from)), ease = (/** @type {number} */ x) => x * x * (3 - 2 * x);
  /** A smooth curve through points that never turns back between two of them (Fritsch-Carlson). */
  const curve = (/** @type {number[][]} */ p) => {
    const s = p.slice(1).map((q, i) => (q[1] - p[i][1]) / (q[0] - p[i][0])), m = p.map((_, i) => !i ? s[0] : i === s.length ? 0 : s[i - 1] * s[i] <= 0 ? 0 : 2 * s[i - 1] * s[i] / (s[i - 1] + s[i]));
    return (/** @type {number} */ t) => {
      if (t <= p[0][0]) return p[0][1];
      const i = p.findIndex((q) => t < q[0]) - 1; if (i < 0) return p[p.length - 1][1];
      const h = p[i + 1][0] - p[i][0], x = (t - p[i][0]) / h;
      return p[i][1] * (1 + 2 * x) * (1 - x) ** 2 + h * m[i] * x * (1 - x) ** 2 + p[i + 1][1] * x * x * (3 - 2 * x) + h * m[i + 1] * x * x * (x - 1);
    };
  };

  // When what happens: the full glass rests, so that its words are read; the sand is let go, strikes the floor, is 2026's; the years to come; the last grain is let go and lands.
  const GO = 1.5, STRIKE = 1.95, THERE = 9.15, ON = 10.55, LET = 12.45, OUT = 12.9, END = 14.4, HALF = [4.6, 5.95, 7.1, 8.1], NOW = 160, DONE = 186;
  const step = (DREW[1] - DREW[0]) / 150, at = (/** @type {number} */ d) => 10 + (d - DREW[0]) / step;
  const poured = curve([[STRIKE, 1], [2.95, 10], ...HALF.map((h, i) => [h, at(HALVED[i])]), [THERE, NOW]]);
  const YEAR = 365.2425, halvings = (/** @type {number} */ d) => 4 + (d - HALVED[3]) / (4 * YEAR);
  /** Everything that a second decides: the day, the moment of the drawing, how many exist. */
  const scene = (/** @type {number} */ t) => {
    if (t < STRIKE) return { d: START, n: 0, out: 0 };
    if (t < ON) { const n = poured(t), d = n >= NOW ? LAST : Math.max(START, DREW[0] + (n - 10) * step), i = Math.min(by.length - 1, d - day("2009-01-01")), k = Math.floor(i); return { d, n, out: mix(by[k], by[Math.min(by.length - 1, k + 1)], i - k) }; }
    if (t >= LET) return { d: END_OF_ALL, n: DONE, out: 21e6 };
    const x = part(t, ON, LET), d = mix(LAST, END_OF_ALL, x * x * (1.9 - .9 * x)), h = halvings(d), done = Math.floor(h), left = Math.min(left0, 21e6 * (.5 ** done - (h - done) * .5 ** (done + 1)));
    return { d, n: Math.min(DONE - .01, NOW + 26 * (1 - Math.cbrt(left / left0))), out: 21e6 - left };
  };

  // The glass's outline, for what stands behind it (4.31 points a millimetre).
  const bend = (/** @type {number[][]} */ q) => (/** @type {number} */ t) => [0, 1].map((k) => (1 - t) ** 3 * q[0][k] + 3 * (1 - t) ** 2 * t * q[1][k] + 3 * (1 - t) * t * t * q[2][k] + t ** 3 * q[3][k]);
  const side = [...Array.from({ length: 41 }, (_, i) => bend([[11, 0], [11, 11], [56, 30], [56, 69]])(i / 40)), ...Array.from({ length: 30 }, (_, i) => bend([[56, 69], [56, 99], [50, 118], [34, 118]])((i + 1) / 30))];
  const glass = new Path2D(); [...side.toReversed().map(([x, y]) => [x, -y]), ...side, ...side.toReversed().map(([x, y]) => [-x, y]), ...side.map(([x, y]) => [-x, -y])].forEach(([x, y], i) => glass[i ? "lineTo" : "moveTo"](AXIS + x * 4.31, NECK + y * 4.31)); glass.closePath();

  const behind = new OffscreenCanvas(W, H), b = /** @type {OffscreenCanvasRenderingContext2D} */ (behind.getContext("2d"));
  const zoom = curve([[0, .93], [GO, .97], [STRIKE, .98], [2.95, .93], [7.1, .98], [8.75, 1.46], [ON, 1.56], [ON + 1, .93], [OUT, .94], [END, .965]]);
  const say = (/** @type {number} */ n) => Math.floor(n).toLocaleString("en-US");
  const dice = (/** @type {number} */ i, /** @type {number} */ n) => { const v = Math.sin(i * 127.1 + n * 311.7) * 43758.5453; return v - Math.floor(v); };
  /** Moment i of a sheet onto the glass, or a strip of it, in the whole drawing's points. */
  const moment = (/** @type {typeof c} */ g, /** @type {ImageBitmap} */ sheet, /** @type {number[]} */ [w, h], /** @type {number} */ i, [x, y, wide, high] = [0, 0, BOX[2], BOX[3]]) => {
    const s = w / BOX[2]; g.drawImage(sheet, i % ACROSS * w + x * s, Math.floor(i / ACROSS) * h + y * s, wide * s, high * s, BOX[0] + x, BOX[1] + y, wide, high);
  };

  const draw = (/** @type {number} */ t) => {
    const { d, n, out } = scene(t), K = c.canvas.width / W, tick = Math.round(t * 30), i = KEPT.findLastIndex((k) => k <= n), next = Math.min(KEPT.length - 1, i + 1), frac = next > i ? (n - KEPT[i]) / (KEPT[next] - KEPT[i]) : 0;
    let z = zoom(t); for (const h of HALF) if (t >= h) z *= 1 + .028 * Math.exp(-9 * (t - h));
    const shake = t > STRIKE && t < STRIKE + .5 ? 9 * Math.exp(-10 * (t - STRIKE)) * Math.sin(55 * (t - STRIKE)) : 0;
    const X0 = 540 - AXIS * z, Y0 = mix(508, 540, part(z, .93, 1.52)) - NECK * z + shake;
    c.setTransform(K * z, 0, 0, K * z, K * X0, K * Y0); c.globalAlpha = 1; c.imageSmoothingQuality = "high";
    c.drawImage(first, .../** @type {[number, number, number, number]} */ (ROOM)); c.globalAlpha = mix(LIGHT[i], LIGHT[next], frac); c.drawImage(today, .../** @type {[number, number, number, number]} */ (ROOM));
    c.globalAlpha = 1; moment(c, sand, FRAME, i); if (frac > .01) (c.globalAlpha = frac), moment(c, sand, FRAME, next), (c.globalAlpha = 1);
    // The stream, taken in turn from the moments with as thick a one, so that it never stands still. Before it strikes it falls out of the neck.
    const strip = (/** @type {number} */ from, /** @type {number} */ to, /** @type {number} */ which) => { if (to > from) moment(c, sand, FRAME, which, [234, from, 84, to - from]); };
    if (t > GO && t < STRIKE) {
      const fell = part(t, GO, STRIKE), foot = 566 + (TIPS[1] - 566) * fell * fell;
      c.save(); c.beginPath(); c.moveTo(BOX[0] + 234, BOX[1]); for (let j = 0; j <= 14; j++) c.lineTo(BOX[0] + 234 + j * 6, BOX[1] + foot - 95 * Math.abs(j / 7 - 1) * Math.min(1, fell * 2) - 26 * dice(j, tick)); c.lineTo(BOX[0] + 318, BOX[1]); c.clip(); strip(530, foot, 1 + tick % 2); c.restore();
      c.fillStyle = "#f46a10"; for (let j = 0; j < 16; j++) { c.beginPath(); c.arc(AXIS - 9 + 26 * (dice(j + 20, tick) - .5), BOX[1] + Math.max(575, foot - 40 + 75 * dice(j + 50, tick) * fell), 1.6 + 1.6 * dice(j + 80, tick), 0, 7); c.fill(); }
    } else if (n > 1 && n < DONE - 1) {
      const edges = [1, ...HALVED.map((h) => at(h) + 1), NOW + 1, DONE], e = edges.findLastIndex((v) => v <= n), like = KEPT.flatMap((k, j) => k >= edges[e] && k < edges[e + 1] ? j : []), which = like[(tick * 7 + 3) % like.length];
      if (which) strip(600, Math.min(mix(TIPS[i], TIPS[next], frac), TIPS[which]) - 24, which);
    }
    // The last grain of all.
    if (t > LET && t < OUT) { const fell = part(t, LET, OUT) ** 2; c.fillStyle = "#ff7a14"; c.beginPath(); c.ellipse(AXIS, mix(NECK + 12, BOX[1] + TIPS[TIPS.length - 1], fell), 7, 7 + 12 * fell, 0, 0, 7); c.fill(); }

    // The year stands on the table, behind the glass and its sand.
    b.setTransform(1, 0, 0, 1, 0, 0); b.globalCompositeOperation = "source-over"; b.clearRect(0, 0, W, H); b.fillStyle = "#fff"; b.textAlign = "center";
    const near = part(z, .93, 1.5), size = mix(356, 330, near), foot = Y0 + 984 * z, wide = mix(178, 164, near), gap = mix(150, 196, near), high = size * .7; b.font = face(size, "extra-condensed");
    const y = new Date(d * 864e5).getUTCFullYear(), through = (d * 864e5 - Date.UTC(y, 0)) / (Date.UTC(y + 1, 0) - Date.UTC(y, 0)), fast = Math.abs(scene(Math.min(END, t + 1 / 30)).d - d) * 30 / YEAR, roll = t < STRIKE || t > THERE - .2 && t < ON || fast > 14 ? 0 : ease(part(through, .66, 1)), [now, then] = [String(y), String(y + 1)];
    b.save(); b.beginPath(); b.rect(0, foot - high - 6, W, high + 10); b.clip();
    for (let j = 0; j < 4; j++) {
      const x = 540 + (j < 2 ? -gap - wide * (1.5 - j) : gap + wide * (j - 1.5)), moves = now[j] !== then[j] ? roll : 0;
      b.fillText(now[j], x, foot - moves * high * 1.12); if (moves) b.fillText(then[j], x, foot + (1 - moves) * high * 1.12);
    }
    b.restore(); b.setTransform(z, 0, 0, z, X0, Y0); b.globalCompositeOperation = "destination-out"; b.globalAlpha = .3; b.fill(glass); b.globalAlpha = .75; b.lineWidth = 9; b.stroke(glass); b.globalAlpha = 1; moment(b, grains, GRAINS, i);
    c.setTransform(K, 0, 0, K, 0, 0); c.globalAlpha = .96; c.drawImage(behind, 0, 0); c.globalAlpha = 1;

    // What is said, under the glass.
    const shade = c.createLinearGradient(0, 925, 0, H); shade.addColorStop(0, "#1200"); shade.addColorStop(.45, "#100600a8"); shade.addColorStop(1, "#100600d8"); c.fillStyle = shade; c.fillRect(0, 925, W, H - 925);
    const early = t < STRIKE - .12, whole = early || t >= OUT, h = t < ON ? HALVED.filter((x) => x <= d).length : Math.floor(halvings(d)), rate = 7200 / 2 ** h, to = rate > 1000 ? 100 : rate >= 200 ? 25 : 1;
    const more = whole || rate < 1 ? "" : say(Math.round(rate / to) * to), number = whole ? "21 million" : t >= ON ? `${(Math.floor(out / 1e4) / 100).toFixed(2)} million` : say(out);
    const words = early ? "bitcoin still to come" : whole ? "bitcoin, and never more" : more ? `bitcoin, and about ${more} more a day` : "bitcoin, and less than 1 more a day";
    c.fillStyle = "#fff"; c.textAlign = "left";
    const hit = (/** @type {number[]} */ times) => { const s = times.findLast((v) => t >= v); return s === undefined ? 0 : Math.exp(-9 * (t - s)) * Math.cos(20 * (t - s)); };
    // (Each digit as wide as the widest, so that a running number stands still.)
    c.font = face(100); const digit = Math.max(...[..."0123456789"].map((ch) => c.measureText(ch).width)), width = [...number].reduce((w, ch) => w + (/\d/.test(ch) ? digit : c.measureText(ch).width), 0), big = Math.min(whole ? 228 : 206, 990 / width * 100), hop = 1 + .06 * hit([STRIKE - .12, THERE, OUT]);
    c.save(); c.translate(44, 1150); c.scale(hop, hop); c.font = face(big); let x = -big * .03;
    for (const ch of number) { const own = c.measureText(ch).width, w = /\d/.test(ch) ? digit * big / 100 : own; c.fillText(ch, x + (w - own) / 2, 0); x += w; }
    c.restore();
    // The words; the pace, which halves, in the sand's color.
    const [before, after] = more ? words.split(more) : [words, ""]; c.font = face(100); const small = Math.min(whole ? 84 : 74, 990 / c.measureText(words).width * 100); c.font = face(small); x = 46;
    c.fillText(before, x, 1232); x += c.measureText(before).width;
    if (more) { const w = c.measureText(more).width, s = 1 + .16 * hit(HALF); c.save(); c.translate(x + w / 2, 1232 - small * .36); c.scale(s, s); c.fillStyle = "#ff7a1a"; c.fillText(more, -w / 2, small * .36); c.restore(); c.fillStyle = "#fff"; c.fillText(after, x + w, 1232); }
  };
  return { seconds: END, draw };
}
