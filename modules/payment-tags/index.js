// @ts-check
// What a payment is, in words anybody follows: one list of names and sentences for every page that says it, and how each
// is told, from the server's own series once a block has it, from the payment itself while it waits. Never what the data
// in it says, and never whose it is.

/** @typedef {Record<string, boolean | number>} Flags The values of `SERIES` for one payment, by series id. */
/** @typedef {{ name: string, says: string, of: string[], href?: string }} Tag of: the series that show it, any of them. */

/** What it is, the first thing said, and the same before a block has it as after: only what the payment itself shows. One that
 * none of them fits is `PLAIN`. @type {Tag[]} */
const WHAT = [
  { name: "Writes data into the chain", of: ["has_inscription", "has_op_return"], says: "Besides moving coins, it leaves something in Bitcoin’s public record, where it stays for good." },
  { name: "Pays many at once", of: ["is_batch_payout"], says: "It makes at least five coins for each one it spends: a batch payout, as from a service to its users." },
  { name: "Gathers coins", of: ["is_consolidation"], says: "It spends at least five coins for each one it makes: a consolidation, which turns many into few." },
  { name: "Mixes coins", of: ["is_coinjoin"], says: "It looks like a CoinJoin: many people in one payment, to hide whose coin went where." },
];
/** @type {Tag} */ const PLAIN = { name: "An ordinary payment", of: [], says: "Coins go in and coins come out. It doesn’t gather them, mix them or pay out to many." };
/** @type {Tag} */ const REWARD = { name: "Pays the miner", of: [], says: "The first payment of its block: the new coins and the fees, for whoever mined it." };

/** How it's made, the rarest first. @type {Tag[]} */
const HOW = [
  { name: "Inscription", of: ["has_inscription"], says: "Its data stands among its signatures, written the way Ordinals inscriptions are." },
  { name: "OP_RETURN", of: ["has_op_return"], says: "It has an output made to hold data. Nobody can ever spend that one." },
  { name: "Made-up keys", of: ["has_fake_pubkey", "has_fake_scripthash"], says: "Where a key or an address should stand, it has data, or a key that can’t be real." },
  { name: "Colored coins", of: ["is_epobc"], says: "It’s marked the way an early kind of token on Bitcoin marked its payments." },
  { name: "Post-quantum", of: ["has_post_quantum_script"], says: "It uses a lock meant to hold even against a quantum computer.", href: "/exposed/post-quantum/" },
  { name: "Helped by a later payment", of: ["is_cpfp_parent"], says: "A later payment that spends from it pays extra, so that miners take both together." },
  { name: "Helps an earlier payment", of: ["is_cpfp_child"], says: "It pays more than its own share, so that miners take an earlier payment it builds on as well." },
  { name: "Unusual signatures", of: ["has_sighash_none", "has_sighash_single", "has_sighash_anyone_can_pay"], says: "One of its signatures covers only a part of it, which lets others add to it or change the rest." },
  { name: "Nonstandard", of: ["is_nonstandard"], says: "By Bitcoin Core’s usual rules it wouldn’t be passed on, so it likely went to a miner directly." },
  { name: "Dust", of: ["has_dust_output"], says: "It makes a coin so small that Bitcoin Core counts it as not worth the cost of spending." },
  { name: "Anchor", of: ["has_p2a"], says: "It makes or spends an anchor, a coin anybody can spend to raise the fee of the payment it’s in." },
  { name: "Annex", of: ["has_annex"], says: "One of its inputs has an extra field, which Taproot keeps free for later use." },
  { name: "Unknown lock", of: ["has_unknown_script", "has_empty_script"], says: "It makes or spends a coin locked in none of the known ways." },
  { name: "Bare multisig", of: ["has_p2ms"], says: "It makes or spends a coin held by several keys, written out without an address." },
  { name: "Public key", of: ["has_p2pk"], says: "It makes or spends a coin held by a bare public key, as in Bitcoin’s first years." },
  { name: "Taproot", of: ["has_p2tr"], says: "It makes or spends coins at addresses that begin with bc1p, in use since 2021." },
  { name: "SegWit", of: ["has_p2wpkh", "has_p2wsh", "wraps_segwit"], says: "It makes or spends coins of a kind in use since 2017, whose signatures count for less in a block." },
  { name: "Script address", of: ["has_p2sh"], says: "It makes or spends coins at addresses that begin with 3, in use since 2012." },
  { name: "Legacy", of: ["has_p2pkh"], says: "It makes or spends coins at addresses that begin with 1, the first kind there was." },
  { name: "Replaceable", of: ["is_rbf_signaling"], says: "It says that its sender may replace it with one that pays more, until a block takes it." },
];
/** By `tx_version`, which is 255 for any other. @type {Record<number, Tag>} */
const VERSIONS = {
  1: { name: "Version 1", of: [], says: "The first format for a payment, from 2009." },
  2: { name: "Version 2", of: [], says: "The format since 2016, in which a coin can be held back for a time after it moves." },
  3: { name: "Version 3", of: [], says: "A format kept small, so that a later payment can always raise its fee." },
  255: { name: "Unusual version", of: [], says: "Its version number is none of the three Bitcoin gives a meaning to." },
};

/** What the coinbase of a block shows of the block. */
export const BLOCK = {
  stratumV2: { name: "Tagged Stratum V2", says: "Its first payment says “Sv2”: the pool’s own word that it used the newer way for miners and pools to talk.", of: [] },
  bip54: { name: "BIP 54 coinbase", says: "Its first payment is locked to its height, as BIP 54 proposes, so that no two blocks can ever begin alike.", of: [] },
};

/** All that's read of a mined payment, in one request (the server answers 32 at most). */
export const SERIES = [...new Set([...WHAT, ...HOW].flatMap((tag) => tag.of).filter((id) => id !== "wraps_segwit")), "tx_version"];

/** Its tags: what it is, then how it's made. @param {any} tx as `/api/tx/{txid}` tells it @param {Flags} flags @returns {{ what: Tag[], how: Tag[] }} */
export function tagsOf(tx, flags) {
  // (SegWit wrapped in a script address: the series tell by the address, the payment by its signatures.)
  const all = /** @type {Flags} */ ({ ...flags, wraps_segwit: tx.vin.some((/** @type {any} */ v) => v.witness?.length && v.prevout?.scriptpubkey_type === "p2sh") });
  const shown = (/** @type {Tag} */ tag) => tag.of.some((id) => all[id]);
  const what = tx.vin[0].is_coinbase ? [REWARD] : WHAT.filter(shown);
  return { what: what.length ? what : [PLAIN], how: [...HOW.filter(shown), VERSIONS[Number(all.tx_version)] ?? VERSIONS[255]] };
}

/** Below these, in sats, Bitcoin Core counts a coin as dust. @type {Record<string, number>} */
const DUST = { p2pkh: 546, p2sh: 540, v0_p2wpkh: 294, v0_p2wsh: 330, v1_p2tr: 330, anchor: 240, empty: 471 };
/** The types of coin, as the series are named. @type {Record<string, string>} */
const KINDS = { p2pk: "has_p2pk", p2pkh: "has_p2pkh", p2sh: "has_p2sh", v0_p2wpkh: "has_p2wpkh", v0_p2wsh: "has_p2wsh", v1_p2tr: "has_p2tr", anchor: "has_p2a", multisig: "has_p2ms", unknown: "has_unknown_script", empty: "has_empty_script" };
const NO_ADDRESS = new Set(["multisig", "op_return", "empty", "unknown"]);

/** The Ordinals envelope, OP_0 OP_IF "ord", in the script a Taproot input shows. @param {any} v */
function inscribes({ prevout, witness = [] }) {
  if (prevout?.scriptpubkey_type !== "v1_p2tr") return false;
  const all = annexOf({ prevout, witness }) ? witness.slice(0, -1) : witness;
  return all.length > 1 && /^(?:..)*?0063036f7264/.test(all.at(-2));
}
/** @param {any} v */
const annexOf = ({ prevout, witness = [] }) => prevout?.scriptpubkey_type === "v1_p2tr" && witness.length > 1 && witness.at(-1).startsWith("50");
/** The last byte of each of an input's signatures, which says what it covers. @param {any} v */
function covers({ prevout, witness = [], scriptsig = "" }) {
  if (prevout?.scriptpubkey_type === "v1_p2tr") return witness.filter((/** @type {string} */ w) => w.length === 130).map((/** @type {string} */ w) => parseInt(w.slice(-2), 16));
  const pushed = [];
  for (let i = 0; i < scriptsig.length; ) {
    const op = parseInt(scriptsig.slice(i, i + 2), 16);
    i += 2;
    if (op > 75) continue;
    pushed.push(scriptsig.slice(i, i + op * 2));
    i += op * 2;
  }
  return [...witness, ...pushed].filter((s) => /^30/.test(s) && s.length === (parseInt(s.slice(2, 4), 16) + 3) * 2).map((s) => parseInt(s.slice(-2), 16));
}
/** Many who mix: no address twice, and at most half as many different amounts as coins in and out, each zero its own. @param {any[]} coins */
function mixes(coins) {
  const addresses = coins.filter((c) => !NO_ADDRESS.has(c.scriptpubkey_type)).map((c) => c.scriptpubkey);
  const amounts = coins.map((c) => c.value).filter(Boolean);
  return new Set(addresses).size === addresses.length && new Set(amounts).size + coins.length - amounts.length <= coins.length / 2;
}

/** The same flags of a payment no block has yet, from the payment itself, by the series' own definitions. What it can't tell
 * so (a post-quantum lock, keys made up to hold data) is left out until it's mined.
 * @param {any} tx as `/api/tx/{txid}` tells it, with what it spends @param {{ helped?: boolean, helps?: boolean }} [near] by the payments it waits with @returns {Flags} */
export function flagsOf(tx, { helped = false, helps = false } = {}) {
  const coinbase = tx.vin[0].is_coinbase, spent = coinbase ? [] : tx.vin.map((/** @type {any} */ v) => v.prevout), takes = tx.vin.length, gives = tx.vout.length;
  const has_op_return = tx.vout.some((/** @type {any} */ o) => o.scriptpubkey_type === "op_return"), has_inscription = tx.vin.some(inscribes);
  const bytes = tx.vin.flatMap(covers).filter((/** @type {number} */ b) => [1, 2, 3].includes(b & 0x7f));
  return {
    ...Object.fromEntries([...spent, ...tx.vout].flatMap((c) => (KINDS[c.scriptpubkey_type] ? [[KINDS[c.scriptpubkey_type], true]] : []))),
    has_op_return,
    has_inscription,
    has_annex: tx.vin.some(annexOf),
    has_dust_output: !coinbase && tx.vout.some((/** @type {any} */ o) => o.value < (DUST[o.scriptpubkey_type] ?? 0)),
    has_sighash_none: bytes.some((/** @type {number} */ b) => (b & 0x7f) === 2),
    has_sighash_single: bytes.some((/** @type {number} */ b) => (b & 0x7f) === 3),
    has_sighash_anyone_can_pay: bytes.some((/** @type {number} */ b) => b > 0x80),
    is_batch_payout: !coinbase && gives >= takes * 5,
    is_consolidation: takes >= gives * 5,
    is_coinjoin: takes >= 5 && gives >= 5 && takes < gives * 5 && gives < takes * 5 && !has_op_return && !has_inscription && mixes([...spent, ...tx.vout]),
    is_cpfp_parent: helped,
    is_cpfp_child: helps,
    is_rbf_signaling: tx.vin.some((/** @type {any} */ v) => v.sequence < 0xfffffffe),
    tx_version: [1, 2, 3].includes(tx.version) ? tx.version : 255,
  };
}
