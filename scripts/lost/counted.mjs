// What /lost/ holds written in, counted from the chain by a Bitview of our own, output by output:
//   bun scripts/lost/counted.mjs DAY     e.g. 2026-12-24   (a day, UTC, that is over: all as it stood when it ended)
// It writes the days the cases left (website/lost/hall/left.json) and prints every figure in the page's words. About a minute.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { get } from "../own-server.mjs";

const CASE = 1e5, FIRST = "2011-12-24"; // the page counts what last moved before FIRST, in cases of so many bitcoin
const AT_ONCE = 20_000, OVERWRITTEN = [91_722, 91_812]; // the outputs asked for at once; two blocks whose reward a later one repeated, so the first can't be spent
const say = (/** @type {string} */ what, /** @type {unknown[]} */ ...is) => console.log(`${what}:`, ...is.map((v) => (typeof v === "number" ? v.toLocaleString("en-US", { maximumFractionDigits: 2 }) : v)));
const sum = (/** @type {Iterable<number>} */ values) => { let all = 0; for (const v of values) all += v; return all; };
const cases = (/** @type {number} */ bitcoin) => Math.round(bitcoin / CASE);
const latest = (/** @type {string} */ name) => get(`/api/series/${name}/height/latest`);

const [day] = process.argv.slice(2);
const [dates, starts, high, close] = (await get("/api/series/bulk?index=day1&start=0&series=date,first_height,price_high,price_close")).map((/** @type {{ data: any[] }} */ s) => s.data);
const dayOf = (/** @type {string} */ date) => dates.indexOf(date), first = dayOf(FIRST), end = starts[dayOf(day) + 1];
if (!end) throw new Error(`${day}: not a day that is over`);

// Every output made before FIRST: its value, the block that made it, whether it's a block's reward, and the block that spent it (Infinity: none yet, or one after `day`).
const blocks = starts[first];
const series = async (/** @type {string} */ name, /** @type {string} */ index, /** @type {number} */ until) => {
  const all = [];
  for (let at = 0; at < until; at += AT_ONCE) all.push(...(await get(`/api/series/${name}/${index}/data?start=${at}&end=${Math.min(until, at + AT_ONCE)}`)));
  return all;
};
const [firstOut, firstTx, theirs] = await Promise.all([series("first_txout_index", "height", blocks + 1), series("first_tx_index", "height", blocks + 1), series("is_patoshi", "height", blocks)]);
const [value, spender, firstOfTx] = await Promise.all([series("output_value", "txout_index", firstOut[blocks]), series("spending_txin_height", "txout_index", firstOut[blocks]), series("first_txout_index", "tx_index", firstTx[blocks] + 1)]);
const outputs = [];
for (let made = 0; made < blocks; made++)
  for (let i = firstOut[made]; i < firstOut[made + 1]; i++) {
    const reward = i < firstOfTx[firstTx[made] + 1];
    if (!(reward && OVERWRITTEN.includes(made))) outputs.push({ bitcoin: value[i] / 1e8, made, reward, spent: spender[i] !== null && spender[i] < end ? spender[i] : Infinity });
  }

// The first evening with fewer cases than the one before, for each that left.
const went = new Float64Array(dates.length);
for (const { bitcoin, spent } of outputs) if (spent < Infinity) went[starts.findLastIndex((/** @type {number} */ h) => h <= spent)] += bitcoin;
let there = sum(outputs.map(({ bitcoin }) => bitcoin)) - sum(went.subarray(0, first)), were = cases(there - went[first]);
const left = [], start = were;
for (let d = first; d <= dayOf(day); d++) {
  there -= went[d];
  for (; were > cases(there); were--) left.push(d - first);
}
writeFileSync(join(import.meta.dir, "../../website/lost/hall/left.json"), JSON.stringify({ left, last: dayOf(day) - first }));
say("cases on the first evening, and now", start, were);

const live = outputs.filter(({ spent }) => spent === Infinity), all = sum(live.map(({ bitcoin }) => bitcoin)), rewards = live.filter(({ reward }) => reward);
// (The first block's 50, which nobody can spend, are in these two and not in the server's, so the page rightly says 1,067,502.)
say("bitcoin still there", all);
say("likely Satoshi's", sum(rewards.filter(({ made }) => theirs[made]).map(({ bitcoin }) => bitcoin)));
say("never moved since they were made, of a hundred", (100 * sum(rewards.map(({ bitcoin }) => bitcoin))) / all);
say("rewards of 50 (and the fees) among them", rewards.filter(({ bitcoin }) => bitcoin >= 50 && bitcoin < 51).length);
const largest = live.reduce((a, b) => (b.bitcoin > a.bitcoin ? b : a));
say("the largest single one", largest.bitcoin, dates[starts.findLastIndex((/** @type {number} */ h) => h <= largest.made)]);
const july = dayOf("2025-07-04"), came = outputs.filter(({ bitcoin, spent }) => bitcoin > 9_999 && spent >= starts[july] && spent < starts[july + 1]);
say("moved on July 4, 2025", came.length, "of", ...new Set(came.map(({ bitcoin }) => bitcoin)));

const { supply } = (await get(`/api/utxo-set/${day}?index=day1`)).origins;
for (const years of [10, 11, 12, 13, 14, 15, 16]) say(`cases with ${years} years`, cases(sum(supply.slice(0, dayOf(`${2026 - years}-12-24`)))));
say("cases by December 2027, if none leaves", cases(sum(supply.slice(0, dayOf("2012-12-24")))));

const top = high.indexOf(Math.max(...high));
for (const [what, price] of [[FIRST, close[first]], ["2016-12-24", close[dayOf("2016-12-24")]], [day, close[dayOf(day)]], [`${dates[top]}, the highest`, high[top]]]) say(`a bitcoin on ${what}, and 50`, price, 50 * price);

// What no rule lets anybody spend: what the server counts as burned, and two scripts it doesn't know, which can only fail: one asks for a key whose hash is empty, the other ends on zeros.
const locked = async (/** @type {number} */ height, /** @type {RegExp} */ script) => {
  const hash = await get(`/api/block-height/${height}`), { tx_count } = await get(`/api/block/${hash}`), found = [];
  for (let at = 0; at < tx_count; at += 25) for (const { vout } of await get(`/api/block/${hash}/txs/${at}`)) for (const o of vout) if (o.scriptpubkey_type === "unknown" && script.test(o.scriptpubkey)) found.push(o.value / 1e8);
  return sum(found);
};
const [burned, mistake, zeros] = await Promise.all([latest("burned_cumulative"), locked(150_951, /^76a90088ac$/), locked(759_475, /(?:00){19}$/)]);
say("gone for certain, now", burned + mistake + zeros, "of them by the mistake of October 28, 2011", mistake, "the rest without the first 50", burned + zeros - 50);
