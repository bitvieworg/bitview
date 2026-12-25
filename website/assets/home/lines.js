// @ts-check
// The one sentence of each app: whole from the start, with a gap where its figure comes. `read` asks for the figures, `told` puts them in words where a picture is drawn from them too (`figures`), `like` has their shape until then,
// `else` is said when they can't be had, or on a day without one (`null`: the year's first, for Vintages), true on any day. Between two stars: the figure, bold; between two ~: words that come with it.
import { json as ask } from "/assets/read.js";
import { ranking } from "/midlines/study.js";
import { reach } from "/miners/reach.js";
import { shortest, standing } from "/never/never.js";
import { share } from "/modules/bitcoin-amount/index.js";
import { dollars } from "/gain-loss/words.js";
import { percent as rounded } from "/distribution/shares.js";
import { usualFee } from "/assets/fee.js";
import { ceilRate, cheapestRate } from "/modules/fee-rate/index.js";
import { COUNTRIES, countryOf } from "/assets/pools/places.js";

const whole = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 });
const usd = (/** @type {number} */ v, places = 0) => "$" + (places ? v.toFixed(places) : whole.format(v));
const percent = (/** @type {number} */ part, places = 0) => (part * 100).toFixed(places) + "%";

/** What moves by the second is asked for anew each time; all else, which moves with a block or a day, stands for an hour. */
const NEWEST = "/api/series/timestamp/height?start=-1", LIVE = ["/api/v1/prices", "/api/v1/fees/precise", "/api/v1/fees/mempool-blocks", "/api/mempool", NEWEST], HOUR = 3_600_000;
/** What was got, and when. @type {Map<string, { got: Promise<any>, since: number }>} */
const held = new Map();
/** One ask for everything that needs it. @template T @param {string} key @param {() => Promise<T>} get @param {number} [stands] ms @returns {Promise<T>} */
function once(key, get, stands = HOUR) {
  const had = held.get(key);
  if (had && Date.now() - had.since < stands) return had.got;
  const got = get();
  held.set(key, { got, since: Date.now() });
  got.catch(() => held.delete(key));
  return got;
}
const json = (/** @type {string} */ path) => once(path, () => ask(path), LIVE.includes(path) ? 10_000 : HOUR);
/** The price this moment, as Rate, Oracle and Size show it. A line about a day's chart reads that chart's own last day, which stands at the last block. */
const price = async () => {
  const v = (await json("/api/v1/prices")).USD;
  if (!(v > 0)) throw new Error(`no price in its answer: ${v}`);
  return /** @type {number} */ (v);
};
const last = async (/** @type {string} */ id) => {
  const v = (await json(`/api/series/${id}/day1?start=-1`)).data.at(-1);
  if (typeof v !== "number") throw new Error(`${id}: no value on the last day`);
  return v;
};

/** What stands at the last block. */
const tip = async (/** @type {string} */ id) => {
  const v = (await json(`/api/series/${id}/height?start=-1`)).data.at(-1);
  if (typeof v !== "number") throw new Error(`${id}: no value at the last block`);
  return v;
};

/** @typedef {{ asks?: string, number?: (...v: string[]) => [figure: string, what: string] | false, long?: string | ((...v: any[]) => string), short: string | ((...v: any[]) => string), like?: string[], read?: () => Promise<any[] | null>, told?: (got: any[]) => string[], else?: string | [long: string, short: string] }} Line */
/** The day a series' place stands for: the first is 1 January 2009. */
const dayOf = (/** @type {number} */ i) => new Date(Date.UTC(2009, 0, 1 + i));
/** Every day's last price, null before the first; the day still open is the last. */
const days = async () => /** @type {(number | null)[]} */ ((await json("/api/series/price_close/day1?start=0")).data);
const cheap = (/** @type {string} */ p) => `Is *${p}* cheap for a bitcoin?`;
/** @type {Record<string, Line>} */
export const LINES = {
  // (The name of the row on what it is worth.)
  price: { long: cheap, short: cheap, like: ["$00,000"], read: async () => [usd(await price())], else: ["Is bitcoin cheap right now?", "Is bitcoin cheap right now?"] },
  // (Founded, as its page says: a pool's country says nothing of where its machines stand. Whoever leads is named: the second's share, behind it in one sentence, stopped every reader.)
  globe: { asks: "Where did mining groups start?", number: (part, whose) => [part, `of the past week’s new bitcoin was made by mining groups founded in ${whose}`],
    long: (part, whose) => `Mining groups founded in ~${whose}~ made *${part}* of the week’s new bitcoin`,
    short: (part, whose) => `*${part}* made by mining groups founded in ~${whose}~`,
    like: ["00%", "China"],
    read: async () => {
      const { blockCount: all, pools } = await json("/api/v1/mining/pools/1w"), blocks = /** @type {Map<string, number>} */ (new Map());
      for (const { slug, blockCount } of pools) { const country = countryOf(slug, "began"); if (country) blocks.set(country, (blocks.get(country) ?? 0) + blockCount); }
      const [[first, most]] = [...blocks].sort((a, b) => b[1] - a[1]);
      // (A third country has no picture of its own: the sentence then names none.)
      return first === COUNTRIES.CN || first === COUNTRIES.US ? [most / all, first] : null;
    },
    told: ([part, first]) => [percent(part), first === COUNTRIES.US ? "America" : first],
    else: ["Where the mining groups that make new bitcoin were founded", "Where mining groups were founded"],
  },
  // (A coin mined this year counts as moved this year: its miner was paid with it. And a block brings the same new bitcoin whoever finds it, so a share of the blocks is a share of that.)
  vintages: { asks: "When did bitcoin last move?", number: (part) => [part, "of bitcoin last moved this year"],
    long: (part) => `*${part}* of bitcoin last moved this year, the rest in earlier years`,
    short: (part) => `*${part}* of bitcoin moved this year`,
    like: ["00%"],
    read: async () => { const [moved, all] = await Promise.all([last(`vintage_${new Date().getUTCFullYear()}_supply`), last("circulating_supply")]); return moved / all < 0.005 ? null : [percent(moved / all)]; },
    else: ["How much bitcoin last moved in each year", "When bitcoin last moved"],
  },
  // (No figure: one from it alone had every reader ask who says so.)
  bedrock: { long: "Is bitcoin unusually cheap today? See how close it is to its past lows", short: "Is bitcoin *unusually cheap* today?" },
  trail: { number: (part) => [part, "of bitcoin last moved when the price was lower than today"],
    long: (part) => `*${part}* of bitcoin last moved when the price was lower than today`,
    short: (part) => `*${part}* of all bitcoin is in profit`,
    like: ["00.0%"], read: async () => { const part = (await last("supply_in_profit_share")) / 100; return [share(part, part, 1)]; },
    else: ["How much bitcoin last moved when the price was lower than today?", "How much bitcoin is in profit?"],
  },
  // (As its page reckons it: the middle one of the past year's whole days, for what lay 12 to 15 years; an average would be what a few great days make of it.)
  patina: { number: (of) => [`1 in ${of}`, "bitcoin untouched for 12 years moves on a typical day"],
    long: (of) => `Of every ~${of}~ bitcoin untouched for 12 years, *1 moves* on a typical day`,
    short: (of) => `*1 in ${of}* old bitcoin moves a day`,
    like: ["00,000"],
    read: async () => {
      const [moved, lay] = (await json("/api/series/bulk?index=day1&start=-366&end=-1&series=age_12y_to_15y_transfer_volume,age_12y_to_15y_supply")).map((/** @type {{ data: number[] }} */ s) => s.data);
      const chance = moved.map((/** @type {number} */ v, /** @type {number} */ i) => v / lay[i]).sort((/** @type {number} */ a, /** @type {number} */ b) => a - b)[moved.length >> 1];
      return chance ? [whole.format(Number((1 / chance).toPrecision(3)))] : null;
    },
    else: ["The longer bitcoin lies untouched, the less likely it is to move", "Does old bitcoin still move?"],
  },
  exposed: { asks: "Which bitcoin could be stolen?", number: (part) => [part, "of bitcoin could be stolen once quantum computers are strong enough"],
    long: (part) => `*${part}* of bitcoin could be stolen once quantum computers are strong enough`,
    short: (part) => `Quantum computers could steal *${part}*`,
    like: ["00.0%"], read: async () => { const part = (await last("exposed_supply_share")) / 100; return [share(part, part, 1)]; },
    else: ["How much bitcoin a future quantum computer could reach", "Bitcoin’s quantum risk"],
  },
  // (Where its page has the day, from 0, all fear, to 100, all optimism. The page's name for it, apathy at 22, stopped every new reader.)
  pendulum: { asks: "Is the market fearful or hopeful?", number: (at) => [at, "of 100 is today’s market mood: 0 is fear, 100 is optimism"],
    long: (at) => `Market mood today: *${at}*\u00a0of\u00a0100. Zero is fear, 100 is optimism`,
    short: (at, side) => `Market mood: *${at}* of 100, ~${side}~`, like: ["00", "closer to optimism"],
    read: async () => [await last("mobile_pendulum_index")],
    told: ([mood]) => { const at = Math.round(mood); return [String(at), at === 50 ? "halfway" : `closer to ${at < 50 ? "fear" : "optimism"}`]; },
    else: ["Fear on one side, optimism on the other: where is the market today?", "The market’s mood, day by day"],
  },
  // (All there can ever be is what was made and what is still to come.)
  hourglass: { number: (part) => [part, "of all 21 million bitcoin already exist"],
    long: (part) => `*${part}* of all 21 million bitcoin already exist. The rest comes slowly, until 2140`, short: (part) => `*${part}* of all 21 million bitcoin already exist`, like: ["00%"],
    read: async () => { const [made, left] = await Promise.all([last("circulating_supply"), last("unmined_supply")]); return [percent(made / (made + left))]; },
    else: ["How much bitcoin exists already, and how much is still to come?", "How much bitcoin is still to come?"],
  },
  // (Its page draws true to scale: the first dot is $10 there too.)
  size: { number: (dots) => [dots, "dots of $10 make one bitcoin right now"], long: (dots) => `The smallest dot is $10. One bitcoin is as big as *${dots}* of them`, short: (dots) => `If $10 is a dot, a bitcoin is *${dots}* dots`, like: ["0,000"],
    read: async () => [whole.format((await price()) / 10)], else: ["If $10 is a dot, how big is one bitcoin?", "How big is one bitcoin?"] },
  // (Counted from the last block, never towards the next: a wait says nothing of what is left of it. The page has the server's clock; here a minute is near enough.)
  "any-second-now": { number: (wait) => [wait, "since the last block. The next could come any second now"],
    long: (wait) => `The last block came *${wait}* ago. The next could come any second now`, short: (wait) => `The last block came *${wait}* ago`, like: ["00 minutes"],
    read: async () => { const minutes = Math.max(0, Math.floor((Date.now() / 1000 - (await json(NEWEST)).data.at(-1)) / 60)); if (minutes > 240) throw new Error("the server is behind"); return [minutes]; },
    told: ([minutes]) => [minutes < 1 ? "under a minute" : minutes === 1 ? "1 minute" : `${minutes} minutes`],
    else: ["When does the next block come? Any second now, however long the wait", "When does the next block come?"],
  },
  // (What is left of it, as its page counts: what was sent since is out. An estimate there, so it is rounded here.)
  satoshi: { number: (left) => [left, "bitcoin, by our estimate, that one person, likely Satoshi, left untouched"],
    long: (left) => `Somebody, likely Satoshi, left about *${left}* bitcoin untouched`, short: (left) => `Did Satoshi leave *${left}* bitcoin?`, like: ["0.00 million"],
    read: async () => [`${((await tip("patoshi_supply")) / 1e6).toFixed(2)} million`], else: ["Somebody, likely Satoshi, left a fortune untouched", "Did Satoshi leave a fortune?"],
  },
  // (Its page's own count: all that last moved before 24 December 2011, whose years are its headline's fifteen.)
  lost: { asks: "What hasn’t moved in 15 years?", number: (left) => [left, "bitcoin haven’t moved in 15 years"], short: (left) => `*${left}* bitcoin haven’t moved in 15 years`, like: ["0.0 million"],
    read: async () => {
      const { origins } = await json("/api/utxo-set?index=day1"), days = (Date.UTC(2011, 11, 24) - Date.UTC(2009, 0, 1)) / 864e5;
      const left = origins.supply.slice(0, days).reduce((/** @type {number} */ sum, /** @type {number} */ v) => sum + v, 0);
      return [`${(left / 1e6).toFixed(1)} million`];
    },
    else: "Millions of bitcoin haven’t moved in 15 years",
  },
  // (Its page's own headline, rounded as there.)
  distribution: { asks: "How much do big addresses hold?", number: (part) => [part, "of bitcoin is at addresses that hold over 1,000 each"], short: (part) => `Big addresses hold *${part}* of bitcoin`, like: ["00%"],
    read: async () => {
      const sizes = ["over_100k", "10k_to_100k", "1k_to_10k"].map((size) => `balance_${size}_btc_supply`);
      const [all, ...big] = (await json(`/api/series/bulk?index=day1&start=-1&series=circulating_supply,${sizes}`)).map((/** @type {{ data: number[] }} */ s) => s.data.at(-1));
      return [rounded(big.reduce((sum, held) => sum + held), all)];
    },
    else: "How much bitcoin do big addresses hold?",
  },
  // (Both sides of the last 24 hours, in the words of its page.)
  "gain-loss": { asks: "Did coins that moved gain or lose?", number: (_, lost) => [lost, "lost by the bitcoin that moved in the last 24 hours, change included"],
    long: (gained, lost) => `Bitcoin moved in the last 24 hours had gained *${gained}* and lost *${lost}*`, short: (_, lost) => `Bitcoin moved in a day lost *${lost}*`, like: ["$000 million", "$0.00 billion"],
    read: () => Promise.all([tip("realized_profit_sum_24h"), tip("realized_loss_sum_24h")]), told: (both) => both.map(dollars), else: ["What all bitcoin moved in the last 24 hours had gained and lost", "What bitcoin moved in a day had gained and lost"],
  },
  // (April 26, 2016: 0.0001 bitcoin sent for a fee of 291.24. Long over: it stands without being read.)
  oops: { asks: "What are the largest fees ever?", number: () => ["$136,257", "paid by somebody to send 5 cents of bitcoin"], long: "Somebody paid *$136,257* to send 5 cents of bitcoin", short: "*$136,257* to send 5 cents" },
  // (Against the line the price stays closest to, whichever leads its page's ranking. A trend here and an average at Never, each with its years, or the two sound like one measure that contradicts itself.)
  midlines: { asks: "Is the price above its trend?", number: (far) => far !== "right on" && [far.split(" ")[0], `${far.split(" ")[1]} the trend it has followed since 2017`],
    short: (far) => `Bitcoin is *${far}* its trend since 2017`, like: ["00% below"],
    read: async () => {
      const [{ row }] = ranking((await json("/midlines/ranking.json")).rows), [now, middle] = await Promise.all([last("price_close"), last(row.id)]);
      const far = now / middle - 1;
      return [Math.abs(far) < 0.005 ? "right on" : `${percent(Math.abs(far))} ${far < 0 ? "below" : "above"}`];
    },
    else: "Bitcoin’s price against its trend since 2017",
  },
  bottoms: { asks: "What marks a crash’s low?", short: "What comes closest to a *crash’s low*?" },
  // (Its page's own count: the shortest average of whole weeks no finished day closed under, since the day it got its first value, and the last block's price against it.)
  never: { asks: "Does the price have a floor?", number: (far, years) => [far, `above the average of its last ${years} years`],
    short: (_, years) => `Bitcoin stays above its *${years}-year average*`, like: ["00%", "0.0"],
    read: async () => {
      const all = await days(), first = all.findIndex((v) => v), now = Number(all.at(-1)), done = Float64Array.from(all.slice(first, -1), Number), weeks = shortest(done), far = now / standing(done, now, weeks).average - 1;
      return !weeks || far < 0 ? null : [percent(far), ((weeks * 7) / 365.25).toFixed(1)];
    },
    else: "The average bitcoin has never ended a day below",
  },
  growth: { asks: "How fast do bitcoin’s lows rise?", number: (times) => [`${times} times`, "as high as in 2018: bitcoin’s lowest price of 2022"],
    short: (times) => `Bitcoin’s low in 2022: *${times} times* 2018’s`, like: ["0.0"],
    read: async () => { const all = await days(), low = (/** @type {number} */ year) => Math.min(...all.filter((v, i) => v && dayOf(i).getUTCFullYear() === year).map(Number)); return [(low(2022) / low(2018)).toFixed(1)]; },
    else: "How fast have bitcoin’s lows risen?",
  },
  calendar: { asks: "What did bitcoin cost on any day?", number: (far) => far !== "at" && [far.split(" ")[0], `${far.split(" ").slice(1).join(" ")} its record price`],
    long: (far) => `Bitcoin’s price, day by day. Today it is *${far}* its record`,
    short: (far) => `Bitcoin is *${far}* its record price`, like: ["00% below"],
    read: async () => { const all = (await days()).map(Number), high = Math.max(...all), under = 1 - all[all.length - 1] / high; return [under < 0.005 ? "at" : `${percent(under)} below`]; },
    else: ["Every day of bitcoin’s price, in one picture", "Bitcoin’s price, every day so far"],
  },
  // Explorer's own payment, and its own measure of the week: the next block's cheapest way in
  // against each hour's. Low when at least three hours in four were dearer, high when as many were cheaper.
  explorer: { asks: "When will my payment go through?", number: (cost, than) => [cost, `to send bitcoin now, ${than} usual`],
    long: (cost, than) => `Look up any payment. Sending one costs *${cost}* now, ~${than}~ usual`, short: (cost) => `Sending a payment costs *${cost}* now`,
    like: ["$0.00", "less than"],
    read: async () => {
      const [fees, p, blocks, mempool, lows, times] = await Promise.all([json("/api/v1/fees/precise"), price(), json("/api/v1/fees/mempool-blocks"), json("/api/mempool"), json("/api/series/tx_effective_fee_rate_low_estimate/height?start=-1200"), json("/api/series/timestamp/height?start=-1200")]);
      const cost = usualFee(fees) * p, now = ceilRate(cheapestRate(blocks[0], mempool)), since = Date.now() / 1000 - 7 * 86400;
      /** @type {Map<number, number>} */
      const hours = new Map();
      times.data.forEach((/** @type {number} */ t, /** @type {number} */ i) => {
        const low = lows.data[times.start + i - lows.start], hour = Math.floor(t / 3600);
        if (t >= since && low != null) hours.set(hour, Math.min(hours.get(hour) ?? Infinity, low));
      });
      const part = (/** @type {(low: number) => boolean} */ is) => [...hours.values()].filter(is).length / hours.size;
      return [cost < 0.005 ? "under $0.01" : usd(cost, 2), part((low) => low > now) >= 0.75 ? "less than" : part((low) => low < now) >= 0.75 ? "more than" : "as\u00a0much\u00a0as"];
    },
    else: ["Look up any payment, and see what sending bitcoin costs right now", "Look up a payment, or what sending costs"],
  },
  // (All at our server, as its page counts them.)
  tide: { number: (many) => [many, "bitcoin payments are waiting to go through right now"],
    long: (many) => `*${many}* bitcoin payments are waiting to go through. See where yours would be`, short: (many) => `*${many}* payments are waiting`, like: ["00,000"],
    read: async () => [whole.format((await json("/api/mempool")).count)], else: ["Which bitcoin payments go through next, and where would yours be?", "Which payments go through next?"],
  },
  rate: { asks: "How much bitcoin is $100?", number: (much) => [much, "bitcoin is what $100 buys right now"], long: (much) => `*$100* buys *${much}* bitcoin right now`, short: (much) => `$100 buys *${much}* bitcoin`, like: ["0.00000"], read: async () => [(100 / (await price())).toPrecision(3)], else: ["Turn dollars into bitcoin, and back", "Dollars into bitcoin, and back"] },
  // (What the page is for, not how one plan did: true in any year, and nobody's money.)
  stack: { long: "Had you bought *$100 a week*, what would you have now?", short: "What if you bought *every week*?" },
  studio: { asks: "Which numbers move together?", long: "Make your own chart: pick from *thousands* of statistics about Bitcoin", short: "*Thousands* of charts" },
  catalog: { asks: "Which statistics are there?", number: (n) => [n, "statistics about Bitcoin, in one place"], long: (n) => `Look up any of *${n}* statistics about Bitcoin, each with its whole history`, short: (n) => `All *${n}* statistics`, like: ["00,000"], read: async () => [whole.format((await json("/api/series/count")).distinct)], else: ["Look up any statistic about Bitcoin, with its whole history", "Every statistic about Bitcoin"] },
  oracle: { number: (p) => [p, "is what one bitcoin is worth right now"], long: (p) => `One bitcoin is worth *${p}* right now. See how the price is worked out`, short: (p) => `One bitcoin is worth *${p}*`, like: ["$00,000"], read: async () => [usd(await price())], else: ["What is one bitcoin worth right now?", "What is one bitcoin worth?"] },
  // (The fewest that have half of the week's blocks together, as its page lights them.)
  miners: { number: (who, part) => [part, `of the past week’s new bitcoin, made by ${who}`],
    long: (who, part) => `Just *${who}* made *${part}* of the past week’s new bitcoin`, short: (who, part) => `*${who}* made *${part}* of the week’s new bitcoin`, like: ["3 mining groups", "00%"],
    read: async () => {
      const { blockCount: all, pools } = await json("/api/v1/mining/pools/1w"), half = reach(pools.map((/** @type {{ slug: string, blockCount: number }} */ { slug, blockCount }) => ({ slug, blocks: blockCount })), all);
      return half ? [half.count === 1 ? "1 mining group" : `${half.count} mining groups`, percent(half.sum / all)] : null;
    },
    else: "Who mines bitcoin?",
  },
  blog: { asks: "What is unusual on Bitcoin now?", short: "What’s *unusual* on Bitcoin now" },
};

/** What was read so far, as its sentence says it, and the figures themselves; null where they couldn't be, or where today has none. @type {Map<string, string[] | null>} */
const said = new Map(), /** @type {Map<string, any[] | null>} */ got = new Map(), /** When. @type {Map<string, number>} */ at = new Map();
/** The figures behind an app's sentence, for the picture drawn from them. @param {string} app */
export const figures = (app) => got.get(app);
/** Its sentence as HTML, as far as it is known. @param {string} app @param {"long" | "short"} size */
export function sentence(app, size) {
  const line = LINES[app], got = said.get(app), waits = !!line.read && !got;
  const [long, short = long] = [line.else ?? ""].flat(), text = got === null ? (size === "long" ? long : short) : line[size] ?? line.short;
  return (typeof text === "string" ? text : text(...(got ?? line.like ?? []))).replace(/([*~])(.+?)\1/g, (_, mark, words) => { const tag = mark === "*" ? "strong" : "span"; return `<${tag}${waits ? ' class="waits"' : ""}>${words}</${tag}>`; });
}
/** The question an app answers, true on any day: its own, or its line without a figure where that is one. @param {string} app */
export const asks = (app) => { const { asks, else: still, read, short } = LINES[app]; return asks ?? String(read ? [still].flat().at(-1) : short).replace(/[*~]/g, ""); };
/** What it says where no script puts a figure in it. @param {string} app @param {"long" | "short"} size */
export const unread = (app, size) => { const [long, short = long] = [LINES[app].read ? LINES[app].else ?? "" : ""].flat(), text = size === "long" ? long : short; return text && `<noscript>${text}</noscript>`; };
/** Its figure for a card and what it is of; `null` where it has none today or it can't be had, `waits` until it's there. @param {string} app */
export function number(app) {
  const { number, read, like = [] } = LINES[app], got = said.get(app);
  if (!number || got === null) return null;
  const told = number(...(got ?? like));
  if (!told) return null;
  const [figure, what] = told;
  return { figure, what, waits: !!read && !got };
}
/** Reads every figure and tells whenever one is there, or can't be had: one read less than ten minutes ago stands meanwhile (a phone just woken has no line yet). @param {(app: string) => void} tell */
export function readAll(tell) {
  return Promise.all(Object.entries(LINES).map(([app, { read, told }]) => read?.().then((its) => { got.set(app, its); said.set(app, its && told ? told(its) : its); at.set(app, Date.now()); }, (error) => {
    console.warn(`${app}: its figure couldn't be read`, error);
    if (Date.now() - (at.get(app) ?? 0) > 600_000) said.set(app, null), got.set(app, null);
  }).then(() => tell(app))));
}
