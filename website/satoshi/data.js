// @ts-check
// What the page knows: this miner's blocks, which of them were spent and in which block, and whether that still holds.
//   - The list, every block and every spend, comes with the page: blocks.json, up to its block `checked`.
//   - The newest block is asked for each minute, a few bytes: the last block that spent one of them, and how much is left.
// While the two agree, nothing was spent since. When they don't, the list is read anew, GET /api/blocks/patoshi; where a server
// hasn't got it, the spend itself is read from the block it stands in: then all but which one it was is known.
// So a spend is said when the block it stands in and the bitcoin left both say so, and taken back when they no longer do.
import { json } from "/assets/read.js";

/** @typedef {{ height: number, time: number }} At  a block: its height and its time, in seconds */
/** @typedef {{ height: number, time: number, value: number, moved: At | null }} Block  one of this miner's: the day it was mined (its first second, UTC), the bitcoin in it that can be spent, and the block that spent it */
/** @typedef {{ blocks: Block[], unmoved: number, unmarked: { blocks: number, unmoved: number }, height: number }} List  `unmarked`: the other blocks of the same months; `height`: the block up to which it was read */
/** @typedef {At & { bitcoin: number }} Spend  the block a spend stands in, and all that was spent in it */
/** @typedef {{ list: List, at: At, sure: boolean, last: Spend, unmoved: number }} Known  `at`: the newest block heard of; `sure`: whether all this holds at it; `last`: the newest spend, which the list may not have; `unmoved`: what is left after it */
/** @typedef {At & { last: number, unmoved: number }} Newest  `last`: the last block that spent one of them */

/** The first block: its 50 bitcoin can never be spent, by anybody, and are in no sum here. */
export const FIRST = 0;
const SATS = 1e8;
const limit = 4000; // how long the server may be silent, in milliseconds
const missed = (/** @type {unknown} */ error) => { console.warn(error); return null; };

/** @param {any} answer @param {number} height @returns {List} */
function listed(answer, height) {
  const other = new Map(answer.other_values.map((/** @type {{ height: number, value: number }} */ o) => [o.height, o.value]));
  const moved = new Map(answer.moved.map((/** @type {{ height: number, moved_height: number, moved_time: number }} */ m) => [m.height, { height: m.moved_height, time: m.moved_time }]));
  const blocks = answer.days.flatMap((/** @type {{ date: string, heights: number[] }} */ d) => d.heights.map((height) => ({
    height, time: Date.parse(d.date) / 1000, value: (other.get(height) ?? answer.value) / SATS, moved: moved.get(height) ?? null,
  })));
  return { blocks, unmoved: answer.unmoved / SATS, unmarked: { blocks: answer.unmarked_blocks, unmoved: answer.unmarked_unmoved_blocks }, height };
}

/** All that a list says. @param {List} list @param {At} at @param {boolean} sure @returns {Known} */
function from(list, at, sure) {
  const height = Math.max(...list.blocks.map((b) => b.moved?.height ?? 0)), those = list.blocks.filter((b) => b.moved?.height === height);
  return { list, at, sure, last: { height, time: those[0].moved?.time ?? 0, bitcoin: those.reduce((sum, b) => sum + b.value, 0) }, unmoved: list.unmoved };
}

/** @returns {Promise<Newest>} */
async function newest() {
  const [last, unmoved, time] = await json("/api/series/bulk?series=patoshi_last_outflow_height,patoshi_supply,timestamp&index=height&start=-1", { limit });
  const now = { height: time.start, time: time.data[0], last: last.data[0], unmoved: unmoved.data[0] };
  if (last.start !== now.height || unmoved.start !== now.height || !Object.values(now).every(Number.isFinite)) throw new Error("satoshi: the newest block came without all it should say");
  return now;
}

const same = (/** @type {number} */ a, /** @type {number} */ b) => Math.round(a * SATS) === Math.round(b * SATS);
/** @param {{ last: { height: number }, unmoved: number }} said @param {Newest} now */
const agree = (said, now) => said.last.height === now.last && same(said.unmoved, now.unmoved);

/** The newest spend, read from its own block. @param {List} list @param {Newest} now @returns {Promise<Known>} */
async function unlisted(list, now) {
  const [left, time] = await json(`/api/series/bulk?series=patoshi_supply,timestamp&index=height&start=${now.last - 1}&end=${now.last + 1}`, { limit });
  const bitcoin = left.data[0] - left.data[1];
  if (!(now.last > from(list, now, true).last.height && now.unmoved < list.unmoved && bitcoin > 0 && same(left.data[1], now.unmoved) && Number.isFinite(time.data[1]))) throw new Error(`satoshi: block ${now.last} doesn't say what was spent in it`);
  return { list, at: now, sure: true, last: { height: now.last, time: time.data[1], bitcoin }, unmoved: now.unmoved };
}

/** What is known a minute later. @param {Known} [before] @returns {Promise<Known>} */
export async function read(before) {
  const [known, now] = await Promise.all([
    before ?? json("./blocks.json").then((own) => from(listed(own, own.checked.height), own.checked, false)),
    newest().catch(missed),
  ]);
  if (!now || now.height < known.at.height) return known; // nothing heard, or a server that is behind
  if (agree(known, now)) return { ...known, at: now, sure: true };
  const next = await json("/api/blocks/patoshi", { limit }).then((answer) => from(listed(answer, now.height), now, true)).catch(missed);
  if (next && agree(next, now)) return next;
  const own = from(known.list, now, true);
  return agree(own, now) ? own : unlisted(known.list, now).catch((error) => { missed(error); return { ...known, at: now, sure: false }; });
}

/** What the day brings to the parts under the first screen; each is null when it couldn't be read.
 * @returns {Promise<{ usd: number | null, all: number | null, work: number | null }>} `usd`: dollars for one bitcoin; `all`: all the bitcoin there is; `work`: how many times the work of January 2009 a block takes */
export async function readToday() {
  const [price, chain] = await Promise.all([
    json("/api/v1/prices", { limit }).catch(missed),
    json("/api/series/bulk?series=circulating_supply,difficulty&index=height&start=-1", { limit }).catch(missed),
  ]);
  return { usd: price?.USD ?? null, all: chain?.[0].data[0] ?? null, work: chain?.[1].data[0] ?? null };
}
