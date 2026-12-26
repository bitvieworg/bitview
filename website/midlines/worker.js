// @ts-check
// The page's reading and measuring, off the main thread, in the order the eye waits on: the numbers stored with the
// page (shown at once; they name the lines), the price (the chart starts on it), the closest line by the numbers, what
// the coins it is made of cost, every candidate by week (the strings' chart), and last the price's candles. The numbers
// are of the registered days, which are past, so they're made once, at a release, when none is stored
// (scripts/home.mjs), from the lines the server's catalog names, never on a visit. Every ask is tried twice. The page
// fails only without the price or the numbers: anything else failing is a layer, left out and said, and read again when
// the page asks; "done" once each is in or said.

import { PRICE, SHOWN, EVE, TO, NAMED, HALVED, TWENTIETHS, weekOf, midLines, candidate, board, ranking } from "./study.js";
import { why, json, read, catalog, store, post, layer, listen, candles } from "../assets/lines/read.js";

/** The numbers stored with the page at its release: shown at once, and all a visit shows. @returns {Promise<import("./study.js").Board>} */
async function stored() {
  const b = await json(new URL("./ranking.json", import.meta.url), "ranking.json");
  if (b?.day !== TO || !Array.isArray(b?.rows) || !Array.isArray(b?.unranked)) throw new Error("it isn't the ranking of the registered days");
  return b;
}
const heard = listen();

async function main() {
  const known = stored().then((b) => (post({ type: "ranked", live: false, ...b }), b), (error) => (post({ type: "unstored", why: why(error) }), null));
  /** The lines: the stored numbers', ranked or not, else the catalog's. */
  const lined = known.then(async (b) => (b ? [...b.rows, ...b.unranked] : midLines(await catalog(NAMED))));
  // (Read beside the price but awaited after it: its failure is said once, where it's awaited.)
  lined.catch(() => {});
  // (The line that is the closest so far, asked for beside the price: found in the numbers first, it would come a round later. Used once: read again, it is asked for again.)
  /** @type {ReturnType<typeof read> | undefined} */ let early = read([HALVED], SHOWN); early.catch(() => {});
  const [price] = await read([PRICE], 0), n = price.start + price.data.length, last = n - 1;
  /** (As a day begins, the server can name it before it has its values: unread, then.) */
  const current = (/** @type {string} */ id, /** @type {Float64Array} */ values) => { if (!(values[last] > 0)) throw new Error(`${id}: no value for today yet`); };
  const { got, put, fill, draw } = store(n, SHOWN, (lines) => {
    current(lines[0].id, lines[0].line);
    post({ type: "lines", lines }, lines.map((l) => l.line.buffer));
  });
  const close = put(PRICE, price);
  current(PRICE, close);
  post({ type: "price", close: close.slice() });
  // (The numbers: stored, or with none stored every line read over the registered days.)
  const numbers = known.then(async (b) => {
    if (b) return b;
    if (last < TO) throw new Error("the server's data doesn't reach the registered days' end yet");
    const made = await lined;
    await fill(made.map((m) => m.id), EVE, TO + 1);
    const live = board(close, made, got);
    return post({ type: "ranked", live: true, ...live }), live;
  });
  const named = () => layer("named", numbers.then((b) => { const { id } = ranking(b.rows)[0].row; const ahead = id === HALVED ? early : undefined; early = undefined; return draw([id], ahead); }));
  // (Every candidate by week, the chart's crowd, each ask's lines sent as they land; read again, only those not sent.)
  const from = weekOf(SHOWN), weeks = weekOf(last) - from + 1, sent = new Set();
  const send = (/** @type {import("../assets/lines/read.js").Body[]} */ bodies, /** @type {string[]} */ some) => {
    some.forEach((id) => sent.add(id));
    const values = new Float32Array(bodies.length * weeks).fill(NaN);
    bodies.forEach((body, k) => values.set(body.data.map((v) => v ?? NaN), k * weeks + body.start - from));
    post({ type: "crowd", from, weeks, ids: some, values }, [values.buffer]);
  };
  const crowd = () => layer("crowd", lined.then((made) => read(made.filter(candidate).map((m) => m.id).filter((id) => !sent.has(id)), from, from + weeks, "week1", send)));
  // (The last two days', the last value kept: a server still at work on a block can hold the price's day before a line's.)
  const split = () => layer("shares", numbers.then((b) => (ranking(b.rows)[0].row.id === HALVED ? read(TWENTIETHS, last - 1, last + 1) : [])).then((bodies) => {
    const shares = bodies.map((body) => body.data.findLast((v) => v !== null));
    if (shares.includes(undefined)) throw new Error("some have no value yet");
    post({ type: "shares", shares });
  }));
  const candled = () => candles(n, SHOWN);
  heard.again((name) => void { named, shares: split, crowd, candles: candled }[/** @type {"named" | "shares" | "crowd" | "candles"} */ (name)]());
  const settled = Promise.all([named(), split(), crowd()]);
  await numbers, await settled;
  await candled();
  post({ type: "done" });
}
main().catch((error) => post({ type: "failed", why: why(error) }));
