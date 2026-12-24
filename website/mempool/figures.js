// @ts-check
// Prices in figures of our own: each one is a single line with rounded turns, drawn as the queue is.

/** A figure is one unit wide and TALL high; MID is its middle, CUP where the ¢ begins and ends. */
const TALL = 1.72, MID = 0.86, CUP = [0.35, 1.37], THICK = 0.44, ROUND = 0.36, APART = 0.2;
/** Centre lines. A third number is that corner's own radius (a 5 with round ones is an S). @type {Record<string, number[][][]>} */
const FORMS = {
  0: [[[0, 0], [1, 0], [1, TALL], [0, TALL], [0, 0]]],
  1: [[[0.4, 0], [0.4, TALL]], [[0.1, 0.28], [0.28, 0.1]]],
  2: [[[0, 0], [1, 0], [1, MID], [0, MID], [0, TALL], [1, TALL]]],
  3: [[[0, 0], [1, 0], [1, TALL], [0, TALL]], [[0.22, MID], [1, MID]]],
  4: [[[0, 0], [0, MID], [1, MID]], [[1, 0], [1, TALL]]],
  5: [[[1, 0], [0, 0, 0], [0, MID, 0], [1, MID], [1, TALL], [0, TALL]]],
  6: [[[1, 0], [0, 0], [0, TALL], [1, TALL], [1, MID], [0, MID]]],
  7: [[[0, 0], [1, 0], [1, TALL]]],
  // Two rings, not a ring with a bar: the waist between them is what tells it from a 0.
  8: [[[0, 0], [1, 0], [1, MID], [0, MID], [0, 0]], [[0, MID], [1, MID], [1, TALL], [0, TALL], [0, MID]]],
  9: [[[1, MID], [0, MID], [0, 0], [1, 0], [1, TALL], [0, TALL]]],
  "¢": [[[0.88, CUP[0]], [0, CUP[0]], [0, CUP[1]], [0.88, CUP[1]]], [[0.5, 0.05], [0.5, CUP[0]]], [[0.5, CUP[1]], [0.5, TALL - 0.05]]],
  $: [[[1, 0.24], [0, 0.24], [0, MID], [1, MID], [1, 1.48], [0, 1.48]], [[0.5, 0], [0.5, 0.18]], [[0.5, 1.54], [0.5, TALL]]],
  ".": [[[0, TALL], [0.001, TALL]]],
  ",": [[[0, TALL], [0, TALL + 0.34]]],
};
/** Those that aren't one unit wide. @type {Record<string, number>} */
const WIDE = { 1: 0.4, "¢": 0.88, ".": 0, ",": 0 };

/** A path through the points, its turns rounded. A line that ends where it began is closed. @param {number[][]} points */
function path(points) {
  const closed = points.length > 2 && points[0].join() === points[points.length - 1].join(), p = closed ? points.slice(0, -1) : points, n = p.length;
  const toward = (/** @type {number[]} */ a, /** @type {number[]} */ b, /** @type {number} */ by) => {
    const far = Math.hypot(b[0] - a[0], b[1] - a[1]), k = Math.min(by, far / 2) / far;
    return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
  };
  let d = "";
  for (let i = 0; i < n; i++) {
    const at = p[i].slice(0, 2);
    if (!closed && (i === 0 || i === n - 1)) { d += `${i ? "L" : "M"}${at}`; continue; }
    const by = p[i][2] ?? ROUND, from = p[(i - 1 + n) % n], to = p[(i + 1) % n];
    const left = (at[0] - from[0]) * (to[1] - at[1]) - (at[1] - from[1]) * (to[0] - at[0]) > 0;
    d += `${d ? "L" : "M"}${toward(at, from, by)}A${by} ${by} 0 0 ${left ? 1 : 0} ${toward(at, to, by)}`;
  }
  return d + (closed ? "Z" : "");
}

/** @param {string} text */
export const drawable = (text) => /^[\d.,$¢]+$/.test(text);
/** A price as one path, and the box it fills. @param {string} text @returns {{ d: string, wide: number, high: number, thick: number }} */
export function figure(text) {
  let x = THICK / 2, d = "";
  for (const sign of text) {
    for (const line of FORMS[sign]) d += path(line.map(([a, b, ...own]) => [a + x, b + THICK / 2, ...own]));
    x += (WIDE[sign] ?? 1) + THICK + APART;
  }
  return { d, wide: x - THICK / 2 - APART, high: TALL + THICK, thick: THICK };
}
/** The same as an svg, as high as its box; a comma hangs below it, as below a line of text. @param {string} text */
export function figureSvg(text) {
  const { d, wide, high, thick } = figure(text);
  return `<svg overflow="visible" preserveAspectRatio="xMinYMin" viewBox="0 0 ${wide.toFixed(3)} ${high.toFixed(3)}" role="img" aria-label="${text}"><path d="${d}" fill="none" stroke="currentColor" stroke-width="${thick}" stroke-linecap="square" /></svg>`;
}
