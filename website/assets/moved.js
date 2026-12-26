// @ts-check
// How much bitcoin a payment moved, at least: one rule for every page that sizes or names payments by it.
// A payment's outputs added up count its change too, often most of it. So what goes to an address it came from is left out, and where at most a hundredth does and
// two or more addresses get something, the largest share as well: it may be change sent to a new address, and a few sats that come back are none.
// What an OP_RETURN holds is out too: nobody receives it. A careful low figure, not a sure one: some of the rest may be the sender's own.
// So a page says "moved, at least" or "went to other addresses", never "surely", "paid" or "to somebody else".
//
//   import { told, opened } from "/assets/moved.js";
//   const moved = told(row) ?? opened(await json(`/api/tx/${row.txid}`));   // undefined: not known yet, so no sum
//   moved.single ? "at most" : "at least"                                    // and only those that aren't single go into a sum or a headline
//
// Most rows tell it themselves; the rest cost a request each (2 to 4 kB), so open the largest `value` first, and only so many.

/** `least`: what it moved at least, in sats. `single`: one address gets it all, and at most a hundredth comes back: somebody may be moving their own, so `least` is the most it can be, stays out of every sum and gets no headline.
 * @typedef {{ least: number, single: boolean }} Moved */

/** What comes back must be more than this part of all to be its change. */
const BACK = 0.01;

/** How the script of an output that only carries a message begins. */
const OP_RETURN = "6a";

/**
 * What the server's row of a waiting payment (/api/mempool-blocks/{index}) tells; undefined: it has to be opened.
 * The one place to read the server's own `sent_least` once it says it: nothing has to be opened then.
 * @param {{ value: number, value_returned?: number }} row @returns {Moved | undefined}
 */
export const told = ({ value, value_returned = 0 }) => (!value || value_returned > value * BACK ? { least: value - value_returned, single: false } : undefined);

/**
 * What a payment's own answer (/api/tx/{txid}) tells; undefined for a miner's own payment, or while the server doesn't know what is spent.
 * @param {{ vin: { prevout: { scriptpubkey: string } | null }[], vout: { value: number, scriptpubkey: string }[] }} payment @returns {Moved | undefined}
 */
export function opened({ vin, vout }) {
  if (vin.some(({ prevout }) => !prevout)) return undefined;
  const from = new Set(vin.map(({ prevout }) => prevout?.scriptpubkey)), /** @type {Map<string, number>} */ others = new Map();
  let back = 0, sent = 0;
  for (const { value, scriptpubkey } of vout) {
    if (!value || scriptpubkey.startsWith(OP_RETURN)) continue;
    if (from.has(scriptpubkey)) { back += value; continue; }
    sent += value;
    others.set(scriptpubkey, (others.get(scriptpubkey) ?? 0) + value);
  }
  const change = back > (sent + back) * BACK;
  return { least: change || others.size < 2 ? sent : sent - Math.max(...others.values()), single: others.size === 1 && !change };
}
