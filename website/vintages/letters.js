// @ts-check
// Vintages' own lettering: a letter is a full block, and thin cuts of the ground make it readable. It can be bent into any shape,
// the cuts stay equally thin: a word fills whatever room its data leaves. Outlines, so no font has to load.

/** Width, the block, the cuts. A cell is 100 wide and 100 high; "~" rounds the corner it stands before.
 * @type {Record<string, [number, number[][], number[][][]]>} a block point is [x, y, corner radius] */
const L = {
  0: [100, [[0, 0, 46], [100, 0, 46], [100, 100, 46], [0, 100, 46]], [[[50, 28], [50, 72]]]],
  1: [62, [[18, 0, 0], [62, 0, 0], [62, 100, 0], [18, 100, 0], [18, 42, 0], [0, 42, 0], [0, 22, 14]], []],
  2: [100, [[0, 0, 40], [100, 0, 46], [100, 60, 30], [84, 72, 6], [100, 72, 0], [100, 100, 0], [0, 100, 0], [0, 56, 30]], [[[-4, 35], [54, 35]], [[104, 70], [44, 70]]]],
  3: [98, [[0, 0, 30], [98, 0, 42], [98, 46, 20], [90, 50, 2], [98, 54, 20], [98, 100, 42], [0, 100, 30]], [[[-4, 33], [54, 33]], [[-4, 67], [54, 67]]]],
  4: [104, [[0, 0, 0], [104, 0, 0], [104, 100, 0], [56, 100, 0], [56, 76, 0], [0, 76, 0]], [[[52, -4], [52, 48]]]],
  5: [98, [[0, 0, 0], [98, 0, 0], [98, 30, 0], [78, 36, 4], [98, 40, 30], [98, 100, 44], [0, 100, 30]], [[[102, 33], [44, 33]], [[-4, 68], [54, 68]]]],
  6: [100, [[0, 0, 46], [100, 0, 30], [100, 100, 46], [0, 100, 46]], [[[104, 33], [44, 33]], [[40, 67], [60, 67]]]],
  7: [92, [[0, 0, 0], [92, 0, 0], [92, 34, 10], [62, 100, 0], [14, 100, 0], [44, 38, 0], [0, 38, 0]], []],
  8: [100, [[4, 0, 44], [96, 0, 44], [96, 46, 20], [92, 50, 2], [100, 54, 20], [100, 100, 46], [0, 100, 46], [0, 54, 20], [8, 50, 2], [4, 46, 20]], [[[38, 31], [62, 31]], [[38, 69], [62, 69]]]],
  9: [100, [[0, 0, 46], [100, 0, 46], [100, 100, 46], [0, 100, 30]], [[[40, 33], [60, 33]], [[-4, 67], [56, 67]]]],
  A: [108, [[24, 0, 20], [84, 0, 20], [108, 100, 0], [0, 100, 0]], [[[54, 28], [54, 46]], [[54, 74], [54, 104]]]],
  B: [98, [[0, 0, 0], [94, 0, 40], [94, 46, 20], [90, 50, 2], [98, 54, 20], [98, 100, 42], [0, 100, 0]], [[[36, 32], [58, 32]], [[36, 68], [58, 68]]]],
  C: [98, [[0, 0, 46], [98, 0, 40], [98, 100, 40], [0, 100, 46]], [[[102, 50], [44, 50]]]],
  D: [100, [[0, 0, 0], [100, 0, 48], [100, 100, 48], [0, 100, 0]], [[[48, 28], [48, 72]]]],
  E: [88, [[0, 0, 0], [88, 0, 0], [88, 100, 0], [0, 100, 0]], [[[92, 33], [42, 33]], [[92, 67], [42, 67]]]],
  F: [88, [[0, 0, 0], [88, 0, 0], [88, 64, 0], [46, 64, 0], [46, 100, 0], [0, 100, 0]], [[[92, 33], [42, 33]]]],
  H: [104, [[0, 0, 0], [104, 0, 0], [104, 100, 0], [0, 100, 0]], [[[52, -4], [52, 36]], [[52, 64], [52, 104]]]],
  I: [44, [[0, 0, 0], [44, 0, 0], [44, 100, 0], [0, 100, 0]], []],
  J: [82, [[36, 0, 0], [82, 0, 0], [82, 100, 44], [0, 100, 44], [0, 58, 0], [36, 58, 0]], []],
  K: [102, [[0, 0, 0], [102, 0, 0], [102, 22, 0], [82, 50, 6], [102, 78, 0], [102, 100, 0], [0, 100, 0]], [[[52, -4], [52, 34]], [[52, 66], [52, 104]]]],
  L: [82, [[0, 0, 0], [46, 0, 0], [46, 64, 0], [82, 64, 0], [82, 100, 0], [0, 100, 0]], []],
  M: [140, [[0, 0, 0], [140, 0, 0], [140, 100, 0], [0, 100, 0]], [[[70, -4], [70, 44]], [[44, 40], [44, 104]], [[96, 40], [96, 104]]]],
  N: [104, [[0, 0, 0], [104, 0, 0], [104, 100, 0], [0, 100, 0]], [[[71, -4], [71, 58]], [[33, 42], [33, 104]]]],
  O: [106, [[0, 0, 48], [106, 0, 48], [106, 100, 48], [0, 100, 48]], [[[53, 28], [53, 72]]]],
  P: [98, [[0, 0, 0], [98, 0, 42], [98, 72, 40], [46, 72, 0], [46, 100, 0], [0, 100, 0]], [[[38, 36], [60, 36]]]],
  G: [102, [[0, 0, 46], [102, 0, 34], [102, 100, 30], [0, 100, 46]], [[[106, 34], [44, 34]], [[46, 34], [46, 66]], [[44, 66], [74, 66]]]],
  R: [102, [[0, 0, 0], [98, 0, 42], [98, 54, 20], [90, 60, 4], [102, 100, 0], [0, 100, 0]], [[[38, 32], [60, 32]], [[52, 66], [52, 104]]]],
  S: [96, [[0, 0, 42], [96, 0, 30], [96, 100, 42], [0, 100, 30]], [[[100, 34], [42, 34]], [[-4, 66], [54, 66]]]],
  T: [90, [[0, 0, 0], [90, 0, 0], [90, 36, 0], [68, 36, 0], [68, 100, 0], [22, 100, 0], [22, 36, 0], [0, 36, 0]], []],
  Y: [104, [[0, 0, 0], [104, 0, 0], [104, 46, 20], [76, 66, 6], [76, 100, 0], [28, 100, 0], [28, 66, 6], [0, 46, 20]], [[[52, -4], [52, 38]]]],
  U: [104, [[0, 0, 0], [104, 0, 0], [104, 100, 46], [0, 100, 46]], [[[52, -4], [52, 66]]]],
  W: [144, [[0, 0, 0], [144, 0, 0], [130, 100, 14], [14, 100, 14]], [[[72, 104], [72, 52]], [[46, -4], [46, 58]], [[98, -4], [98, 58]]]],
  X: [104, [[0, 0, 0], [104, 0, 0], [104, 24, 0], [84, 50, 6], [104, 76, 0], [104, 100, 0], [0, 100, 0], [0, 76, 0], [20, 50, 6], [0, 24, 0]], [[[52, -4], [52, 32]], [[52, 68], [52, 104]]]],
  "-": [50, [[0, 38, 0], [50, 38, 0], [50, 64, 0], [0, 64, 0]], []],
  $: [96, [[0, 8, 40], [35, 8, 0], [35, -5, 0], [61, -5, 0], [61, 8, 0], [96, 8, 28], [96, 92, 40], [61, 92, 0], [61, 105, 0], [35, 105, 0], [35, 92, 0], [0, 92, 28]], [[[100, 37], [42, 37]], [[-4, 63], [54, 63]]]],
  "’": [30, [[0, 0, 6], [30, 0, 6], [30, 28, 0], [12, 44, 0], [12, 32, 0], [0, 32, 6]], []],
  ".": [34, [[0, 66, 6], [34, 66, 6], [34, 100, 6], [0, 100, 6]], []],
  ",": [34, [[0, 66, 6], [34, 66, 6], [34, 100, 0], [14, 118, 0], [14, 100, 0], [0, 100, 6]], []],
  "%": [120, [[0, 0, 24], [120, 0, 0], [120, 100, 24], [0, 100, 0]], [[[86, -4], [34, 104]], [[24, 22], [24, 34]], [[96, 66], [96, 78]]]],
  V: [104, [[0, 0, 0], [104, 0, 0], [78, 100, 18], [26, 100, 18]], [[[52, -4], [52, 58]]]],
};
const GAP = 7, SPACE = 40, STEP = 9;

/** The block's outline as points close enough together to bend. @param {number[][]} block */
function outline(block) {
  /** @type {number[][]} */ const out = [], n = block.length;
  const line = (/** @type {number[]} */ a, /** @type {number[]} */ b) => { const k = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / STEP)); for (let i = 0; i < k; i++) out.push([a[0] + ((b[0] - a[0]) * i) / k, a[1] + ((b[1] - a[1]) * i) / k]); };
  const toward = (/** @type {number[]} */ a, /** @type {number[]} */ b, /** @type {number} */ r) => { const d = Math.hypot(b[0] - a[0], b[1] - a[1]), t = Math.min(r, d / 2) / d; return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]; };
  for (let i = 0; i < n; i++) {
    const p = block[(i + n - 1) % n], a = block[i], b = block[(i + 1) % n], from = toward(a, p, a[2]), to = toward(a, b, a[2]);
    if (a[2]) for (let t = 0; t < 1; t += 0.1) { const u = 1 - t, k = 0.9; // a full corner, squarer than a circle
      const c1 = [from[0] + (a[0] - from[0]) * k, from[1] + (a[1] - from[1]) * k], c2 = [to[0] + (a[0] - to[0]) * k, to[1] + (a[1] - to[1]) * k];
      out.push([0, 1].map((j) => u * u * u * from[j] + 3 * u * u * t * c1[j] + 3 * u * t * t * c2[j] + t * t * t * to[j])); }
    line(to, toward(b, a, b[2]));
  }
  return out;
}

/** @typedef {{ blocks: number[][][], cuts: number[][][], flat: Path2D }} Word every point from 0 to 1 across and down the word */
/** @type {Map<string, Word>} */ const words = new Map();
/** A word's shapes, worked out once. @param {string} text @returns {Word} */
function word(text) {
  const known = words.get(text);
  if (known) return known;
  const wide = [...text].reduce((w, l) => w + (l === " " ? SPACE : L[l][0] + GAP), -GAP), flat = new Path2D();
  /** @type {number[][][]} */ const blocks = [], /** @type {number[][][]} */ cuts = []; let x = 0;
  const place = (/** @type {number[][]} */ points) => points.map(([px, py]) => [(x + px) / wide, py / 100]);
  for (const l of text) {
    if (l === " ") { x += SPACE; continue; }
    const block = place(outline(L[l][1]));
    blocks.push(block); block.forEach(([u, v], i) => (i ? flat.lineTo(u, v) : flat.moveTo(u, v))); flat.closePath();
    cuts.push(...L[l][2].map(place)); x += L[l][0] + GAP;
  }
  const made = { blocks, cuts, flat }; words.set(text, made);
  return made;
}

/** @typedef {{ ink: string, cut: string, pen: number }} Colours cut: the ground's own colour, so a cut may run past its letter */

/** Writes TEXT straight in a box, or on its side in it, read downwards. @param {CanvasRenderingContext2D} c @param {string} text @param {{ x: number, y: number, w: number, h: number }} box @param {Colours} colours @param {boolean} [side] */
export function stamp(c, text, { x, y, w, h }, { ink, cut, pen }, side = false) {
  if (w <= 0 || h <= 0) return;
  const { flat, cuts } = word(text), at = (/** @type {number[]} */ [u, v]) => (side ? [x + w * (1 - v), y + h * u] : [x + w * u, y + h * v]);
  c.save(); side ? c.transform(0, h, -w, 0, x + w, y) : c.transform(w, 0, 0, h, x, y);
  c.fillStyle = ink; c.fill(flat); c.restore();
  c.beginPath(); for (const [a, b] of cuts) { const [ax, ay] = at(a), [bx, by] = at(b); c.moveTo(ax, ay); c.lineTo(bx, by); }
  c.strokeStyle = cut; c.lineWidth = pen; c.stroke();
}

/** Writes TEXT bent by AT, which takes a place in the word (0 to 1 across, 0 to 1 down) and answers where it is on the canvas.
 * @param {CanvasRenderingContext2D} c @param {string} text @param {(u: number, v: number) => number[]} at @param {Colours} colours */
export function bend(c, text, at, { ink, cut, pen }) {
  const { blocks, cuts } = word(text);
  c.beginPath();
  for (const block of blocks) { block.forEach(([u, v], i) => { const [x, y] = at(u, v); i ? c.lineTo(x, y) : c.moveTo(x, y); }); c.closePath(); }
  c.fillStyle = ink; c.fill();
  c.beginPath();
  for (const [a, b] of cuts) for (let k = 0; k <= 6; k++) { const [x, y] = at(a[0] + ((b[0] - a[0]) * k) / 6, a[1] + ((b[1] - a[1]) * k) / 6); k ? c.lineTo(x, y) : c.moveTo(x, y); }
  c.strokeStyle = cut; c.lineWidth = pen; c.stroke();
}
