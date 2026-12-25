// The numbers that /patina/ holds written in, as no series says them, counted from the chain by a Bitview of our own:
//   bun scripts/patina/counted.mjs DAY [YEAR...]     e.g. 2026-12-24 2009 2025   (a day, UTC, that is over: all as it stood when it ended)
// Of the bitcoin mined in each YEAR (with the fees its blocks earned), how much had moved a week later and how much never has (parts.js, MINED); and how much of what moved in
// the last 1,000 blocks up to its end only went back to an address it came from (index.html, "How it is counted").
const SERVER = process.env.SERVER ?? "http://127.0.0.1:3110", WEEK = 7 * 86400, BLOCKS = 1000;
/** @param {string} path @param {number} [tries] @returns {Promise<any>} */
async function get(path, tries = 5) {
  try {
    const r = await fetch(SERVER + path);
    if (!r.ok) throw new Error(`${path}: ${r.status}`);
    return r.headers.get("content-type")?.includes("json") ? await r.json() : (await r.text()).trim();
  } catch (error) {
    if (!--tries) throw error;
    await Bun.sleep(300);
    return get(path, tries);
  }
}
/** Does `work` for every height, some at a time. @param {number[]} heights @param {(height: number) => Promise<void>} work */
const each = async (heights, work) => { const left = heights.values(); await Promise.all(Array.from({ length: 24 }, async () => { for (const height of left) await work(height); })); };
const range = (/** @type {number} */ from, /** @type {number} */ to) => Array.from({ length: Math.max(0, to - from) }, (_, i) => from + i);
const share = (/** @type {number} */ part, /** @type {number} */ all) => `${((100 * part) / all).toFixed(1)} in 100`;

const [day, ...years] = process.argv.slice(2);
/** @type {[string[], number[]]} */ const [dates, firsts] = (await get("/api/series/bulk?index=day1&start=0&series=date,first_height")).map((/** @type {{ data: any[] }} */ s) => s.data);
const end = firsts[dates.indexOf(day) + 1];
if (!end) throw new Error(`${day}: not a day that is over`);

for (const year of years) {
  // (A block's own time decides its year, and lies up to two hours off: a day more is read on each side.)
  const from = dates.findIndex((d) => d.startsWith(year)), to = dates.findLastIndex((d) => d.startsWith(year)), sum = { mined: 0, week: 0, never: 0 };
  if (from < 0) throw new Error(`${year}: no day of it`);
  await each(range(Math.max(1, firsts[Math.max(0, from - 1)]), Math.min(end, firsts[to + 2] ?? end)), async (height) => {
    const id = await get(`/api/block/${await get(`/api/block-height/${height}`)}/txid/0`), [{ status, vout }, spends] = await Promise.all([get(`/api/tx/${id}`), get(`/api/tx/${id}/outspends`)]);
    if (String(new Date(status.block_time * 1000).getUTCFullYear()) !== year) return;
    vout.forEach((/** @type {{ value: number }} */ { value }, /** @type {number} */ i) => {
      const { spent, status: at } = spends[i], moved = spent && at.block_height < end;
      sum.mined += value;
      if (!moved) sum.never += value;
      else if (at.block_time - status.block_time <= WEEK) sum.week += value;
    });
  });
  console.log(`mined in ${year}: ${sum.mined / 1e8} bitcoin, moved within a week ${share(sum.week, sum.mined)}, never ${share(sum.never, sum.mined)}`);
}

let moved = 0, back = 0;
await each(range(end - BLOCKS, end), async (height) => {
  const hash = await get(`/api/block-height/${height}`), { tx_count } = await get(`/api/block/${hash}`);
  for (let at = 0; at < tx_count; at += 25) for (const { vin, vout } of await get(`/api/block/${hash}/txs/${at}`)) {
    if (vin[0].is_coinbase) continue;
    const from = new Set(vin.map((/** @type {any} */ i) => i.prevout.scriptpubkey));
    for (const { prevout } of vin) moved += prevout.value;
    for (const { value, scriptpubkey } of vout) if (from.has(scriptpubkey)) back += value;
  }
});
console.log(`blocks ${end - BLOCKS} to ${end - 1}: ${moved / 1e8} bitcoin moved, back to an address it came from ${share(back, moved)}`);
