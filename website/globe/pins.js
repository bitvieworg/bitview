// @ts-check
// Where pins stand, one to a hundredth of a frame's blocks, so that a country has as many as its figure says: over the land
// of the country their pool was founded in, in one order for all the years, whose first few are spread as evenly as all of
// them (stands.js). So a year with a larger share only adds pins between those that stand, and one with a smaller takes the last away.
import { KINDS } from "./colours.js";
import { codeOf, offGlobe, shareOf } from "./data.js";
import { OUTLINES } from "./countries.js";
import { AXIS, bearing, normal, sum, unit } from "./earth.js";
import { STANDS } from "./stands.js";
import { COUNTRIES } from "/assets/pools/places.js";

/** @typedef {import("./data.js").Frame} Frame */
/** @typedef {import("./earth.js").Vector} Vector */

/** A country's largest piece of land, as longitudes and latitudes. */
export const mainland = (/** @type {string} */ code) => (OUTLINES[code]?.toSorted((a, b) => b.length - a.length)[0] ?? []).map((tenth) => tenth / 10);

/** Taiwan, and how near to it no country's name comes (a cosine), or it would be read as the island's. */
export const APART = { at: unit(121, 23.7), near: Math.cos((7 * Math.PI) / 180) };

/** The line round a country's land, closed. @returns {Vector[]} */
export function outlineOf(/** @type {string} */ country) {
  const ring = mainland(Object.entries(COUNTRIES).find(([, name]) => name === country)?.[0] ?? "");
  return Array.from({ length: ring.length / 2 + 1 }, (_, i) => unit(ring[(2 * i) % ring.length], ring[(2 * i + 1) % ring.length]));
}

/** Every frame's plan, the past week's last, and each country's places. @returns {{ stands: Record<string, Vector[]>, plans: import("./scene.js").Plan[] }} */
export function planned(/** @type {Frame[]} */ frames) {
  const counts = frames.map((frame) => {
    const pins = /** @type {Record<string, number>} */ ({});
    for (const [slug, n] of frame.blocks) if (codeOf(slug)) pins[codeOf(slug) ?? ""] = (pins[codeOf(slug) ?? ""] ?? 0) + n;
    return Object.fromEntries(Object.entries(pins).map(([code, n]) => [COUNTRIES[/** @type {keyof typeof COUNTRIES} */ (code)], Math.round((n / frame.total) * 100)]));
  });
  const stands = Object.fromEntries(Object.entries(COUNTRIES).flatMap(([code, name]) => {
    const most = Math.max(...counts.map((pins) => pins[name] ?? 0));
    return most ? [[name, STANDS[code].slice(0, most)]] : [];
  }));
  const plans = frames.map((frame, i) => {
    const { shown, hundredths } = offGlobe(frame), share = (/** @type {string} */ name) => shareOf(frame, name);
    return {
      pins: counts[i], left: hundredths / 100, among: KINDS.flatMap(({ code, name }) => (code && !shown.has(name) && counts[i][name] ? [name] : [])),
      shares: Object.fromEntries(Object.keys(counts[i]).map((name) => [name, share(name)])),
      countries: [...shown].map((name) => ({ name, share: share(name), at: bearing(AXIS, normal(sum(stands[name]))) })).sort((a, b) => b.share - a.share),
    };
  });
  return { stands, plans };
}
