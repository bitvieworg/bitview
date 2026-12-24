// @ts-check
// Where the pools founded in China say they are now: a pin for each hundredth of the past week's blocks they found. Those that
// name Singapore are held there, none stands in China, and those that name no place are adrift off the Earth, over no land and no sea.
import { lacquerOf } from "./colours.js";
import { codeOf, countryOf, shareOf } from "./data.js";
import { AXIS, GOLDEN, bearing, unit } from "./earth.js";
import { inks } from "./inks.js";
import { drawBead } from "./light.js";
import { drawGlobe, picture, word } from "./near.js";
import { COUNTRIES, PLACES } from "/assets/pools/places.js";
import { percent } from "./words.js";

/** China's hundredths by where their pools say they are: in Singapore, in China, and nowhere named. Together they are its share. */
function hundredths(/** @type {import("./data.js").Frame} */ week) {
  const all = Math.round(shareOf(week, COUNTRIES.CN) * 100), based = (/** @type {string} */ country) => Math.round(([...week.blocks].reduce((sum, [slug, n]) => sum + (codeOf(slug) === "CN" && countryOf(slug, "office") === country ? n : 0), 0) / week.total) * 100);
  const [there, home] = [based(COUNTRIES.SG), based(COUNTRIES.CN)];
  return { all, there, home, silent: Math.max(0, all - there - home) };
}
export function officeWords(/** @type {import("./data.js").Frame} */ week) {
  const { all, home } = hundredths(week);
  return { title: home ? "Where China’s pools say they are now" : "China’s pools don’t say they are in China", line: `Pools that began in China found ${all}% of the past week’s blocks, a pin for each 1%. This is where they say they are.` };
}
/** What the globe is turned to, and how much of its radius is seen above its middle: China whole. */
const FRONT = unit(113, 17), ABOVE = 0.75;
/** The most room under the globe for those adrift and their figure (px), and how far to each side of its foot they reach (radians). */
const ADRIFT = 168, ROUND = 0.8;

/** @param {HTMLElement} box @param {() => import("./data.js").Frame} week @param {import("./light.js").Surface} earth */
export const drawOffices = (box, week, earth) => picture(box, (pen, width, height) => {
  const { there, home, silent } = hundredths(week()), R = (height - Math.min(ADRIFT, height * 0.3)) / (1 + ABOVE), x = width / 2, y = R * ABOVE, lacquer = lacquerOf(COUNTRIES.CN), r = Math.max(5, 0.0155 * R);
  const at = drawGlobe(pen, earth, bearing(AXIS, FRONT), [x, y, R], height, [COUNTRIES.CN]), [sx, sy] = at(unit(.../** @type {[number, number]} */ (PLACES.singapore.at))), [cx, cy] = at(unit(103, 35));
  // (Held at one point, for that land is hardly larger: thin, or the stems run together into a cone.)
  const heads = Array.from({ length: there }, (_, i) => ({ x: sx + Math.cos(i * GOLDEN) * r * 1.22 * Math.sqrt(i + 0.5), y: sy - R * 0.2 + Math.sin(i * GOLDEN) * r * 1.22 * Math.sqrt(i + 0.5) }));
  Object.assign(pen, { lineWidth: 0.8, lineCap: "round", strokeStyle: inks.stem });
  pen.beginPath();
  for (const { x, y } of heads) pen.moveTo(sx, sy), pen.lineTo(x, y);
  pen.stroke();
  // Adrift under the Earth's rim, each its own way, as those found alone are further down. (Over the sea they were taken for a place near the Philippines by most readers, 12-24.)
  const loose = Array.from({ length: silent }, (_, i) => {
    const a = ((i + 0.5) / silent - 0.5) * 2 * ROUND, far = R + 20 + 44 * ((i * 0.618) % 1), way = ((i * 0.7549) % 1) * 2 * Math.PI;
    return { x: x + Math.sin(a) * far, y: y + Math.cos(a) * far, way };
  });
  Object.assign(pen, { lineWidth: r * 0.32, strokeStyle: inks.post });
  pen.beginPath();
  for (const { x, y, way } of loose) pen.moveTo(x, y), pen.lineTo(x + Math.cos(way) * r * 3, y + Math.sin(way) * r * 3);
  pen.stroke();
  for (const { x, y } of [...heads, ...loose]) drawBead(pen, x, y, r, lacquer);
  return word(cx, cy, `<b>${percent(home / 100)}</b>say China`, "on based") + word(sx, sy + 36, `<b>${percent(there / 100)}</b>say Singapore`, "on based") + word(x, height - 6, `<b>${percent(silent / 100)}</b>don’t say where`, "based foot");
});
