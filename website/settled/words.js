// @ts-check
// Every figure on /settled/ and the words it stands in: for the page as it is built (scripts/settled/page.mjs), for its live figures (settled.js), and for Home and the share card (assets/home/lines.js).

/** Counted by hand from the chain, whole, up to `block`, until Bitview serves them as series. Dollars, at each block's own price. */
export const counted = {
  block: 982_015, day: "28 December 2026",
  /** What reached an address it didn't come from, at least and at most. */
  least: 10.008e12, most: 62.151e12,
  /** How often a coin did, at least, on average: the least in bitcoin over the supply, cut down. */
  moved: 27,
  /** The day the least passed each trillion, and before them its first million, billion and hundred billion. */
  trillions: ["2020-07-30", "2021-06-11", "2022-05-04", "2023-10-24", "2024-06-26", "2025-01-03", "2025-06-25", "2025-11-11", "2026-06-01", "2026-12-25"],
  million: "2011-04-07", billion: "2013-04-26", hundred: "2017-05-20",
};
/** What the server said when the pictures were drawn (scripts/settled/draw.mjs writes it): what the page is built with, and says until the server answers. */
export const drawn = { block: 982022, day: "28 December 2026", total: 179847700504495, added: 988932462, fees: 4460371097, worth: 974662103687 };

/** A trillion. */
export const T = 1e12;
const cut = (/** @type {number} */ v, /** @type {number} */ places) => (Math.floor(v * 10 ** places + 1e-6) / 10 ** places).toFixed(places);
/** Never rounded up to a trillion that isn't there yet. (An amount and its word are never parted: a no-break space.) */
export const trillions = (/** @type {number} */ v) => `$${cut(v / T, 2)}\u00a0trillion`;
export const dollars = (/** @type {number} */ v) => (v >= T ? trillions(v) : v >= 1e9 ? `$${Math.floor(v / 1e9)}\u00a0billion` : v >= 1e6 ? `$${Math.floor(v / 1e6)}\u00a0million` : `$${Math.round(v).toLocaleString("en-US")}`);
const nth = (/** @type {number} */ n) => n + /** @type {Record<string, string>} */ ({ one: "st", two: "nd", few: "rd", other: "th" })[new Intl.PluralRules("en", { type: "ordinal" }).select(n)];
/** How many heaps all bitcoin would make. @param {number} worth */
const heaps = (worth) => { const n = worth / T; return n >= 0.9 && n <= 1.1 ? "about one heap" : `${Number(n.toFixed(1))}\u00a0${n < 1 ? "of a heap" : "heaps"}`; };
const month = (/** @type {string} */ day) => new Date(day).toLocaleDateString("en-US", { month: "long", year: "numeric", timeZone: "UTC" });

/** The whole trillions the first picture was drawn with, and the total from which the next one's picture takes its place. */
export const FULL = Math.floor(drawn.total / T), NEXT = (FULL + 1) * T;
/** The very first picture shows a heap still filling, the 180th. Every later one shows full heaps only, which stays true however long it stands. */
export const FILLING = FULL === 179;

/** The small heap in front is a picture of its own, of $10 billion: one block in the last six months of 2026 brought more. */
export const SMALL = 1e10;
/** What the trillion after the full ones has so far, as long as its picture has room for it. After that, and while the 180th still fills, null: the small heap is what the last block added. @param {{ total: number }} now @param {boolean} next */
const begun = (now, next) => { const has = now.total - (FULL + Number(next)) * T; return (FILLING && !next) || has > SMALL ? null : has; };
/** How wide it stands against its picture, to scale as every heap here. @param {{ total: number, added: number }} now @param {boolean} [next] */
export const small = (now, next = false) => +Math.cbrt(Math.max(0, Math.min(1, (begun(now, next) ?? now.added) / SMALL))).toFixed(3);

/** (A number again after the cut: $10, not $10.0, and $10.1 from there on.) */
export const least = `$${Number(cut(counted.least / T, 1))}\u00a0trillion`;

/**
 * The page's words by name: each stands where `data-n` names it.
 * @param {{ total: number, added: number, fees: number, worth: number }} now
 * @param {{ next?: boolean, until?: string }} [how] `next`: the next trillion's picture stands there; `until`: the day these figures are of, once the server gives none newer
 * @returns {Record<string, string>}
 */
export function say(now, { next = false, until } = {}) {
  const [low, high] = [counted.least, counted.most].map((v) => Math.round(v / T)), filling = FILLING && !next, full = FULL + Number(next || FILLING);
  return {
    total: trillions(now.total), least,
    since: until ? `from 2009 to ${until}` : "since 2009",
    front: filling && now.total < NEXT ? `The 180th heap,\n${dollars(now.total % T)}\nso far` : `The ${nth(full)} heap,\nfull`,
    beside: begun(now, next) === null ? `${until ? "One block" : "Just added"}:\n${dollars(now.added)}` : `The ${nth(full + 1)}\nhas begun`,
    heaps: `${FULL + Number(FILLING)}`, white: `${FULL + Number(FILLING) - high}`, pale: `${high - low}`, orange: `${low}`, top: `${high}`,
    worth: dollars(now.worth), make: heaps(now.worth), when: until ? `on ${until}` : "today", moved: `${counted.moved}`,
    million: month(counted.million), billion: month(counted.billion), hundred: month(counted.hundred), first: month(counted.trillions[0]),
    fees: `$${(now.fees / 1e9).toFixed(1)}\u00a0billion`, grain: (Math.round(now.total / now.fees / 1e4) * 1e4).toLocaleString("en-US"),
    block: counted.block.toLocaleString("en-US"), day: counted.day,
  };
}
