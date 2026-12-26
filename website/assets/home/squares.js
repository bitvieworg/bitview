// @ts-check
// Calendar's poster, drawn by the page: a row a year, the newest last, a square a month, every day a thread in it, the lighter the nearer its close stood to the highest so far; what is still to come is a dim square.
// The rows are as many whatever the year: on 1 January the oldest goes. The colours are the drawn picture's own, read from it: one stop each tenth of the highest close, from 10% to 100%, then a new highest.
const HEAT = "401b0b 50240e 72330f 95420e b8570f d66d12 ed8a28 fbad50 ffd088 fff3d8 fff9ec".split(" ").map((h) => [0, 2, 4].map((k) => parseInt(h.slice(k, k + 2), 16))), TO_COME = "#2b140a";
/** Where the squares lie in each picture, in its own points: the picture's size, the first square's corner, from one to the next, a square's size, its corners' radius, how many years. */
const CUTS = { tall: { size: [800, 1200], at: [44, 60], step: [59.9, 55.1], square: [53.2, 49], round: 6, years: 15 }, wide: { size: [1600, 900], at: [800, 71], step: [61.3, 63.7], square: [54, 57], round: 7, years: 12 } };
/** The first day of the prices, 1 January 2009. */ const FIRST = Date.UTC(2009, 0, 1), DAY = 864e5;

/** @param {number} share of the highest close so far; 1: a new highest */
function heat(share) {
  if (share >= 1) return HEAT[10];
  const x = Math.max(0, Math.min(9, ((share - 0.1) / 0.9) * 9)), k = Math.min(8, Math.floor(x));
  return HEAT[k].map((c, q) => c + (HEAT[k + 1][q] - c) * (x - k));
}
/** Draws every square over its picture; nothing between them. @param {HTMLCanvasElement} canvas as large as the picture @param {(number | null)[]} closes every day's, from 1 January 2009; the last is today's @param {keyof typeof CUTS} cut */
export function draw(canvas, closes, cut) {
  const { size, at, step, square, round, years } = CUTS[cut], scale = (canvas.clientWidth * devicePixelRatio) / size[0], c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  let high = 0;
  const days = closes.map((v) => (v ? heat(v / (high = Math.max(high, v))) : null)), last = new Date(FIRST + (closes.length - 1) * DAY).getUTCFullYear();
  canvas.width = Math.round(size[0] * scale); canvas.height = Math.round(size[1] * scale); c.scale(scale, scale);
  for (let row = 0; row < years; row++) for (let month = 0; month < 12; month++) {
    const x = at[0] + month * step[0], y = at[1] + row * step[1], year = last - years + 1 + row, from = (Date.UTC(year, month, 1) - FIRST) / DAY, n = (Date.UTC(year, month + 1, 1) - FIRST) / DAY - from;
    // One gradient a square, a stop in the middle of each day: neighbouring days run into each other, as threads do. Where the days end, so does it.
    const run = c.createLinearGradient(x, 0, x + square[0], 0);
    for (let d = 0; d < n; d++) { const day = days[from + d]; run.addColorStop((d + 0.5) / n, day ? `rgb(${day.map(Math.round)})` : TO_COME); if (day && !days[from + d + 1] && from + d + 1 >= days.length) { run.addColorStop((d + 1) / n, `rgb(${day.map(Math.round)})`); run.addColorStop((d + 1) / n, TO_COME); } }
    c.fillStyle = run; c.beginPath(); c.roundRect(x, y, square[0], square[1], round); c.fill();
  }
}
