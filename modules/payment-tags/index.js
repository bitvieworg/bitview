// @ts-check
// What a payment is, in words anybody follows: one list of names and sentences for every page that says it. All of it is
// told from the payment itself, waiting or mined, but for the few `SERIES` only the server can tell. Never what the data
// in it says, and never whose it is.

/** @typedef {Record<string, boolean>} Flags What's true of a payment, by the id of the server's series for it. */
/** @typedef {{ name: string, says: string, of: string[], href?: string, usual?: boolean }} Tag of: the flags that show it, any of them; usual: most payments have it, so it's said last and quietly. */

/** What it writes, by its sort alone: never what is written, and never which token. @type {Record<string, Tag>} */
const WRITES = Object.fromEntries(Object.entries({
  begins: ["Begins a new kind of token", "A note in it sets up a new kind of token, kept on Bitcoin by the rules of Runes."],
  makes: ["Makes a new token", "A note in it asks for new tokens of a kind that’s already there, by the rules of Runes."],
  moves: ["Moves a token", "A note in it is about a token: something else people keep on Bitcoin, by rules of its own such as Runes."],
  order: ["Leaves an order for a token", "It carries a short text about a token: to begin one, make more of it or hand it on."],
  image: ["Leaves a picture", "It carries a picture, which stays in Bitcoin’s public record for good."],
  text: ["Leaves a text", "It carries a text, which stays in Bitcoin’s public record for good."],
  audio: ["Leaves a sound", "It carries a sound, which stays in Bitcoin’s public record for good."],
  video: ["Leaves a film", "It carries a film, which stays in Bitcoin’s public record for good."],
  file: ["Leaves a file", "It carries a file, such as a page or a program, which stays in Bitcoin’s public record for good."],
  link: ["Leaves a link", "It points to something left in Bitcoin’s public record before, instead of leaving it there again."],
  empty: ["Leaves an empty page", "It’s written the way pictures and texts are left in Bitcoin’s public record, but with nothing in it."],
  note: ["Leaves a note", "It leaves a few words or numbers in Bitcoin’s public record, where they stay for good."],
}).map(([sort, [name, says]]) => [sort, { name, says, of: ["has_inscription", "has_op_return"] }]));
const GATHERS = { name: "Gathers coins", of: ["is_consolidation"], says: "It spends at least five coins for each one it makes: a consolidation, which turns many into few." };
/** (Its sentence is made where it's told, by where they go.) */
const SPLITS = { name: "Splits coins", of: ["is_batch_payout"], says: "" };
const MIXES = { name: "Likely mixes coins", of: ["is_coinjoin"], says: "It looks like a CoinJoin: many people in one payment, to hide whose coin went where." };
/** What it does with its coins, by where they go. Which of them is the change is never certain, unless it goes back to where
 * it came from. (Many have an address; a bare key has none, so a sentence says "place".) @param {any} tx @param {Flags} flags @returns {Tag} */
function does({ vin, vout }, flags) {
  if (flags.is_coinjoin) return MIXES;
  const from = new Set(vin.map((/** @type {any} */ v) => v.prevout.scriptpubkey)), coins = vout.filter((/** @type {any} */ o) => o.value && !["op_return", "anchor"].includes(o.scriptpubkey_type));
  const to = [...new Set(coins.map((/** @type {any} */ o) => o.scriptpubkey))], others = to.filter((script) => !from.has(script)).length;
  if (!to.length) return { name: "All goes to the miner", of: [], says: "It makes no coin that holds anything: all it spends is the fee, for whoever mines it." };
  if (flags.is_consolidation) return GATHERS;
  if (flags.is_batch_payout && coins.length > vin.length) {
    const goes = !others ? "all for its own sender. Nobody else is paid." : others < 5 ? `which go to ${to.length === 1 ? "one place" : `${to.length} places`}.` : `which go to ${to.length.toLocaleString("en")} places at once: often a service that pays its users.`;
    return { ...SPLITS, says: `It turns ${vin.length === 1 ? "one coin" : `${vin.length} coins`} into ${coins.length.toLocaleString("en")}, ${goes}` };
  }
  if (coins.some((/** @type {any} */ o) => NO_ADDRESS.has(o.scriptpubkey_type) && !o.scriptpubkey_address)) return { name: "Pays without an address", of: [], says: "It locks a coin in a way that has no address. Some old wallets pay so, and some people write data this way." };
  if (!others) return { name: "Goes back to its own sender", of: [], says: "All it spends, less the fee, goes back to where it came from. Nobody else is paid." };
  const says =
    others < to.length ? `Somebody pays ${others > 1 ? "several others" : "somebody"}, and the change comes back to where it came from.`
    : others === 1 ? "All it spends, less the fee, goes to one place, with no change: somebody pays, or moves their own coins."
    : others === 2 ? "Somebody pays somebody, and the change comes back: that’s what most payments to two places are. Which of the two is the change, it doesn’t say."
    : "Somebody pays several others at once. One of the coins it makes is often the sender’s own change.";
  return { name: "An ordinary payment", of: [], says };
}
/** @type {Tag} */ const REWARD = { name: "Pays the miner", of: [], says: "The first payment of its block: the new coins and the fees, for whoever mined it." };

/** How it's made, the rarest first, then what's usual. @type {Tag[]} */
const HOW = [
  { name: "Inscription", of: ["has_inscription"], says: "Its data stands among its signatures, written the way Ordinals inscriptions are." },
  { name: "OP_RETURN", of: ["has_op_return"], says: "It has an output made to hold data. Nobody can ever spend that one." },
  { name: "Made-up keys", of: ["has_fake_pubkey", "has_fake_scripthash"], says: "Where a key or an address should stand, it has data, or a key that can’t be real." },
  { name: "Colored coins", of: ["is_epobc"], says: "It’s marked the way an early kind of token on Bitcoin marked its payments." },
  { name: "Post-quantum", of: ["has_post_quantum_script"], says: "It uses a lock meant to hold even against a quantum computer.", href: "/exposed/post-quantum/" },
  { name: "Helped by another", of: ["is_cpfp_parent"], says: "A later payment that spends from it pays extra, so that miners take both together." },
  { name: "Helps another", of: ["is_cpfp_child"], says: "It pays more than its own share, so that miners take an earlier payment it builds on as well." },
  { name: "Unusual signatures", of: ["has_sighash_none", "has_sighash_single", "has_sighash_anyone_can_pay"], says: "One of its signatures covers only a part of it, which lets others add to it or change the rest." },
  { name: "Nonstandard", of: ["is_nonstandard"], says: "It breaks a rule Bitcoin Core has had for the payments it passes on, perhaps one made later than the payment. A block can hold it all the same." },
  { name: "Dust", of: ["has_dust_output"], says: "It makes a coin so small that Bitcoin Core counts it as not worth the cost of spending." },
  { name: "Anchor", of: ["has_p2a"], says: "It makes or spends an anchor, a coin anybody can spend to raise the fee of the payment it’s in." },
  { name: "Annex", of: ["has_annex"], says: "One of its inputs has an extra field, which Taproot keeps free for later use." },
  { name: "Unknown lock", of: ["has_unknown_script", "has_empty_script"], says: "It makes or spends a coin locked in none of the known ways." },
  { name: "Bare multisig", of: ["has_p2ms"], says: "It makes or spends a coin held by a list of keys, written out without an address." },
  { name: "Public key", of: ["has_p2pk"], says: "It makes or spends a coin held by a bare public key, as in Bitcoin’s first years." },
  { name: "Taproot", of: ["has_p2tr"], says: "It makes or spends coins at addresses that begin with bc1p, in use since 2021." },
  { name: "Script address", of: ["has_p2sh"], says: "It makes or spends coins at addresses that begin with 3, in use since 2012." },
  { name: "Legacy", of: ["has_p2pkh"], says: "It makes or spends coins at addresses that begin with 1, the first kind there was." },
  { name: "Replaceable", of: ["is_rbf_signaling"], says: "It says that its sender may replace it with one that pays more, until a block takes it." },
  { name: "SegWit", of: ["has_p2wpkh", "has_p2wsh", "wraps_segwit"], says: "It makes or spends coins of a kind in use since 2017, whose signatures count for less in a block.", usual: true },
];
/** @type {Record<number, Tag>} */
const VERSIONS = {
  1: { name: "Version 1", of: [], says: "The first format for a payment, from 2009.", usual: true },
  2: { name: "Version 2", of: [], says: "The format since 2016, in which a coin can be held back for a time after it moves.", usual: true },
  3: { name: "Version 3", of: [], says: "A format kept small, so that a later payment can always raise its fee." },
};
/** @type {Tag} */ const ODD_VERSION = { name: "Unusual version", of: [], says: "Its version number is none of the three Bitcoin gives a meaning to." };

/** What the coinbase of a block shows of the block. */
export const BLOCK = {
  stratumV2: { name: "Tagged Stratum V2", says: "Its first payment says “Sv2”: the pool’s own word that it used the newer way for miners and pools to talk.", of: [] },
  bip54: { name: "BIP 54 coinbase", says: "Its first payment is locked to its height, as BIP 54 proposes, so that no two blocks can ever begin alike.", of: [] },
};

/** The name of what a flag shows, as the block's map says it too. @param {string} id */
export const flagName = (id) => /** @type {Tag} */ ([GATHERS, SPLITS, MIXES, ...HOW].find((tag) => tag.of.includes(id))).name;

/** What the payment alone can't tell, read from the server once a block has it. Each only adds a tag to how it's made. */
export const SERIES = ["has_post_quantum_script", "has_fake_pubkey", "has_fake_scripthash", "is_epobc", "is_nonstandard"];

/** Its tags: what it is, then how it's made, and the flags they come from.
 * @param {any} tx as `/api/tx/{txid}` tells it, with what it spends @param {Flags} known what else is known of it: `SERIES`, and
 * `is_cpfp_parent` and `is_cpfp_child` by the payments it's tied to @returns {{ what: Tag[], how: Tag[], flags: Flags }} */
export function tagsOf(tx, known) {
  const flags = { ...flagsOf(tx), ...known }, sort = writes(tx), coins = tx.vin[0].is_coinbase ? REWARD : does(tx, flags);
  const how = [...HOW.filter((tag) => tag.of.some((id) => flags[id])), VERSIONS[tx.version] ?? ODD_VERSION];
  return {
    // (Beside what it writes, only what stands out of what it does with its coins.)
    what: coins === REWARD || !sort ? [coins] : [WRITES[sort], ...(coins.of.length ? [coins] : [])],
    how: [...how.filter((tag) => !tag.usual), ...how.filter((tag) => tag.usual)],
    flags,
  };
}

/** Too small a coin to be worth spending, as Bitcoin Core counts it: under three times the bytes it takes to make and to spend. @param {any} o */
function isDust({ value, scriptpubkey }) {
  const size = scriptpubkey.length / 2, segwit = /^(00|5[1-9a-f]|60)/.test(scriptpubkey) && size > 3 && size < 43 && parseInt(scriptpubkey.slice(2, 4), 16) === size - 2;
  return !scriptpubkey.startsWith("6a") && size <= 10_000 && value < 3 * (8 + (size > 252 ? 3 : 1) + size + (segwit ? 67 : 148));
}
/** The types of coin, as the series are named. @type {Record<string, string>} */
const KINDS = { p2pk: "has_p2pk", p2pkh: "has_p2pkh", p2sh: "has_p2sh", v0_p2wpkh: "has_p2wpkh", v0_p2wsh: "has_p2wsh", v1_p2tr: "has_p2tr", anchor: "has_p2a", multisig: "has_p2ms", unknown: "has_unknown_script", empty: "has_empty_script" };
const NO_ADDRESS = new Set(["multisig", "op_return", "empty", "unknown"]);

/** A script's codes, each with what it pushes, up to the first that doesn't parse. @param {string} hex @returns {[number, Uint8Array | null][]} */
function codes(hex) {
  const s = Uint8Array.fromHex(hex), all = /** @type {[number, Uint8Array | null][]} */ ([]);
  for (let i = 0; i < s.length; ) {
    const op = s[i++];
    let length = op > 78 ? 0 : op;
    if (op > 75 && op < 79) {
      const wide = 1 << (op - 76);
      if (i + wide > s.length) break;
      length = s.subarray(i, i + wide).reduceRight((sum, byte) => sum * 256 + byte, 0);
      i += wide;
    }
    if (i + length > s.length) break;
    all.push([op, op > 78 ? null : s.subarray(i, (i += length))]);
  }
  return all;
}
const latin = new TextDecoder("latin1"), text = (/** @type {Uint8Array | null | undefined} */ bytes) => latin.decode(bytes ?? new Uint8Array());

const RUNES_SINCE = 840_000;
/** What the note of an OP_RETURN output does with a token, if it's a token's: Runes by its code, Omni, Colu, Open Assets and
 * CoinSpark by how its first push begins. @param {string} hex @param {number} [height] none while it waits @returns {string | null} its sort in `WRITES` */
function tokenOf(hex, height = Infinity) {
  if (hex.startsWith("6a5d") && height >= RUNES_SINCE) return runeOf(codes(hex).slice(2));
  const first = text(codes(hex).slice(1).find(([, push]) => push?.length)?.[1]);
  // (A swap's memo, "idk:to:…", can begin with the same letters.)
  return first.slice(3, 7) !== ":to:" && ["omni", "CC", "OA\x01\0", "SPK"].some((mark) => first.startsWith(mark)) ? "moves" : null;
}
/** By the numbers a Runes note is made of, seven bits a byte: pairs of a tag and its value, up to a tag of 0. The name of a new
 * kind has tag 4; the kind to make more of has 20, twice (docs.ordinals.com/runes). @param {[number, Uint8Array | null][]} pushes */
function runeOf(pushes) {
  const tags = /** @type {number[]} */ ([]);
  let value = 0, bits = 0, count = 0;
  for (const byte of pushes.some(([, push]) => !push) ? [] : pushes.flatMap(([, push]) => [.../** @type {Uint8Array} */ (push)])) {
    if (bits > 126) return "moves";
    value += (byte & 127) * 2 ** bits;
    bits += 7;
    if (byte > 127) continue;
    if (count % 2 === 0) tags.push(value);
    count++;
    value = bits = 0;
  }
  const pairs = tags.slice(0, count >> 1), end = pairs.indexOf(0), said = end < 0 ? pairs : pairs.slice(0, end);
  return said.includes(4) ? "begins" : said.filter((tag) => tag === 20).length > 1 ? "makes" : "moves";
}
/** What an input inscribes, the Ordinals way (OP_0 OP_IF "ord" in the script a Taproot input shows): the sort of each, by the type it declares.
 * @param {any} v @returns {string[]} */
function inscribed(v) {
  const all = shownBy(v);
  if (v.prevout?.scriptpubkey_type !== "v1_p2tr" || all.length < 2 || !/^c[01].{64}/.test(all.at(-1))) return [];
  const script = codes(all.at(-2)), sorts = [], isNumber = (/** @type {number} */ op) => op === 0x4f || (op > 0x50 && op < 0x61);
  for (let i = 0; i + 2 < script.length; i++) {
    if (script[i][1]?.length !== 0 || script[i + 1][0] !== 0x63 || text(script[i + 2][1]) !== "ord") continue;
    // Tags and their values in pairs, the type's being 1, until an empty push where a tag would stand; after it comes what's written.
    let type, body = "", points = false;
    for (let k = i + 3; k + 1 < script.length; k += 2) {
      const [op, tag] = script[k], [is, value] = script[k + 1];
      if (tag?.length === 0) {
        body = text(value);
        break;
      }
      if ((!tag && !isNumber(op)) || (!value && !isNumber(is))) break;
      if (op === 0x51 || (tag?.length === 1 && tag[0] === 1)) type ??= text(value);
      points ||= op === 0x5b || (tag?.length === 1 && tag[0] === 11);
    }
    if (!body) sorts.push(points ? "link" : "empty");
    else sorts.push(/^\s*\{/.test(body) && /"p"\s*:/.test(body) && /"tick"\s*:/.test(body) ? "order" : sortOf(type ?? ""));
  }
  return sorts;
}
/** @param {string} type as "image/png;charset=…" */
function sortOf(type) {
  const all = type.split(";")[0].trim().toLowerCase(), family = all.split("/")[0];
  return ["image", "audio", "video"].includes(family) ? family : ["text/plain", "text/markdown"].includes(all) ? "text" : "file";
}
/** The sort of what it writes, the first that fits: a token's note, an order for one, what's inscribed first, any other note. @param {any} tx @returns {string | undefined} */
function writes({ vin, vout, status }) {
  const notes = vout.filter((/** @type {any} */ o) => o.scriptpubkey_type === "op_return");
  for (const { scriptpubkey } of notes) {
    const token = tokenOf(scriptpubkey, status.block_height);
    if (token) return token;
  }
  const sorts = vin.flatMap(inscribed);
  return sorts.includes("order") ? "order" : (sorts[0] ?? (notes.length ? "note" : undefined));
}
/** @param {any} v */
const annexOf = ({ prevout, witness = [] }) => prevout?.scriptpubkey_type === "v1_p2tr" && witness.length > 1 && witness.at(-1).startsWith("50");
/** What an input shows, less its annex. @param {any} v @returns {any[]} */
const shownBy = (v) => (annexOf(v) ? v.witness.slice(0, -1) : (v.witness ?? []));
/** The last byte of each of an input's signatures, which says what it covers. @param {any} v */
function covers(v) {
  const { prevout, witness = [], scriptsig = "" } = v, all = shownBy(v);
  // (Spent by a script, the last two are that script and its proof, which can be as long as a signature.)
  if (prevout?.scriptpubkey_type === "v1_p2tr") return (all.length > 1 ? all.slice(0, -2) : all).filter((/** @type {string} */ w) => w.length === 130).map((/** @type {string} */ w) => parseInt(w.slice(-2), 16));
  const pushed = codes(scriptsig).flatMap(([, push]) => (push ? [push.toHex()] : []));
  return [...witness, ...pushed].filter((s) => /^30/.test(s) && s.length === (parseInt(s.slice(2, 4), 16) + 3) * 2).map((s) => parseInt(s.slice(-2), 16));
}
/** Many who mix: no address twice, and at most half as many different amounts as coins in and out, each zero its own. @param {any[]} coins */
function mixes(coins) {
  const addresses = coins.filter((c) => !NO_ADDRESS.has(c.scriptpubkey_type)).map((c) => c.scriptpubkey);
  const amounts = coins.map((c) => c.value).filter(Boolean);
  return new Set(addresses).size === addresses.length && new Set(amounts).size + coins.length - amounts.length <= coins.length / 2;
}

/** What's true of a payment, by the server's own definitions. @param {any} tx @returns {Flags} */
function flagsOf(tx) {
  const coinbase = tx.vin[0].is_coinbase, spent = coinbase ? [] : tx.vin.map((/** @type {any} */ v) => v.prevout), takes = tx.vin.length, gives = tx.vout.length;
  const has_op_return = tx.vout.some((/** @type {any} */ o) => o.scriptpubkey_type === "op_return"), has_inscription = tx.vin.some((/** @type {any} */ v) => inscribed(v).length);
  const bytes = (coinbase ? [] : tx.vin.flatMap(covers)).filter((/** @type {number} */ b) => [1, 2, 3].includes(b & 0x7f));
  return {
    ...Object.fromEntries([...spent, ...tx.vout].flatMap((c) => (KINDS[c.scriptpubkey_type] ? [[KINDS[c.scriptpubkey_type], true]] : []))),
    has_op_return,
    has_inscription,
    has_annex: tx.vin.some(annexOf),
    has_dust_output: !coinbase && tx.vout.some(isDust),
    has_sighash_none: bytes.some((/** @type {number} */ b) => (b & 0x7f) === 2),
    has_sighash_single: bytes.some((/** @type {number} */ b) => (b & 0x7f) === 3),
    has_sighash_anyone_can_pay: bytes.some((/** @type {number} */ b) => b > 0x80),
    is_batch_payout: !coinbase && gives >= takes * 5,
    is_consolidation: takes >= gives * 5,
    is_coinjoin: takes >= 5 && gives >= 5 && takes < gives * 5 && gives < takes * 5 && !has_op_return && !has_inscription && mixes([...spent, ...tx.vout]),
    is_rbf_signaling: !coinbase && tx.vin.some((/** @type {any} */ v) => v.sequence < 0xfffffffe),
    // (SegWit wrapped in a script address shows by its signatures alone.)
    wraps_segwit: tx.vin.some((/** @type {any} */ v) => v.witness?.length && v.prevout?.scriptpubkey_type === "p2sh"),
  };
}
