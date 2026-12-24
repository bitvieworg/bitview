// @ts-check
// The number that stands in the upper glass, drawn once for both glasses: the live one refracts it, the filmed one shows it as it is.

const LETTERS = `"HelveticaNeue-CondensedBlack", "Helvetica Neue Condensed Black", "Avenir Next Condensed", "Arial Narrow", sans-serif`;
const DIGITS = 0.052, WORDS = 0.0275, UNDER = 0.036; // in shares of the picture's height: its letters and the room between its lines, those of the number in the sand (.down in the page), so that neither reads as the whole
const FOOT = 0.236, ROUND = 0.253; // where its digits stand, and the curve it's written on
const BENT = [0.003, 0.033]; // the live glass's wall shows its digits higher and the words under them lower: where to write them so that they stand as in the still picture
const TILT = Math.sin((12 * Math.PI) / 180); // the eye looks down this much, so what's written round a glass hangs lower in the middle
const FINE = 3; // the flat letters are drawn this much bigger, so that every column of the round ones takes whole columns of them (WebKit draws stripes from parts of one)

/** @param {number} w @param {number} h the picture's size in pixels @param {string} words @param {string} under @param {boolean} live for the live glass: white on black, and placed for its wall */
export function numberPicture(w, h, words, under, live = false) {
  const r = ROUND * h, half = Math.floor(r * 0.8), foot = (live ? FOOT + BENT[0] : FOOT) * h, middle = Math.round(r * FINE), low = Math.round(0.36 * h);
  const flat = new OffscreenCanvas(middle * 2, low * FINE), pen = /** @type {OffscreenCanvasRenderingContext2D} */ (flat.getContext("2d"));
  pen.textAlign = "center", pen.fillStyle = live ? "#fff" : "#eceeee"; // (as light as the live glass shows it)
  pen.setTransform(FINE, 0, 0, FINE, middle, foot * FINE);
  pen.font = `900 ${h * DIGITS}px ${LETTERS}`, pen.fillText(words, 0, 0);
  pen.font = `700 ${h * WORDS}px -apple-system, system-ui, sans-serif`, pen.fillText(under, 0, h * (live ? BENT[1] : UNDER));
  const page = new OffscreenCanvas(w, h), out = /** @type {OffscreenCanvasRenderingContext2D} */ (page.getContext("2d")), left = Math.round(w / 2);
  if (live) out.fillStyle = "#000", out.fillRect(0, 0, w, h);
  // Column by column round the curve: towards its sides the digits grow narrower and rise a little.
  for (let x = -half; x < half; x++) {
    const a = Math.asin(x / r), from = Math.round(a * r * FINE), to = Math.round(Math.asin((x + 1) / r) * r * FINE);
    out.drawImage(flat, middle + from, 0, to - from, low * FINE, left + x, -r * (1 - Math.cos(a)) * TILT, 1, low);
  }
  return page;
}
