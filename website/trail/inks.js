// @ts-check
// The page's colours: its own for the lettering, read off its styles, and the land's, from little to the day's most.
// Both read again when the reader's light or dark changes.
import { inksOf } from "/assets/inks.js";
import { clamp } from "./words.js";

// The land's ramps, stops of [at, red, green, blue]: what stands at a price (`land`), what left it in a change (`water`),
// what the past fades into (`fog`), and how light the ages of coin are.
const RAMPS = {
  light: {
    land: [[0, 221, 223, 217], [0.04, 212, 207, 218], [0.09, 194, 176, 198], [0.14, 195, 159, 171], [0.19, 156, 114, 141], [0.23, 138, 191, 164], [0.34, 88, 161, 117], [0.5, 81, 140, 86], [0.6, 147, 160, 83], [0.68, 195, 159, 86], [0.75, 167, 116, 69], [0.81, 123, 80, 60], [0.87, 95, 81, 76], [0.91, 94, 96, 103], [0.94, 77, 80, 88], [0.97, 63, 66, 75], [1, 52, 55, 64]],
    water: [[0, 204, 222, 223], [0.1, 172, 208, 212], [0.22, 136, 186, 196], [0.36, 101, 161, 180], [0.52, 75, 134, 161], [0.68, 60, 110, 139], [0.82, 50, 91, 118], [0.92, 43, 78, 102], [1, 38, 68, 88]],
    fog: [227, 229, 223],
    ages: 0.7,
  },
  dark: {
    land: [[0, 2, 34, 31], [0.04, 54, 49, 78], [0.09, 113, 75, 102], [0.14, 158, 94, 103], [0.19, 116, 58, 83], [0.23, 0, 68, 51], [0.34, 10, 113, 68], [0.5, 71, 139, 75], [0.6, 132, 153, 84], [0.68, 190, 163, 94], [0.75, 160, 112, 74], [0.81, 101, 78, 70], [0.87, 92, 94, 94], [0.91, 164, 168, 166], [0.94, 222, 225, 221], [0.97, 247, 248, 245], [1, 255, 255, 252]],
    water: [[0, 108, 185, 190], [0.1, 68, 168, 180], [0.22, 40, 149, 167], [0.36, 25, 128, 151], [0.52, 16, 105, 133], [0.68, 13, 83, 110], [0.82, 11, 66, 88], [0.92, 10, 55, 72], [1, 9, 47, 62]],
    fog: [0, 0, 0],
    ages: 0.86,
  },
};
const NAMES = /** @type {const} */ (["background", "foreground", "muted", "price", "line", "halo", "reference", "mesh", "axis", "wash", "water-cap"]);
export const inks = inksOf(NAMES);
/** The land's colours already worked out, by their bands. @type {Map<number, string>} */
const made = new Map();

const dark = matchMedia("(prefers-color-scheme: dark)");
const rampsNow = () => (dark.matches ? RAMPS.dark : RAMPS.light);
let ramps = rampsNow();
/** Calls `redraw` each time the colours change. */
export const onInks = (/** @type {() => void} */ redraw) =>
  dark.addEventListener("change", () => {
    Object.assign(inks, inksOf(NAMES));
    ramps = rampsNow();
    made.clear();
    redraw();
  });

/** A land colour as shown: 1.28 times as saturated, 1.1 times the contrast. */
function vivid(/** @type {number[]} */ [red, green, blue]) {
  const grey = 0.213 * red + 0.715 * green + 0.072 * blue;
  return `rgb(${[red, green, blue].map((channel) => Math.round(clamp(clamp(grey + 1.28 * (channel - grey), 0, 255) * 1.1 - 12.75, 0, 255))).join(" ")})`;
}
export const PRICE = vivid([255, 59, 48]), PRICE_UNDER = vivid([36, 11, 9]);

/**
 * The land's colour where it stands `height` high (0 to 1, 1 the day's most), under a light of `shade`, faded into the past
 * by `fade`; `below`, what left in a change. Kept by bands finer than the eye: a frame asks for thousands.
 */
export function landColor(/** @type {number} */ height, shade = 1, fade = 1, below = false) {
  const at = Math.round(clamp(height, 0, 1) * 192), light = Math.round(clamp(shade, 0.55, 1.14) * 64), faded = Math.round(fade * 100), key = ((at * 100 + light) * 101 + faded) * 2 + Number(below), kept = made.get(key);
  if (kept) return kept;
  const stops = below ? ramps.water : ramps.land, value = at / 192, next = Math.max(1, stops.findIndex(([from]) => value <= from)), low = stops[next - 1], high = stops[next], part = (value - low[0]) / (high[0] - low[0]);
  const color = vivid([1, 2, 3].map((i) => Math.round(clamp((low[i] + (high[i] - low[i]) * part) * (light / 64) * fade + ramps.fog[i - 1] * (1 - fade), 0, 255))));
  made.set(key, color);
  return color;
}

/** A ramp as a gradient's stops in CSS, from little to most; `below`, from most to little. */
export const rampStops = (below = false) => (below ? ramps.water.map(([at, ...color]) => `${vivid(color)} ${((1 - at) * 100).toFixed(1)}%`).reverse() : ramps.land.map(([at, ...color]) => `${vivid(color)} ${(at * 100).toFixed(1)}%`)).join(", ");

/** The colour of an age of coin, from the newest (0) to the oldest (1). */
export const ageColor = (/** @type {number} */ age) => `oklch(${(ramps.ages - 0.4 * age * (1 - age) - 0.06 * age).toFixed(3)} ${(0.17 - 0.07 * age * age).toFixed(3)} ${((435 - 235 * age) % 360).toFixed(1)})`;
