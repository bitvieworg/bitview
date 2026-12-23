// @ts-check
// Every day of Bitcoin from the API, and what can be said about one: no look in here.
import { completed } from "/assets/days.js";
import { json } from "/assets/read.js";
import { CHAIN, OUTSIDE } from "./landmarks.js";

const DAY = 864e5,
  FIRST = Date.UTC(2009, 0, 1);
/** Day number of a date (0 is 1 January 2009, the API's own first row), and back. */
export const indexOf = (/** @type {string} */ iso) => Math.round((Date.parse(iso + "T00:00:00Z") - FIRST) / DAY);
export const isoOf = (/** @type {number} */ i) => new Date(FIRST + i * DAY).toISOString().slice(0, 10);
const format = (/** @type {Intl.DateTimeFormatOptions} */ o) => {
  const f = new Intl.DateTimeFormat("en-GB", { timeZone: "UTC", ...o });
  return (/** @type {number} */ i) => f.format(FIRST + i * DAY).replace(" ", "\u00a0");
}; // a day stays on its month's line
export const longDate = format({ day: "numeric", month: "long", year: "numeric" });
export const dayMonth = format({ day: "numeric", month: "short" });
export const shortDate = format({ day: "numeric", month: "short", year: "numeric" });
export const weekday = format({ weekday: "long" }),
  monthName = format({ month: "long" });

export const MONTHS = Array.from({ length: 12 }, (_, m) => monthName(m * 31));

const grouped = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 });
export const count = (/** @type {number} */ n) => grouped.format(n);
export const usd = (/** @type {number} */ n) => "$" + (n >= 1000 ? grouped.format(n) : n >= 0.1 ? n.toFixed(2) : String(+n.toPrecision(2)));
export const many = (/** @type {number} */ n, /** @type {string} */ one, more = one + "s") => `${count(n)} ${n === 1 ? one : more}`;

/** @param {string} path */
export const read = (path) => json(`/api/series/${path}`);
/** A read made on its first call and kept; made again after one that failed. @template T @param {() => Promise<T>} load */
export function once(load) {
  let made = /** @type {Promise<T> | null} */ (null);
  return () =>
    (made ??= load().catch((e) => {
      made = null;
      throw e;
    }));
}
/** @param {string[]} names @returns {Promise<Record<string, number[]>>} */
const columns = async (names) => Object.fromEntries(await Promise.all(names.map(async (n) => [n, (await read(`${n}/day1`)).data])));

/** The measures a day is told by: what the highest and the lowest are called; then `over`, as in "No day … until" and "No day since has …", and `under`, as in "for a day to …" and "No day since has …". */
export const MEASURES = [
  {
    id: "price_close",
    name: "Price",
    unit: usd,
    high: "The highest close",
    low: "The lowest close",
    over: ["closed higher", "closed higher"],
    under: ["close lower", "closed lower"],
  },
  {
    id: "move",
    name: "Move of the day",
    unit: (/** @type {number} */ n) => (n > 0 ? "+" : n < 0 ? "−" : "") + Math.abs(n * 100).toFixed(1) + "%",
    high: "The biggest rise in a day",
    low: "The biggest fall in a day",
    over: ["rose more", "risen more"],
    under: ["fall more", "fallen more"],
  },
  {
    id: "tx_count",
    name: "Transactions",
    unit: count,
    high: "The most transactions in a day",
    low: "The fewest transactions in a day",
    over: ["had more transactions", "had more transactions"],
    under: ["have fewer transactions", "had fewer transactions"],
  },
  {
    id: "fees",
    name: "Fees paid",
    unit: (/** @type {number} */ n) => (n < 10 ? n.toFixed(2) : count(n)) + " BTC",
    high: "The most bitcoin paid in fees in a day",
    low: "The least bitcoin paid in fees in a day",
    over: ["cost more bitcoin in fees", "cost more bitcoin in fees"],
    under: ["cost less bitcoin in fees", "cost less bitcoin in fees"],
  },
  {
    id: "transfer_volume",
    name: "Bitcoin moved",
    unit: (/** @type {number} */ n) => count(n) + " BTC",
    high: "The most bitcoin moved in a day",
    low: "The least bitcoin moved in a day",
    over: ["moved more bitcoin", "moved more bitcoin"],
    under: ["move less bitcoin", "moved less bitcoin"],
  },
  {
    id: "new_address_count",
    name: "New addresses",
    unit: count,
    high: "The most new addresses in a day",
    low: "The fewest new addresses in a day",
    over: ["had more new addresses", "had more new addresses"],
    under: ["have fewer new addresses", "had fewer new addresses"],
  },
  {
    id: "rest",
    name: "Moved bitcoin had rested",
    unit: (/** @type {number} */ n) => (n < 9.95 ? n.toFixed(1) : count(n)) + " days",
    high: "The longest average rest of moved bitcoin",
    low: "The shortest average rest of moved bitcoin",
    over: ["moved longer-rested bitcoin", "moved longer-rested bitcoin"],
    under: ["move less-rested bitcoin", "moved less-rested bitcoin"],
  },
  {
    id: "block_count",
    name: "Blocks found",
    unit: count,
    high: "The most blocks in a day",
    low: "The fewest blocks in a day",
    over: ["had more blocks", "had more blocks"],
    under: ["have fewer blocks", "had fewer blocks"],
  },
];

/** For each day, how many days to the nearest one at least as high, looking back (step -1) or ahead (step 1); Infinity when there is none. */
function reach(/** @type {number[]} */ v, /** @type {number} */ sign, /** @type {number} */ step, /** @type {number} */ from, /** @type {number} */ to) {
  const out = new Float64Array(v.length).fill(NaN),
    stack = [];
  for (let i = step < 0 ? from : to - 1; i >= from && i < to; i -= step) {
    while (stack.length && sign * v[stack[stack.length - 1]] < sign * v[i]) stack.pop();
    out[i] = stack.length ? Math.abs(i - stack[stack.length - 1]) : Infinity;
    stack.push(i);
  }
  return out;
}

const QUIET = 90;

/**
 * Every day there is. The picture needs three series; the other measures are read by `whole`, on its first call or, for a page
 * opened on a day, along with the first (`deep`).
 */
export async function loadDays(deep = false) {
  const others = once(() => columns(["tx_count", "fees", "transfer_volume", "new_address_count", "coindays_destroyed"]));
  const [day] = await Promise.all([columns(["price_close", "block_count", "first_height"]), deep && others()]);
  // (A last day served without its price isn't counted yet.)
  const n = Math.min(day.price_close.findLastIndex((p) => p > 0) + 1, ...Object.values(day).map((c) => c.length)),
    last = n - 1;
  /** The day still open, compared with nothing: the last one served or, between midnight and the first block, one not served yet. */
  const today = completed(isoOf(last)) ? n : last;
  const priced = day.price_close.findIndex((p) => p > 0);
  let ready = false;
  const whole = once(async () => {
    Object.assign(day, await others());
    day.move = day.price_close.map((p, i) => (i > priced ? p / day.price_close[i - 1] - 1 : NaN));
    // How long the bitcoin that moved had rested, on average, in days.
    day.rest = day.coindays_destroyed.map((d, i) => d / day.transfer_volume[i] || 0);
    ready = true;
  });

  const start = (/** @type {string} */ id) => (id === "price_close" ? priced : id === "move" ? priced + 1 : indexOf("2009-01-09"));
  const everyRun = () =>
    MEASURES.flatMap((m) =>
      [1, -1].flatMap((sign) =>
        [-1, 1].map((step) => {
          const from = start(m.id),
            days = reach(day[m.id], sign, step, from, today);
          // A run that reaches the edge of history is as long as the history on that side.
          const length = days.map((d, i) => (d === Infinity ? (step < 0 ? i - from : today - 1 - i) : d));
          const sorted = Float64Array.from(length.subarray(from, today)).sort();
          return { m, sign, step, days, length, sorted };
        }),
      ),
    );
  let kept = /** @type {ReturnType<typeof everyRun> | null} */ (null);
  /** Every measure's runs, counted when the first sentence is asked for; `whole` must have read them. */
  const runs = () => (kept ??= everyRun());
  const rarity = (/** @type {Float64Array} */ sorted, /** @type {number} */ x) => {
    let a = 0,
      b = sorted.length;
    while (a < b) {
      const c = (a + b) >> 1;
      sorted[c] < x ? (a = c + 1) : (b = c);
    }
    return (sorted.length - a) / sorted.length;
  };

  /** `but` leaves out what the page has already said. The rarest true thing about a day and the share of days that can match it, or null when nothing stood out for three months either side. */
  function rarest(/** @type {number} */ i, /** @type {string} */ but = "") {
    if (i >= today || i < indexOf("2009-01-09")) return null;
    let best = null,
      share = 2;
    for (const r of runs()) {
      const length = r.length[i];
      if (!(length >= QUIET) || (r.m.id === but && r.sign > 0 && r.step < 0)) continue;
      const s = rarity(r.sorted, length);
      if (s < share) ((share = s), (best = r));
    }
    return best && { text: words(best, i), share };
  }
  const told = (/** @type {number} */ i, but = "") => rarest(i, but)?.text ?? null;
  function words(/** @type {ReturnType<typeof runs>[number]} */ best, /** @type {number} */ i) {
    const { m, sign } = best,
      v = day[m.id],
      [before, next] = [-1, 1].map((step) => /** @type {typeof best} */ (runs().find((r) => r.m === m && r.sign === sign && r.step === step)).days),
      back = before[i];
    let ahead = next[i];
    while (v[i + ahead] === v[i]) ahead += next[i + ahead]; // A day that only equals this one hasn't beaten it.
    const name = sign > 0 ? m.high : m.low,
      done = sign > 0 ? m.over : m.under;
    if (back === Infinity && ahead === Infinity) return `${name} in all of Bitcoin’s history.`;
    if (best.step < 0) return back === Infinity ? `${name} until then.` : `${name} since ${longDate(i - back)}.`;
    return ahead === Infinity
      ? `No day since has ${done[1]}.`
      : sign > 0
        ? `No day ${done[0]} until ${longDate(i + ahead)}.`
        : `It took until ${longDate(i + ahead)} for a day to ${done[0]}.`;
  }

  // The first day whose blocks reach a height.
  const dayOfHeight = (/** @type {number} */ h) => {
    let a = 0,
      b = n;
    while (a < b) {
      const c = (a + b) >> 1;
      day.first_height[c] > h ? (b = c) : (a = c + 1);
    }
    return a - 1;
  };
  const tip = day.first_height[last] + (day.block_count[last] || 0) - 1;
  const halvings = [];
  for (let h = 210_000, reward = 25; h <= tip; h += 210_000, reward /= 2)
    halvings.push({ height: h, reward, text: `A halving: the new bitcoin in each block drop from ${reward * 2} to ${reward}.` });

  // The highest close so far on each day, and the day that set it.
  const P = day.price_close,
    peak = /** @type {number[]} */ ([]),
    peakDay = /** @type {number[]} */ ([]);
  const stand = (/** @type {number} */ i) => {
    const up = P[i] > (peak[i - 1] ?? 0);
    peak[i] = up ? P[i] : (peak[i - 1] ?? 0);
    peakDay[i] = up ? i : (peakDay[i - 1] ?? -1);
  };
  for (let i = 0; i < n; i++) stand(i);
  const ranges = () => once(() => read("price_ohlc/year1"));
  let ranged = ranges();
  /** The lowest and the highest price of a year (0 is 2009), between closes too. @returns {Promise<[number, number]>} */
  const range = async (/** @type {number} */ year) => {
    const [, high, low] = (await ranged()).data[year];
    return [low, high];
  };
  /** Reads the last day's price again. False when a day has ended or begun since: the page is then to be read anew. A new day served without its price hasn't begun. */
  async function again() {
    const [{ data }, blocks] = await Promise.all([read(`price_close/day1?start=${last}`), read(`block_count/day1?start=${last}`)]);
    if (data.findLastIndex((/** @type {number} */ p) => p > 0) !== 0 || today !== (completed(isoOf(last)) ? n : last)) return false;
    P[last] = data[0];
    day.block_count[last] = blocks.data[0];
    ranged = ranges();
    stand(last);
    return true;
  }
  /** How near the highest close so far, 0 to 1; null before the first price; 1 only on a day that sets a new one. */
  const height = (/** @type {number} */ i) => (i < priced || i >= n ? null : peakDay[i] === i ? 1 : Math.min(0.99999, P[i] / peak[i]));
  const open = (/** @type {number} */ i) => `/explorer/block/${day.first_height[i]}`;

  // The price's own story: its first day, each round number passed, and each fall of more than 60% from a highest close, with that close.
  /** @type {{ i: number, text: string, here?: string }[]} */
  const story = [{ i: priced, text: `The first price: ${usd(P[priced])}.`, here: "The first price." }];
  for (let v = 1; v <= peak[n - 1]; v *= 10) {
    const i = P.findIndex((p) => p >= v);
    story.push({ i, text: `The first close above ${usd(v).replace(".00", "")}.` });
  }
  for (let i = priced; i < n;) {
    let j = i + 1,
      low = i;
    while (j < n && P[j] <= P[i]) {
      if (P[j] < P[low]) low = j;
      j++;
    }
    const fall = Math.round((1 - P[low] / P[i]) * 100);
    if (fall > 60) {
      const over = j < n;
      story.push({
        i,
        text: over ? `The highest close until ${longDate(j)}: ${usd(P[i])}.` : `The highest close in all of Bitcoin’s history: ${usd(P[i])}.`,
        here: over ? `No day closed higher until ${longDate(j)}.` : "The highest close in all of Bitcoin’s history.",
      });
      story.push({
        i: low,
        text: `The bottom of the fall from ${longDate(i)}${over ? "" : ", so far"}: ${fall}% lower, at ${usd(P[low])}.`,
        here: over ? `The bottom of the fall that began on ${longDate(i)}.` : `The lowest close so far in the fall that began on ${longDate(i)}.`,
      });
    }
    i = j;
  }
  /** @typedef {{ i: number, text: string, here?: string, link: string, outside: boolean }} Landmark: `here` says it on the day itself, beside its price */
  /** @type {Landmark[]} newest first */
  const landmarks = [
    ...[...CHAIN, ...halvings].map((c) => ({ ...c, i: dayOfHeight(c.height), link: `/explorer/block/${c.height}`, outside: false })),
    ...story.map((s) => ({ ...s, link: open(s.i), outside: false })),
    ...OUTSIDE.map((o) => ({ ...o, i: indexOf(o.date), outside: true })),
  ].sort((a, b) => b.i - a.i);

  /** The same date in each of Bitcoin's years, newest first. */
  function sameDate(/** @type {number} */ i) {
    const date = isoOf(i).slice(5),
      all = [];
    for (let y = +isoOf(today).slice(0, 4); y >= 2009; y--) {
      const j = indexOf(`${y}-${date}`);
      if (j < n && j >= indexOf("2009-01-03") && isoOf(j).slice(5) === date) all.push(j);
    }
    return all;
  }
  /** The earlier year this date is best remembered for: a landmark on it, or the rarest of its days. */
  function remembered(/** @type {number} */ i) {
    const past = sameDate(i).filter((j) => j < i);
    return past.find((j) => landmarks.some((l) => l.i === j)) ?? past.map((j) => ({ j, share: rarest(j)?.share ?? 2 })).sort((a, b) => a.share - b.share)[0]?.j;
  }

  return { n, last, today, priced, day, whole, ready: () => ready, again, range, told, sameDate, remembered, landmarks, halvings, dayOfHeight, peak, peakDay, height };
}

/** @typedef {{ height: number, at: number, wait: number, tx: number, price: number, pool: string }} Block */
/** The blocks of one day: height, when it was found (seconds into the day), the wait since the block before (0 for the first ever), transactions, price, the pool that found it. @returns {Promise<Block[]>} */
export async function loadBlocks(/** @type {Awaited<ReturnType<typeof loadDays>>} */ days, /** @type {number} */ i) {
  const from = days.day.first_height[i],
    found = days.day.block_count[i] || 0;
  if (!found) return [];
  const early = from ? 1 : 0,
    range = `height?start=${from - early}&end=${from + found}`;
  const [time, tx, price, pool] = await Promise.all(["timestamp_monotonic", "tx_count", "price", "block_pool"].map((s) => read(`${s}/${range}`)));
  const zero = FIRST / 1000 + i * 86400;
  return time.data
    .map((/** @type {number} */ t, /** @type {number} */ k) => ({
      height: from - early + k,
      at: t - zero,
      wait: k ? t - time.data[k - 1] : 0,
      tx: tx.data[k],
      price: price.data[k],
      pool: pool.data[k],
    }))
    .slice(early);
}
