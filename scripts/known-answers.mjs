// Is a synced Bitview right about mainnet? Its answers at fixed heights against ones it had no part in, listed below
// with where each comes from. Anyone can run it, on bitview.space or their own, with bun or node:
//
//   bun scripts/known-answers.mjs [--cookie FILE] [URL]
//
// URL is https://bitview.space unless given. --cookie FILE, the .cookie of a synced Bitcoin Core on this machine, adds
// the answers no table can hold: the coins and supply of today's UTXO set as that node counts them, and the first
// REPLAYED blocks replayed from the node's own blocks into their supply, coins, transactions and realized cap (the one
// input taken from Bitview being the price of each block). It only reads, for a minute or two.
//
// The last line is `known answers: …` and the exit code 0 only when every answer is right.
// scripts/regtest-gate.mjs asks the same of a small chain at every height, on every push; this is mainnet's part.
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";

const { values: { cookie }, positionals: [url = "https://bitview.space"] } = parseArgs({ allowPositionals: true, options: { cookie: { type: "string" } } });

const CORE = "Bitcoin Core's source, chainparams.cpp: the transactions up to its assumeutxo snapshot";
const REPLAY = "the blocks up to it replayed from Bitcoin Core (--cookie does it again)";
const PRICED = `${REPLAY}, each coin at Bitview's price for its block`;
/** Only Bitview has ever computed these: a change is noticed, a right value isn't proven. */
const REGRESSION = "REGRESSION VALUE, Bitview's own on 2026-12-22";

/** @type {[series: string, height: number, value: number, from: string][]} */
const ANSWERS = [
  ["tx_count_cumulative", 840_000, 991_032_194, CORE],
  ["tx_count_cumulative", 880_000, 1_145_604_538, CORE],
  ["tx_count_cumulative", 910_000, 1_226_586_151, CORE],
  ["tx_count_cumulative", 935_000, 1_305_397_408, CORE],
  ["tx_count_cumulative", 965_000, 1_429_611_231, CORE],
  ["utxo_count", 840_000, 176_948_713, "a Bitcoin Core node's log as it loads that snapshot, github.com/bitcoin/bitcoin/issues/30971"],
  // 50 BTC a block, less block 0's (unspendable by the rules) and the two coinbases of 2010 that later ones replaced.
  ["circulating_supply", 91_721, 91_721 * 50, "arithmetic: 50 BTC a block, block 0's can't be spent"],
  ["circulating_supply", 100_000, 100_000 * 50 - 100, "arithmetic: the same, less the two coinbases repeated in 2010 (BIP 30)"],
  ["circulating_supply", 120_000, 120_000 * 50 - 100, "arithmetic: the same"],
  ["realized_cap", 100_000, 415_871.93, PRICED],
  ["realized_cap", 120_000, 2_245_668.71, PRICED],
  ["realized_cap", 840_000, 562_043_031_600.81, REGRESSION],
  ["realized_cap", 965_000, 1_066_050_035_899.68, REGRESSION],
  ["mvrv", 840_000, 2.2343833, REGRESSION],
  ["mvrv", 965_000, 1.4862148, REGRESSION],
];
/** Blocks replayed: past the repeated coinbases and the first real prices, and about 20 s of work. */
const REPLAYED = 120_000;
/** Blocks a request to bitcoind asks for, and requests at once. */
const BATCH = 100;
const AT_ONCE = 6;

/** @param {string} series @param {number} start @param {number} [limit] @returns {Promise<number[]>} */
async function served(series, start, limit = 1) {
  const path = `/api/series/${series}/height?start=${start}&limit=${limit}`;
  const res = await fetch(url + path);
  if (!res.ok) throw new Error(`${path}: HTTP ${res.status} ${(await res.text()).slice(0, 200)}`);
  const { data } = await res.json();
  if (data.length !== limit) throw new Error(`${path}: ${data.length} values, asked for ${limit}`);
  return data;
}

let right = 0, unchanged = 0, wrong = 0;
/** @param {string} series @param {number} height @param {number} value @param {string} from */
async function check(series, height, value, from) {
  const [got] = await served(series, height);
  const same = got === value;
  if (!same) wrong++;
  else if (from === REGRESSION) unchanged++;
  else right++;
  console.log(`${same ? "ok   " : "WRONG"} ${series} at ${height}: ${got}${same ? "" : `, not ${value}`}  (${from})`);
}

const sats = (/** @type {number} */ btc) => BigInt(Math.round(btc * 1e8));

/** @param {[method: string, params: unknown[]][]} calls @returns {Promise<any[]>} */
async function bitcoind(calls) {
  const res = await fetch("http://127.0.0.1:8332/", {
    method: "POST",
    headers: { authorization: `Basic ${btoa(readFileSync(/** @type {string} */ (cookie), "utf8").trim())}` },
    body: JSON.stringify(calls.map(([method, params], id) => ({ id, method, params }))),
  });
  if (!res.ok) throw new Error(`bitcoind: HTTP ${res.status}`);
  return (await res.json()).map((/** @type {any} */ { result, error }) => {
    if (error) throw new Error(`bitcoind: ${error.message}`);
    return result;
  });
}

/** Blocks 1 to REPLAYED, from bitcoind: what they leave unspent, each coin valued at its block's price. */
async function replay() {
  const starts = Array.from({ length: Math.ceil((REPLAYED + 1) / 10_000) }, (_, i) => i * 10_000);
  const prices = (await Promise.all(starts.map((start) => served("price", start, Math.min(10_000, REPLAYED + 1 - start))))).flat();
  const cents = prices.map((price) => BigInt(Math.round(price * 100)));
  let supply = 0n, coins = 0, txs = 1, cap = 0n; // (txs: block 0's)
  const add = (/** @type {number} */ btc, /** @type {number} */ height, /** @type {1 | -1} */ sign) => {
    const value = sats(btc) * BigInt(sign);
    supply += value;
    coins += sign;
    cap += value * cents[height];
  };
  /** Coinbases by txid. One repeated replaces the older coin, which nobody had spent. @type {Map<string, number>} */
  const coinbases = new Map();
  let next = 1;
  await Promise.all(Array.from({ length: AT_ONCE }, async () => {
    while (next <= REPLAYED) {
      const from = next;
      next += BATCH;
      const heights = Array.from({ length: Math.min(BATCH, REPLAYED + 1 - from) }, (_, i) => from + i);
      const hashes = await bitcoind(heights.map((height) => ["getblockhash", [height]]));
      for (const { height, tx } of await bitcoind(hashes.map((hash) => ["getblock", [hash, 3]]))) {
        txs += tx.length;
        for (const { txid, vin, vout } of tx) {
          if (vin[0].coinbase) {
            const other = coinbases.get(txid);
            if (other !== undefined) for (const { value } of vout) add(value, Math.min(other, height), -1);
            coinbases.set(txid, height);
          } else for (const { prevout } of vin) add(prevout.value, prevout.height, -1);
          for (const { value, scriptPubKey } of vout) if (!scriptPubKey.hex.startsWith("6a")) add(value, height, 1);
        }
      }
    }
  }));
  // (Satoshis times cents, rounded to the cent.)
  return { supply: Number(supply) / 1e8, coins, txs, cap: Number((cap + 50_000_000n) / 100_000_000n) / 100 };
}

for (const answer of ANSWERS) await check(...answer);
if (cookie) {
  const [replayed, [set]] = await Promise.all([replay(), bitcoind([["gettxoutsetinfo", ["none"]]])]);
  const from = "replayed from Bitcoin Core's blocks now";
  await check("circulating_supply", REPLAYED, replayed.supply, from);
  await check("utxo_count", REPLAYED, replayed.coins, from);
  await check("tx_count_cumulative", REPLAYED, replayed.txs, from);
  await check("realized_cap", REPLAYED, replayed.cap, `${from}, each coin at Bitview's price for its block`);
  const today = "Bitcoin Core's gettxoutsetinfo now";
  await check("circulating_supply", set.height, set.total_amount, today);
  await check("utxo_count", set.height, set.txouts, today);
}
console.log(`known answers: ${right} right, ${wrong} wrong, ${unchanged} regression values unchanged`);
process.exitCode = wrong ? 1 : 0;
