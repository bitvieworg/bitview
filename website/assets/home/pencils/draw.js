// @ts-check
// The Blog's pencils on a share card (../share.js), each as long as it is told with its day stamped in gold, put together from one drawing of ten, the scene of Home's picture. They were drawn once at full length, in the sun
// and out of it, and so was the paper they stand on. A shorter pencil is the same one with its point moved down and its body cut; where one keeps the sun
// off the paper or off another is worked out from where the sun and the eye stand, so every shadow is as long as what throws it.

/** The scene, in its own lengths: a pencil's full length and its point's, its half width, how far apart they stand, the paper's bend up behind them, the eye, what it looks at, the height it sees, and the way to the sun with how far it spreads. */
const FULL = 3.07, POINT = 0.78, HALF = 0.154, TIP = 0.012, APART = 0.345, BEND = [0.9, 1.2], EYE = [-3.44, -15, 3.6], TO = [0, 1.1], SEES = 19.2, SUN = [6, -3.6, 5], SPREAD = 0.02;
/** How many places the drawing has, how much of the full length the tallest is (its point clears Bitview's mark), the shortest any is, over how much the point's drawing gives way to the body's; and, in the drawing's pixels, how large a day is stamped and how high one may reach, under Bitview's mark. */
const PLACES = 10, TALLEST = 0.945, LEAST = 0.04, FADE = 0.2, STAMP = 48, CEILING = 128;
/** Where in a row its shade is read, in rows: the paper lies so flat to the eye that one is deep. */
const DEPTHS = [-0.375, -0.125, 0.125, 0.375];

const flat = Math.hypot(SUN[0], SUN[1]), sx = SUN[0] / flat, sy = SUN[1] / flat, sz = SUN[2] / flat, slope = Math.hypot(1, sz);
const LINEAR = Float32Array.from({ length: 256 }, (_, i) => ((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))(i / 255));
const SHOWN = Uint8ClampedArray.from({ length: 4097 }, (_, i) => ((c) => 255 * (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055))(i / 4096) + 0.5);
const middle = (/** @type {number} */ i, /** @type {number} */ n) => (i - n + 1) * APART;

/** How much of the sun reaches (x, y, z) past the `i`th of the pencils `long`. @param {number} x @param {number} y @param {number} z @param {ArrayLike<number>} long @param {number} i */
function past(x, y, z, long, i) {
  const dx = middle(i, long.length) - x, way = dx * sx - y * sy;
  if (way <= 0) return 1;
  const aside = Math.abs(dx * sy + y * sx), wide = Math.min(HALF, TIP + ((HALF - TIP) * (long[i] - z - way * sz)) / POINT), disc = way * slope * SPREAD;
  // (The part of the sun's disc behind it there: a thin point hides less of it the farther it is.)
  return wide <= 0 ? 1 : 1 - part((wide - aside) / disc) + part((-wide - aside) / disc);
}
const part = (/** @type {number} */ at) => (at < -0.5 ? 0 : at > 0.5 ? 1 : at + 0.5);

/** A row of pencils: each a percent of the tallest, with its day; the `red`th red, held against the `against`th. @typedef {{ pencils: number[], days: string[], red: number, against: number }} Row */
/** Draws a row on `canvas`, its last in the drawing's last place; fewer than six stand apart. @param {HTMLCanvasElement} canvas @param {Row} row */
export async function draw(canvas, { pencils, days, red: redth, against }) {
  const last = pencils.length - 1, apart = Math.max(1, Math.min(4, Math.floor((PLACES - 1) / last))), n = Math.max(PLACES, last + 1), placeOf = (/** @type {number} */ i) => n - 1 - (last - i) * apart, red = placeOf(redth), long = new Float64Array(n).fill(-9);
  for (const [i, percent] of pencils.entries()) long[placeOf(i)] = Math.max((percent / 100) * TALLEST, LEAST) * FULL;
  const [lit, dim, sunny, shady, bareSunny, bareShady] = await Promise.all(["lit", "dim", "paper-lit", "paper-dim", "clear-lit", "clear-dim"].map(async (name) => {
    const image = Object.assign(new Image(), { src: new URL(`${name}.webp`, import.meta.url).href });
    await image.decode();
    const { canvas: { width, height }, ...rest } = pixels(image);
    return { width, height, ...rest };
  }));
  const { width: W, height: H } = lit;
  // (The red one was drawn last: where another is red, the two are read from each other's place; and those before the drawing's first from as many places on.)
  const aside = Array.from(long, (_, i) => (i === red ? n - 1 - i : i === n - 1 ? red - i : i < n - PLACES ? n - PLACES : 0) * APART);
  // (The eye: straight ahead, up, and what a pixel is wide.)
  const far = Math.hypot(TO[0] - EYE[1], TO[1] - EYE[2]), ay = (TO[0] - EYE[1]) / far, az = (TO[1] - EYE[2]) / far, k = Math.tan((SEES * Math.PI) / 360) / (H / 2);
  canvas.width = W, canvas.height = H;
  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), out = context.createImageData(W, H), to = out.data;
  /** The row a height is seen at, at the pencils' front. @param {number} z */
  const rowOf = (z) => { const dy = -HALF - EYE[1], dz = z - EYE[2]; return H / 2 - 0.5 - (dz * ay - dy * az) / (dy * ay + dz * az) / k; };
  const sun = new Float32Array(W), one = new Float32Array(W);
  for (let row = 0; row < H; row++) {
    const v = (H / 2 - row - 0.5) * k, ry = ay - v * az, rz = az + v * ay;
    // (The paper is seen so flat that a row of it is deep: read at four depths.)
    sun.fill(0);
    for (const off of DEPTHS) {
      const [t, y, z] = meets(ay - (v + off * k) * az, az + (v + off * k) * ay), column = (/** @type {number} */ x) => (x - EYE[0]) / t / k + W / 2 - 0.5;
      one.fill(1);
      // (A pencil's shade is a strip of the row: those columns alone are read.)
      for (let i = 0; i < n; i++) {
        const x = middle(i, n) + (y * sx) / sy, reach = (HALF + 0.1) / Math.abs(sy);
        for (let col = Math.max(0, Math.ceil(column(x - reach))), end = Math.min(W - 1, column(x + reach)); col <= end; col++) one[col] *= past(EYE[0] + t * (col + 0.5 - W / 2) * k, y, z, long, i);
      }
      for (let col = 0; col < W; col++) sun[col] += one[col] / DEPTHS.length;
    }
    const front = (-HALF - EYE[1]) / ry, high = EYE[2] + front * rz;
    // (Each pencil's point at full length is as far from the tip as this row is from its own; and how much of this row is still its body, drawn where it stands: the point's drawing has the scallops down to its foot.)
    const rows = Array.from(long, (l) => rowOf(high + FULL - l)), bodies = Array.from(long, (l) => Math.min(1, Math.max(0, (l - POINT - 0.03 - high) / FADE)));
    // (Which pencil a column is on is read at their middle, where their edges are seen.)
    for (let col = 0; col < W; col++) {
      const u = (col + 0.5 - W / 2) * k, at = (row * W + col) * 4;
      let r = shade(sunny.data[at], shady.data[at], sun[col]), g = shade(sunny.data[at + 1], shady.data[at + 1], sun[col]), b = shade(sunny.data[at + 2], shady.data[at + 2], sun[col]);
      const x = EYE[0] - (EYE[1] / ry) * u, i = Math.round(x / APART) + n - 1;
      // (The paper was drawn beside ten tall ones, and without any: it is so much of the second as is missing of the ten there, the nearest first.)
      let all = 0, gone = 0;
      for (let j = n - PLACES; j < n; j++) { const near = 1 / (1 + (j - x / APART - n + 1) ** 2); all += near, gone += near * Math.min(1, Math.max(0, high - long[j] + 0.5)); }
      const bare = gone / all, away = (/** @type {number} */ c) => shade(bareSunny.data[at + c], bareShady.data[at + c], sun[col]);
      if (bare) r += (away(0) - r) * bare, g += (away(1) - g) * bare, b += (away(2) - b) * bare;
      if (i >= 0 && i < n && rows[i] >= 0 && high < long[i] + 0.05) {
        // (Its point is read as far up as it is drawn, and as far aside as that height stands from the middle of the eye.)
        const moved = (aside[i] * ry) / EYE[1], v2 = (H / 2 - rows[i] - 0.5) * k, side = ((u - moved) * (ay - v2 * az)) / ry / k + W / 2 - 0.5, up = Math.floor(rows[i]), left = Math.floor(side), down = rows[i] - up, right = side - left, p = (up * W + left) * 4, body = bodies[i];
        const stands = col - moved / k, b0 = Math.floor(stands), over = stands - b0, q = (row * W + b0) * 4;
        let clear = read(lit.data, 3, q, over, p, W * 4, right, down, body);
        if (high < 0.03) clear = Math.min(clear, lit.data[q + 3]);
        if (clear > 0) {
          const off = x - middle(i, n), reached = i + 1 < n ? past(x, -Math.sqrt(Math.max(0, HALF * HALF - off * off)), high, long, i + 1) : 1;
          for (let c = 0; c < 3; c++) {
            const its = shade(read(lit.data, c, q, over, p, W * 4, right, down, body), read(dim.data, c, q, over, p, W * 4, right, down, body), reached);
            if (c === 0) r += ((its - r) * clear) / 255; else if (c === 1) g += ((its - g) * clear) / 255; else b += ((its - b) * clear) / 255;
          }
        }
      }
      to[at] = SHOWN[(r * 4096) | 0], to[at + 1] = SHOWN[(g * 4096) | 0], to[at + 2] = SHOWN[(b * 4096) | 0], to[at + 3] = 255;
    }
  }
  context.putImageData(out, 0, 0);

  // Each one's day is stamped along its body from its foot up, as a maker's name is; where the body is too short, it stands over the point, dark on the paper.
  const font = `600 ${STAMP}px ${getComputedStyle(canvas).fontFamily}`;
  await document.fonts.load(font);
  Object.assign(context, { font, textBaseline: "middle", letterSpacing: "1px" });
  /** Where on the canvas the front of a pencil is seen at a height. */
  const seen = (/** @type {number} */ place, /** @type {number} */ z) => [W / 2 + (middle(place, n) - EYE[0]) / ((-HALF - EYE[1]) * ay + (z - EYE[2]) * az) / k, rowOf(z)];
  for (const [i, day] of days.entries()) {
    const place = placeOf(i), body = long[place] - POINT, foot = seen(place, 0.05), top = seen(place, Math.max(body + 0.07, 0.05)), tip = seen(place, long[place]), upright = seen(place, FULL), turn = Math.atan2(upright[1] - foot[1], upright[0] - foot[0]);
    const [, words] = /** @type {RegExpExecArray} */ (/^(.+?)(?:,? \d{4})?$/.exec(day)), fits = (/** @type {string} */ said) => context.measureText(said).width < foot[1] - top[1];
    const stamp = (/** @type {string} */ said, /** @type {number[]} */ [x, y], /** @type {string} */ colour) => { context.save(), context.translate(x, y), context.rotate(turn), (context.fillStyle = colour), context.fillText(said, 0, 2), context.restore(); };
    // (One of the two that are compared keeps its year, over its point if it must; over another's a year would read as its height.)
    const both = i === redth || i === against, inside = fits(day) ? day : fits(words) ? words : "", over = both ? day.slice(inside.length).replace(/^,? /, "") : inside ? "" : words;
    if (over && tip[1] - 14 - context.measureText(over).width < CEILING) throw new Error(`the pencil of ${day} has no room for its day`);
    stamp(inside, foot, i === redth ? "#ffedc8" : "#e9bd62");
    stamp(over, [tip[0], tip[1] - 14], i === redth ? "#b8330c" : "#171310");
  }
}

/** Where the way (ry, rz) from the eye meets the paper: how far along it, and there. Its floor, else its wall, else its bend. @param {number} ry @param {number} rz */
function meets(ry, rz) {
  let t = rz < 0 ? -EYE[2] / rz : Infinity;
  if (EYE[1] + t * ry > BEND[0]) {
    t = (BEND[0] + BEND[1] - EYE[1]) / ry;
    if (EYE[2] + t * rz < BEND[1]) {
      const a = EYE[1] - BEND[0], b = EYE[2] - BEND[1], A = ry * ry + rz * rz, B = a * ry + b * rz;
      t = (-B + Math.sqrt(B * B - A * (a * a + b * b - BEND[1] ** 2))) / A;
    }
  }
  return [t, EYE[1] + t * ry, EYE[2] + t * rz];
}

/** One channel of a drawing: `body` of it from where it stands, `over` past the pixel at `at`, the rest between the four pixels at `p`, where its point was drawn. @param {Uint8ClampedArray} from @param {number} c @param {number} at @param {number} over @param {number} p @param {number} line @param {number} right @param {number} down @param {number} body */
function read(from, c, at, over, p, line, right, down, body) {
  const its = from[at + c] * (1 - over) + from[at + 4 + c] * over;
  if (body === 1) return its;
  const q = p + line, point = (from[p + c] * (1 - right) + from[p + 4 + c] * right) * (1 - down) + (from[q + c] * (1 - right) + from[q + 4 + c] * right) * down;
  return point * (1 - body) + its * body;
}

/** A colour part-way out of the sun, in light. @param {number} lit @param {number} dim @param {number} sun */
const shade = (lit, dim, sun) => { const d = LINEAR[Math.round(dim)]; return d + (LINEAR[Math.round(lit)] - d) * sun; };
const pixels = (/** @type {HTMLImageElement} */ image) => {
  const canvas = new OffscreenCanvas(image.naturalWidth, image.naturalHeight), context = /** @type {OffscreenCanvasRenderingContext2D} */ (canvas.getContext("2d"));
  context.drawImage(image, 0, 0);
  return { canvas, data: context.getImageData(0, 0, canvas.width, canvas.height).data };
};
