// @ts-check
// The one sentence on each picture of Home, and the question it answers in the list from A to Z. The figures are Bitview's, read when the page opens: `read` gets them, `says` puts them in words
// (*the figure*, always first, and _its unit_, smaller; then what it is), `else` is said on a day that has none. scripts/home.mjs writes the page with the last ones known (scripts/home-figures.json, read by this same table); one that can't be read leaves what stands there.
import { json as ask, untold } from "/assets/read.js";
import { HALVED, ranking } from "/midlines/study.js";
import { reach } from "/miners/reach.js";
import { shortest, standing } from "/never/never.js";
import { share } from "/modules/bitcoin-amount/index.js";
import { dollars } from "/gain-loss/words.js";
import { step } from "./step.js";
import { stands } from "./flag.js";
import { percent as rounded } from "/distribution/shares.js";
import { completed } from "/assets/days.js";
import { usualFee } from "/assets/fee.js";
import { COUNTRIES, countryOf } from "/assets/pools/places.js";
import { dollars as worth, trillions } from "/settled/words.js";
import { AGES } from "/patina/data.js";

const whole = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 }), usd = (/** @type {number} */ v, places = 0) => "$" + (places ? v.toFixed(places) : whole.format(v)), percent = (/** @type {number} */ part, places = 0) => (part * 100).toFixed(places) + "%";
/** What was got, and when: one ask for every sentence that needs it. What moves by the second is asked for anew each minute, all else each hour. @type {Map<string, { got: Promise<any>, since: number }>} */
const held = new Map(), NEWEST = "/api/series/timestamp/height?start=-1", LIVE = ["/api/v1/prices", "/api/v1/fees/precise", "/api/mempool", NEWEST];
function json(/** @type {string} */ path) {
  const had = held.get(path);
  if (had && Date.now() - had.since < (LIVE.includes(path) ? 10_000 : 3_600_000)) return had.got;
  const got = ask(path);
  held.set(path, { got, since: Date.now() });
  got.catch(() => held.delete(path));
  return got;
}
const sure = (/** @type {any} */ v, /** @type {string} */ what) => { if (!Number.isFinite(v)) throw new Error(`${what}: no value`); return /** @type {number} */ (v); };
const price = async () => sure((await json("/api/v1/prices")).USD, "price");
/** What stood on the last day, for every sentence at once. */
const DAY = "circulating_supply,unmined_supply,supply_in_profit_share,exposed_supply_share,mobile_pendulum_index,age_over_15y_supply,lth_supply,bedrock_mobile_capital_floor_p95";
/** What stands at the last block. */
const TIP = "realized_profit_sum_24h,realized_loss_sum_24h,patoshi_supply,transfer_volume_cumulative_usd";
const last = (/** @type {string} */ index, /** @type {string} */ all) => async (/** @type {string} */ id) => sure((await json(`/api/series/bulk?index=${index}&start=-1&series=${all}`))[all.split(",").indexOf(id)].data.at(-1), id);
const day = last("day1", DAY), tip = last("height", TIP);
/** Every day's last price from 1 January 2009, null before the first; the day still open is the last. (Calendar's squares are drawn from them too.) */
export const days = async () => /** @type {(number | null)[]} */ ((await json("/api/series/price_close/day1?start=0")).data);

/** The plan Stack's page opens with, as its card here and its share card both say it. @param {string} years @param {string} which */
export const plan = (years, which) => `$100 a week for ${years} years, much of it held back for ${which} drops`;

/** Patina's old bitcoin: the age its page names so, and in words how long that is. */
const [OLD, UNTOUCHED] = /** @type {(typeof AGES)[number]} */ (AGES.find(([age]) => age === "12y_to_15y"));

const moved = (/** @type {string} */ all, /** @type {string} */ since) => `*${all.replace(/\s(.*)/, "_ $1_")}* moved${since}, most of it back to the sender, like change`;
/** @typedef {{ asks: string, says: string | ((...v: any[]) => string), tells?: string | ((...v: any[]) => string), read?: () => Promise<any[] | null>, else?: string, today?: boolean }} Line `tells`: what stands on top of Home, where that is another sentence; `else` left out: its question; `today`: it says so of its figure, which is true only once read: the page is written with `else` */
/** @type {Record<string, Line>} */
export const LINES = {
  price: { asks: "Is bitcoin cheap right now?", says: (p) => `Is ${p} cheap for a bitcoin?`, read: async () => [usd(await price())] },
  // (The shortest average of whole weeks no finished day closed under, as its page counts it. A price below it is of a day still open; once a day has closed there, it is a longer one, by the same count. The second, which picture: the ball over the water, or in it; the third, for its share card, how many weeks.)
  never: { asks: "How long does never last?", says: (far, stands) => `*${far}* ${stands === "sunk" ? "below" : "above"} a line it never closed below`,
    read: async () => {
      const all = await days(), its = Float64Array.from(all.slice(all.findIndex((v) => v)), Number), before = its.slice(0, -1), today = new Date(Date.UTC(2009, 0, all.length)).toISOString().slice(0, 10), now = its[its.length - 1];
      const weeks = shortest(completed(today) ? its : before), far = weeks && now / standing(before, now, weeks).average - 1;
      return weeks ? [percent(Math.abs(far), 1), far < 0 ? "sunk" : "never", weeks] : null;
    } },
  // (No figure: its page's is of the floor, a line near the lows, which no reader took from a sentence; the lows' own, 28% a year from 2022 to 2026, isn't on its page, and readers guessed which lows.)
  growth: { asks: "How fast do bitcoin’s lows rise?", says: "How fast do bitcoin’s lows rise?" },
  // (Against the line the price stays closest to, whichever leads its page's ranking: the middle price, while it is that. The fourth, for its share card, how far to a tenth.)
  midlines: { asks: "Is the price above its trend?", says: (far, way, line) => `*${far}* ${way} ${line}`,
    read: async () => { const [{ row }] = ranking((await json("/midlines/ranking.json")).rows), all = await days(), middle = sure((await json(`/api/series/${row.id}/day1?start=-1`)).data.at(-1), row.id), far = Number(all.at(-1)) / middle - 1; return [percent(Math.abs(far), Math.abs(far) < .01 ? 1 : 0), far < 0 ? "below" : "above", row.id === HALVED ? "the middle price paid" : "the line it stays closest to", percent(Math.abs(far), 1)]; } },
  // (The first of its page's ranking, by its worst miss of all, as the site's stored ranking has it.)
  bottoms: { asks: "What marks a crash’s low?", says: (miss) => `*${miss}* is how far even the best signal missed a crash low`,
    read: async () => { const { ranked } = await json("/bottoms/ranking.json"); return [percent(sure(ranked[0].worst, "worst") / 100, 1)]; } },
  // (No figure: one from it alone had every reader ask who says so.)
  // (Where its page's rock starts, a line that moves day by day: 307 of 5,143 days closed under that day's, to 27 December 2026. "A price" isn't true: most days closed under today's.)
  bedrock: { asks: "Is bitcoin unusually cheap today?", says: (far) => (far ? `*${far}* above a line it rarely closed below` : "*Below* a line it rarely closed below"),
    read: async () => { const far = Math.round(await price()) - Math.round(await day("bedrock_mobile_capital_floor_p95")); return [far < 0 ? "" : usd(far)]; } },
  pendulum: { asks: "Is the market fearful or hopeful?", says: (at) => `*${at}_ of 100_* for mood, ${at === 50 ? "halfway" : `closer to ${at < 50 ? "fear" : "hope"}`}`, read: async () => [Math.round(await day("mobile_pendulum_index"))] },
  // (The billion went in block 912,256, on 29 August 2025, for 226 sat, to another address and back to its own: the Explorer's page shows it. It stands alone while the server can't tell what to pay.)
  explorer: { asks: "When will my payment go through?", says: (cost) => (cost ? `*${cost.replace("under ", "_under _")}* to send bitcoin. $1\u00a0billion was once sent for a $0.25 fee` : "*$1_\u00a0billion_* was once sent for a $0.25 fee"), read: async () => { const [fees, p] = await Promise.all([json("/api/v1/fees/precise").catch(untold), price()]), cost = fees && sure(usualFee(fees) * p, "fee"); return [!fees ? "" : cost < 0.005 ? "under $0.01" : usd(cost, 2)]; } },
  tide: { asks: "Which payments go through next?", says: (many) => `*${many}* bitcoin payment${many === "1" ? "" : "s"} waiting, and a new one can still go first`, read: async () => [whole.format(sure((await json("/api/mempool")).count, "count"))] },
  // (No figure to read: the picture is drawn to its price. $10 of a $49,583 bitcoin is one part in 4,958, a ball 17 times less wide: beside an orange of 8 cm, 4.7 mm. It stays a peppercorn from $30,000 a bitcoin, 5.6 mm, to $150,000, 3.2 mm; a pea is 8.)
  size: { asks: "How big is one bitcoin?", says: "If *$10* is a peppercorn, a bitcoin is an orange" },
  oracle: { asks: "What is one bitcoin worth?", says: (p) => `*${p}* for one bitcoin, read from payments alone`, read: async () => [usd(await price())] },
  // (Its board shows the figure: here it is only heard, home.css.)
  rate: { asks: "How much bitcoin is $100?", says: (much) => `*${much}* What $100 buys in bitcoin`, read: async () => [(100 / (await price())).toPrecision(3)] },
  // (The plan its page opens with, by the page's own reckoning and at its price, the day's, not the second's: who taps the figure finds it there.)
  stack: { asks: "What would $100 a week be worth?", says: (now) => `*${now}* from ${plan("4", "big")}`,
    read: async () => { const { SERIES, opened } = await import("/stack/plan.js"); return [usd(sure(await opened(Float64Array.from(await days(), Number), (start) => json(`/api/series/bulk?index=day1&start=${start}&series=${SERIES}`)), "worth"))]; } },
  // (The fewest that have half of the week's blocks together, as its page lights them.)
  miners: { asks: "Who mines bitcoin?", says: (many, part) => `*${part}* of the week’s new bitcoin, made by only ${many} group${many === 1 ? "" : "s"}`,
    read: async () => { const { blockCount: all, pools } = await json("/api/v1/mining/pools/1w"), half = reach(pools.map((/** @type {{ slug: string, blockCount: number }} */ { slug, blockCount }) => ({ slug, blocks: blockCount })), all); return half ? [half.count, percent(half.sum / all), pools.filter((/** @type {{ slug: string }} */ { slug }) => slug !== "unknown").slice(0, 3).map((/** @type {{ name: string, blockCount: number }} */ { name, blockCount }) => [name, percent(blockCount / all)])] : null; } },
  soon: { asks: "When does the next block come?", tells: "On average, the next Bitcoin block is always 10 minutes away", says: (wait) => `*${wait === "under a minute" ? "_under _1_ minute_" : wait.replace(/ (.*)/, "_ $1_")}* since the last Bitcoin block, and on average 10 more to go`, else: "On average, the next Bitcoin block is always 10 minutes away", today: true, // (Written in, a minute would be the build's, beside a sun without rays.)
    read: async () => { const minutes = Math.max(0, Math.floor((Date.now() / 1000 - (await json(NEWEST)).data.at(-1)) / 60)); if (!(minutes <= 240)) throw new Error("the server is behind"); return [minutes < 1 ? "under a minute" : minutes === 1 ? "1 minute" : `${minutes} minutes`]; } },
  // (Founded, as its page says: a group's country says nothing of where its machines stand. The two with the most, whichever they are; should a third country lead, it has no picture: the sentence then names none. The leader comes last: the picture goes by it, page.js.)
  globe: { asks: "Where did mining groups start?", says: (part, less, second, first) => `*${part}* made by groups founded in ${first}, ${less} in ${second}`,
    read: async () => {
      const { blockCount: all, pools } = await json("/api/v1/mining/pools/1w"), blocks = /** @type {Map<string, number>} */ (new Map());
      for (const { slug, blockCount } of pools) { const country = countryOf(slug, "began"); if (country) blocks.set(country, (blocks.get(country) ?? 0) + blockCount); }
      const [[first, most], [second, less]] = [...blocks].sort((a, b) => b[1] - a[1]), brief = (/** @type {string} */ country) => (country === COUNTRIES.US ? "America" : country);
      return first === COUNTRIES.CN || first === COUNTRIES.US ? [percent(most / all), percent(less / all), brief(second), brief(first)] : null;
    } },
  // (Unspent alone is counted, and the last of it was mined on 3 May 2010: "since 2010" stays true whatever moves.)
  satoshi: { asks: "Did Satoshi leave a fortune?", says: (left) => `*${left.replace(/\s(.*)/, "_ $1_")}* in bitcoin, likely Satoshi’s, unspent since 2010`, read: async () => { const [left, p] = await Promise.all([tip("patoshi_supply"), price()]); return [worth(left * p)]; } },
  // (Never the total alone: most of it is change, or money going round.)
  // (Its two rows on top hold no more: "since 2009" stands on its cards alone.)
  settled: { asks: "How much has bitcoin settled?", tells: (all) => moved(all, ""), says: (all) => moved(all, " since 2009"), read: async () => [trillions(await tip("transfer_volume_cumulative_usd"))] },
  // (The last of it comes about 2140: "over 100 years" is right until 2039.)
  hourglass: { asks: "How much bitcoin is still to come?", says: (part) => `*${part}* of bitcoin is still to come, and will take over 100 years`, read: async () => { const made = await day("circulating_supply"); return [percent(1 - made / (made + (await day("unmined_supply"))))]; } },
  calendar: { asks: "What did bitcoin cost on any day?", says: (p) => `*${p}* today. And on your last birthday?`, else: "Its price on your last birthday", today: true, read: async () => [usd(await price())] }, // (The live one: the last day's close is yesterday's until the day's first block.)
  // (April 26, 2016: 0.0001 bitcoin sent for a fee of 291.24. Long over: nothing to read.)
  oops: { asks: "What are the largest fees ever?", says: "*$136,257* paid to send 5 cents" },
  lost: { asks: "What hasn’t moved in 15 years?", says: (left) => `*${left}* bitcoin unmoved in 15 years`, read: async () => [`${((await day("age_over_15y_supply")) / 1e6).toFixed(1)}_ million_`] },
  // (A coin mined this year counts as moved this year: its miner was paid with it.)
  vintages: { asks: "When did bitcoin last move?", says: (much) => `*${much}_ million_* bitcoin moved this year`,
    read: async () => { const id = `vintage_${new Date().getUTCFullYear()}_supply`, moved = sure((await json(`/api/series/${id}/day1?start=-1`)).data.at(-1), id) / 1e6; return moved < 0.05 ? null : [moved.toFixed(1)]; } },
  // (The middle one of the past year's whole days, as its page reckons and rounds it.)
  patina: { asks: "Does old bitcoin still move?", says: (of) => `*_1 in _${of}* bitcoin untouched for ${UNTOUCHED} moves on a usual day`,
    read: async () => { const [moved, lay] = (await json(`/api/series/bulk?index=day1&start=-366&end=-1&series=age_${OLD}_transfer_volume,age_${OLD}_supply`)).map((/** @type {{ data: number[] }} */ s) => s.data), chance = moved.map((/** @type {number} */ v, /** @type {number} */ i) => v / lay[i]).sort((/** @type {number} */ a, /** @type {number} */ b) => a - b)[moved.length >> 1]; return chance ? [whole.format(Number((1 / chance).toPrecision(3)))] : null; } },
  // (The second, where the flag on its picture stands: on the hill of today's price.)
  trail: { asks: "How much bitcoin is in profit?", says: (part) => `*${part}* of bitcoin is in profit`, read: async () => { const part = (await day("supply_in_profit_share")) / 100; return [share(part, part, 1), stands(await price())]; } },
  // (No such machine exists yet: "future" says so.)
  exposed: { asks: "Which bitcoin could be stolen?", says: (part) => `*${part}* could be stolen by future computers`, read: async () => { const part = (await day("exposed_supply_share")) / 100; return [share(part, part, 1)]; } },
  // (What its page says under "Long or short term": the mountain on the card is the same coins by how long they haven't moved.)
  distribution: { asks: "How long do people keep their bitcoin?", says: (part) => `*${part}* of bitcoin hasn’t moved in 5 months`, read: async () => [rounded(await day("lth_supply"), await day("circulating_supply"))] },
  // (The third, which of its five pictures the two ask for: caption and picture are never of two days.)
  "gain-loss": { asks: "Did coins that moved gain or lose?", says: (gained, lost) => { const [[more, way], [less, other]] = /** @type {[number, string][]} */ ([[lost, "lost"], [gained, "gained"]]).sort(([a], [b]) => b - a); return `*${dollars(more).replace(/\u00a0(.*)/, "_ $1_")}* ${way} in a day by coins that moved; others ${other} ${dollars(less)}`; },
    read: async () => { const [gained, lost] = await Promise.all([tip("realized_profit_sum_24h"), tip("realized_loss_sum_24h")]); return [gained, lost, step(gained, lost)]; } },
  studio: { asks: "Which numbers move together?", says: "Put any two numbers on one chart" },
  catalog: { asks: "Which statistics are there?", says: (n) => `*${n}* statistics about Bitcoin`, read: async () => [whole.format(sure((await json("/api/series/count")).distinct, "distinct"))] },
  blog: { asks: "What is unusual on Bitcoin now?", says: "What is unusual on Bitcoin now?" },
};
/** Its figures, for a picture drawn from them; `null` on a day without one. @param {string} app */
export const figures = (app) => LINES[app].read?.();
/** Its sentence with these figures, as HTML. @param {string} app @param {any[] | null | undefined} got @param {boolean} [top] on top of Home */
export function sentence(app, got, top = false) {
  const { asks, tells } = LINES[app], says = (top && tells) || LINES[app].says, text = typeof says === "string" ? says : got ? says(...got) : LINES[app].else ?? asks;
  return text.replace(/^\*(.+?)\*/, "<b>$1</b>").replace(/\*(.+?)\*/g, "<strong>$1</strong>").replace(/_(.+?)_/g, "<small>$1</small>");
}
