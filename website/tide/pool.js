// @ts-check
// A worker: asks the server who waits, every few seconds while somebody looks, and tells the page (live.js) what changed.
// (By its place beside this one: a worker has no import map, and a release has its scripts at an address of their own.)
import { BitviewClientBase, BitviewError } from "../modules/bitview-client/core.js";
import { Line } from "./line.js";
/** @import { Change, Columns } from "./line.js" */

/** One of the next blocks as the server expects it; the last one is all who stand behind the others. @typedef {{ nTx: number, blockVSize: number, totalFees: number, medianFee: number, feeRange: number[] }} Coming */
/** `took`: those shown that it took; `stayed`: those of the next block that it didn't. Both null when the page was away too long to be told.
 * @typedef {{ height: number, count: number, took: Int32Array | null, stayed: Int32Array | null }} Block */
/** `rates`: who waits by what is paid, dearest first, as [sat/vB, vB]; `past`: the last two days' blocks. @typedef {{ usd?: number, fees?: { fastestFee: number }, rates?: [number, number][], past?: { time: number, tenth: number }[] }} Figures */
/** What `told` hears: every list holds numbers of payments. `first`: the first anybody hears; `missed`: nobody looked for long, or the server was silent: draw what is, play nothing. `undone`: heights of blocks that count no more.
 * @typedef {Change & { first: boolean, missed: boolean, blocks: Block[], undone: number[] }} News */
/** @typedef {{ silent: boolean, heard: number, node?: boolean, look?: { news: News, columns: Columns, order: Int32Array, ends: number[], coming: Coming[], figures: Figures, named: Named } }} Told */
/** Those of the payments known one by one behind the next block that move most and take most room, and since when they wait (ms; undefined: not told). @typedef {{ largest?: { n: number, since?: number }, heaviest?: { n: number, since?: number } }} Named */

/** Between two looks, and after which silence the page is told, in ms. */
const EVERY = 4000, SILENT = 15_000;
/** So long the server may take over a few hundred bytes, and over anything, in ms: a slow line's group (250 KB) takes its time. */
const PATIENCE = 12_000, LONGEST = 120_000;
/** After so long without a look nothing is replayed: what is, is. Blocks beyond so many at once neither: their lists are 220 KB each. */
const AWAY = 60_000, BLOCKS = 3;
/** So often one look asks until the queue has let go of what a block took, and until all groups are of one moment: two servers in turn never say the same, so not for long. */
const ROUNDS = 6, AGREE = 2;
/** A group larger than a block (vB) is the last one, which the server doesn't list. */
const LISTED = 1e6;

// (One client: it stays with the server that answered first, so a copy and what changed in it come from one.)
const client = new BitviewClientBase({ baseUrl: location.origin, memCache: false, browserCache: false, timeout: LONGEST });
/** Asked once: the next look asks again. @param {string} path @param {number} [limit] */
const get = (path, limit) => client.get(path, { within: 0, signal: limit ? AbortSignal.timeout(limit) : undefined });
/** @param {string} path @param {number} [limit] @returns {Promise<any>} */
const json = async (path, limit) => (await get(path, limit)).json();
/** The same, or null when the server doesn't have it. @param {string} path */
const maybe = (path) => json(path).catch((error) => { if (error instanceof BitviewError && error.status === 404) return null; throw error; });
const rest = (/** @type {number} */ ms) => new Promise((done) => setTimeout(done, ms));

const line = new Line();
/** The groups as last read: `hash` names the copy for the server, `tip` is the block it was read after (undefined: the first look's, read beside the blocks). @type {{ hash: string, tip: string | undefined, stats: Coming | null, list: Int32Array }[]} */ let copies = [];
/** The newest blocks, newest first; empty before the first look. @type {{ id: string, height: number, timestamp: number, tx_count: number }[]} */ let chain = [];
/** Blocks not told yet, with all that went into each (null when it wasn't asked). @type {{ block: any, ids: Set<string> | null }[]} */ let found = [];
/** @type {number[]} */ let undone = [];
/** Whether a block not told yet took it. @param {number} n */
const inBlock = (n) => found.some(({ ids }) => ids?.has(line.idOf(n)));
/** The server's words on the groups, and where each ended, as last told. @type {Coming[]} */ let told = [];
/** @type {number[]} */ let ends = [];
/** @type {Figures} */ const figures = {};
/** When those named came, in ms, by ID. @type {Map<string, number>} */ let dates = new Map();
let heard = 0, turn = 0, seen = false;

const same = (/** @type {unknown} */ a, /** @type {unknown} */ b) => JSON.stringify(a) === JSON.stringify(b);

/** Everybody who waits, in the server's words. @param {Coming[]} coming */
const waiting = (coming) => coming.reduce((sum, { nTx }) => sum + nTx, 0);

/** Reads a group: what changed in it, or after a block all of it (nearly all is new then, and those who left would be named too: twice the bytes). @param {number} k */
async function readGroup(k) {
  const tip = chain[0]?.id, was = copies[k]?.tip === tip ? copies[k] : undefined, path = `/api/mempool-blocks/${k}`, news = await maybe(was ? `${path}/diff/${was.hash}` : path);
  // (Fewer groups than a moment ago: the next round knows.)
  if (!news) { delete copies[k]; return; }
  /** @type {number[]} */ const list = [];
  for (const step of news.order ?? news.transactions) {
    if (Array.isArray(step)) for (let i = step[0]; i < step[0] + step[1]; i++) list.push(/** @type {any} */ (was).list[i]);
    else list.push(line.add(step));
  }
  copies[k] = { hash: news.hash, tip, stats: news.stats, list: Int32Array.from(list) };
}

/** Which blocks came since the last look, and which no longer count. @param {boolean} missed */
async function followChain(missed) {
  const now = await json("/api/blocks"), known = new Map(chain.map(({ id }, i) => [id, i])), at = now.findIndex((/** @type {any} */ { id }) => known.has(id));
  if (chain.length) {
    const fresh = now.slice(0, at === -1 ? undefined : at).reverse(), listed = !missed && at !== -1 && fresh.length + found.length <= BLOCKS;
    const lists = await Promise.all(fresh.map((/** @type {any} */ { id }) => (listed ? json(`/api/block/${id}/txids`) : null)));
    const gone = chain.slice(0, at === -1 ? 0 : known.get(now[at].id)).map(({ height }) => height);
    // (One that came and went between two looks is never told.)
    found = [...found.filter(({ block }) => !gone.includes(block.height)), ...fresh.map((/** @type {any} */ block, /** @type {number} */ i) => ({ block, ids: lists[i] && new Set(lists[i]) }))];
    undone.push(...gone);
  }
  chain = now;
}

/** The first look: the next block alone, which comes with its own figures and so is of one moment by itself. All of it is asked in one breath: on a slow line a question that waits for another's answer costs a trip more. */
async function glimpse() {
  const [blocks, coming] = await Promise.all([json("/api/blocks"), /** @type {Promise<Coming[]>} */ (json("/api/v1/fees/mempool-blocks", PATIENCE)), readGroup(0)]), [next] = copies;
  chain = blocks;
  if (!next) return { coming, groups: [] };
  next.tip = chain[0].id;
  coming[0] = /** @type {Coming} */ (next.stats);
  return { coming, groups: [next.list] };
}

/**
 * One look: the groups as they were in one moment. The server says in one answer what each of them holds; a copy it says the same of is of that moment too.
 * @returns {Promise<{ coming: Coming[], groups: Int32Array[] }>}
 */
async function look() {
  for (let round = 1; round <= ROUNDS; round++) {
    if (round > 1) await rest(500);
    // (From the second round on all are asked in one breath: on a slow line the queue has moved on before a second question arrives.)
    const [tip, coming] = await Promise.all([
      get("/api/blocks/tip/hash", PATIENCE).then((answer) => answer.text()), /** @type {Promise<Coming[]>} */ (json("/api/v1/fees/mempool-blocks", PATIENCE)),
      ...(round > 1 && !found.length ? copies.map((_, k) => readGroup(k)) : []),
    ]);
    if (tip.trim() !== chain[0]?.id) {
      const news = chain.length > 0;
      await followChain(Date.now() - heard > AWAY);
      if (news) continue;
    }
    // The chain has a block a moment before the queue has let go of what it took: until then nothing is read.
    // (Twice at most: more may have come since than it took, and then the number never tells. What the groups hold does, below.)
    const taken = line.order.filter(inBlock).length;
    if (round < 3 && taken && waiting(coming) > waiting(told) - taken / 2) continue;
    const listed = coming.filter(({ blockVSize, nTx }, k) => nTx && (k < coming.length - 1 || blockVSize <= LISTED));
    copies.length = Math.min(copies.length, listed.length);
    await Promise.all(listed.map((stats, k) => (same(stats, copies[k]?.stats) ? undefined : readGroup(k))));
    const gap = copies.findIndex((copy) => !copy);
    if (gap !== -1) copies.length = gap;
    // (On a slow line, or with another server answering each time, they may never be: then what came last will do. Somebody may be missing until the next look.)
    if (round < AGREE && !listed.every((stats, k) => same(stats, copies[k]?.stats))) continue;
    const groups = copies.map(({ list }) => list);
    if (groups.some((list) => list.some(inBlock))) continue;
    return { coming, groups };
  }
  throw new Error("The queue still holds what the last block took");
}

/** What stands around the queue. One that fails keeps its last answer. @param {boolean} block a new one came */
async function askFigures(block) {
  // (The first two are all the page's first line needs: told at once, long before the queue.)
  const both = () => { if (!seen && figures.usd && figures.fees) postMessage({ figures }); };
  const asks = [
    json("/api/v1/prices").then(({ USD }) => { figures.usd = USD; both(); }),
    json("/api/v1/fees/precise").then((fees) => { figures.fees = fees; both(); }),
    json("/api/mempool").then(({ fee_histogram }) => { figures.rates = fee_histogram; }),
  ];
  // (A block that took nobody, or one payment, says nothing of what gets in: its tenth is null or 0.)
  if (block || !figures.past) asks.push(json("/api/series/bulk?series=timestamp_monotonic,tx_effective_fee_rate_p10&index=height&start=-288").then(([times, tenths]) => {
    figures.past = times.data.map((/** @type {number} */ time, /** @type {number} */ i) => ({ time, tenth: tenths.data[i] || Infinity }));
  }));
  for (const { reason } of (await Promise.allSettled(asks)).filter((ask) => ask.status === "rejected")) console.warn(reason);
}

/** Since when payments wait, in ms, as our server saw them come; undefined where it doesn't know. @param {string[]} ids @returns {Promise<(number | undefined)[]>} */
const since = async (ids) => (await json(`/api/v1/transaction-times?${ids.map((id) => `txId[]=${id}`).join("&")}`, PATIENCE)).map((/** @type {number} */ s) => (s ? 1000 * s : undefined));

/** @param {Int32Array[]} groups @returns {Promise<Named>} */
async function name([, ...groups]) {
  const { value, vsize } = line.columns, most = (/** @type {Float64Array} */ column) => groups.reduce((/** @type {number | undefined} */ best, list) => list.reduce((/** @type {number | undefined} */ best, n) => (best === undefined || column[n] > column[best] ? n : best), best), undefined);
  const found = Object.entries({ largest: most(value), heaviest: most(vsize) }).flatMap(([what, n]) => (n === undefined ? [] : [{ what, n, id: line.idOf(n) }])), asked = [...new Set(found.map(({ id }) => id).filter((id) => !dates.has(id)))];
  // (Without an answer the picture stands all the same, and the next look asks again.)
  const told = asked.length ? await since(asked).catch((error) => (console.warn(error), [])) : [];
  dates = new Map([...dates, ...asked.map((id, i) => /** @type {[string, number | undefined]} */ ([id, told[i]]))].filter(/** @returns {entry is [string, number]} */ (entry) => entry[1] !== undefined && found.some(({ id }) => id === entry[0])));
  return Object.fromEntries(found.map(({ what, n, id }) => [what, { n, since: dates.get(id) }]));
}

/** @param {{ coming: Coming[], groups: Int32Array[], named: Named }} now */
function tell({ coming, groups, named }) {
  const shown = line.order, next = shown.slice(0, ends[0] ?? 0);
  const blocks = found.map(({ block, ids }) => {
    const took = ids && shown.filter((n) => ids.has(line.idOf(n))), stayed = ids && next.filter((n) => !inBlock(n));
    // (The first one in a block pays the miner and never waited.)
    return { height: block.height, count: block.tx_count - 1, took, stayed };
  });
  const { change, ends: places } = line.take(groups);
  ends = places;
  // (Somebody stood in two groups, so somebody else may stand in none: the next look asks what changed in all of them.)
  if (line.order.length < groups.reduce((sum, list) => sum + list.length, 0)) for (const copy of copies) copy.stats = null;
  const now = Date.now();
  // (Copies, whole, so that the page only has to put them in place.)
  const columns = /** @type {Columns} */ (Object.fromEntries(Object.entries(line.columns).map(([name, column]) => [name, column.slice()])));
  const missed = seen && (now - heard > AWAY || found.some(({ ids }) => !ids) || away && found.length > 0);
  away = hidden;
  say({ silent: false, heard: now, look: { news: { ...change, first: !seen, missed, blocks, undone }, columns, order: line.order, ends, coming, figures, named } }, Object.values(columns).map(({ buffer }) => buffer));
  heard = now; seen = true; told = coming; found = []; undone = [];
}
/** @param {Told} news @param {Transferable[]} [given] */
const say = (news, given = []) => postMessage(news, given);

/** `away`: nobody has looked since the last look: a block found meanwhile isn't played. */
let hidden = false, away = false, wake = () => {};
async function run() {
  const started = Date.now();
  for (;;) {
    try {
      // First the next block alone, then all of them: something stands there four times sooner.
      const first = !seen, [, now] = await Promise.all([(turn++ % 8 === 0 || !figures.usd || !figures.fees || !figures.rates || !figures.past) && askFigures(false), first ? glimpse() : look()]);
      if (found.length) await askFigures(true);
      tell({ ...now, named: await name(now.groups) });
      if (first) continue;
    } catch (error) {
      console.warn(error);
      if (Date.now() - (heard || started) > SILENT) say({ silent: true, heard, node: error instanceof BitviewError && error.code === "state_updating" });
    }
    await new Promise((done) => {
      // (Nothing is asked while hidden: the time that runs out then only waits to be seen again.)
      const timer = setTimeout(() => hidden || done(undefined), EVERY);
      wake = () => { if (!hidden) { clearTimeout(timer); done(undefined); } };
    });
  }
}

/**
 * Where a payment is. `rate`: what is paid for it, with those that pay for it; `ahead`: how much stands before it, in vB; `by`: what took its place.
 * @param {string} id @returns {Promise<{ state: "waiting" | "mined" | "replaced" | "gone" | "unknown", n?: number, rate?: number, ahead?: number, minutes?: { early: number, late: number, likely: number } | null, block?: { height: number, hash: string, time: number }, by?: string }>}
 */
export async function find(id) {
  const n = line.numberOf(id), said = await maybe(`/api/tx/${id}/progress`);
  if (said) {
    const { state, position, minutes, fee, vsize, block, replaced_by } = said;
    return { state: state === "dropped" ? "gone" : state, n, ...(position && { ahead: position.vsize_ahead, minutes, rate: fee / vsize }), ...(block && { block }), ...(replaced_by && { by: replaced_by.txid }) };
  }
  // A server from before that question (prod on 25 December 2026): three smaller ones. This half goes once every server knows it.
  const mined = async () => {
    const status = await maybe(`/api/tx/${id}/status`);
    return status?.confirmed ? { state: /** @type {const} */ ("mined"), block: { height: status.block_height, hash: status.block_hash, time: status.block_time } } : null;
  };
  const block = await mined();
  if (block) return block;
  const rate = (await maybe(`/api/v1/cpfp/${id}`))?.effectiveFeePerVsize;
  if (rate !== undefined) return { state: "waiting", n, rate };
  const by = (await maybe(`/api/v1/tx/${id}/rbf`))?.replacements?.tx.txid;
  if (by && by !== id) return { state: "replaced", by };
  return (await mined()) ?? { state: "unknown" }; // (a block found between the questions)
}

onmessage = async ({ data }) => {
  if ("hidden" in data) { hidden = data.hidden; away ||= hidden; wake(); }
  if (data.ask) postMessage({ found: data.ticket, ...(await { find, since: (/** @type {number} */ n) => since([line.idOf(n)]).then(([at]) => at), open: (/** @type {string} */ id) => json(`/api/tx/${id}`, PATIENCE) }[/** @type {"find" | "since" | "open"} */ (data.ask)](data.of).then((answer) => ({ answer }), (error) => ({ error: String(error.message ?? error) }))) });
};
self.addEventListener("online", () => wake());
run();
