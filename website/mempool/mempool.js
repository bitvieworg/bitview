// @ts-check
// The page: what is known of the queue, where yours stands in it, and what follows from a finger, a key, the browser's Back and a new block. The first screen scrolls away as
// plain page, and what lies below it is one look (form.js). Nothing here runs while one scrolls, but a block's run that one scrolls away from. New numbers wait until it stands still.
import { below } from "./below.js";
import { LEAST, LONG, among, hasRoom, offers, ordinary, placeOf, rateAt, typed, wait } from "./fees.js";
import * as form from "./form.js";
import { Front, STANDS } from "./front.js";
import { measurePrice, priceSaid, tellBlock, tellOutcome, tellPayment, tellPrice, tellSilent, write } from "./headline.js";
import { closeTo, onLevels, wayOut } from "./levels.js";
import { Queue } from "./queue.js";
import { ask, fateOf, follow, heard } from "./server.js";
import { closeSheet, copied, isOpen, onId, openSheet } from "./sheet.js";
import { clamp, measures } from "./way.js";
import { about, aboutShort, fee, money, number } from "./words.js";
/** @import { Look } from "./server.js" */

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id)), body = document.body, scene = /** @type {HTMLCanvasElement} */ ($("scene"));
const dark = matchMedia("(prefers-color-scheme: dark)"), calm = matchMedia("(prefers-reduced-motion: reduce)");

const queue = new Queue(), front = new Front(scene, queue, (k) => (k ? timeOf(k) : `arrives\nin ${timeOf(k).replace("about ", "about\n")}`));
/** The queue as last shown, and as heard since. @type {Look | null} */ let shown = null;
/** @type {Look | null} */ let next = null;
/** Seconds into a block's run, 0 when there is none: it's told what became of yours, then the price is back. */ let run = 0;
const TOLD = 2, OVER = 5, DAY = 86400;
/** A block went while one was further down: it was said, not run. */ let went = false;
/** When the server last answered, in ms, once it's been silent for a minute. @type {number | null} */ let silentSince = null;
/** Whether the page is being scrolled. */ let moving = false;
let offer = /** @type {ReturnType<typeof offers>} */ ({ now: 0, later: null });

/** Yours: a price one tries, or a payment already sent. `place`: vB ahead of it. `put`: where it was let go, among those that pay the same. `goes`: this block takes it.
 * @type {{ rate: number, place: number, chosen: boolean, put: number | null, held: boolean, goes: boolean, sent: Sent | null }} */
const you = { rate: 0, place: 0, chosen: false, put: null, held: false, goes: false, sent: null };
/** A payment already sent. `id`: its own, or the address it's looked for by. `state`: what the server says of it; "last" is an address nobody pays right now, `last` its newest payment, and
 * `paid` how many it had when they were last read. `replaced`: this one took the place of the one asked for. `seen`: the server has known it. `amounts`: what each address gets, once
 * heard. `asking`: a question about it is on its way.
 * @typedef {{ id: string, state: "looking" | "waiting" | "arrived" | "last" | "gone" | "unknown" | "silent", last?: { time: number, sats: number }, paid?: string,
 *   replaced: boolean, seen: boolean, amounts: number[] | null, asking: boolean }} Sent */
/** A payment that isn't waiting stands nowhere in the queue. */
const stands = () => !you.sent || you.sent.state === "waiting";
const cost = (/** @type {number} */ rate) => fee(typed(rate) * ordinary());

// Times. Every one on this page comes from here, reckoned once for each look: the last day is played back for it.

/** @type {Map<string, any>} */ const waits = new Map();
/** @template T @param {string} key @param {() => T} reckon @returns {T} */
function once(key, reckon) {
  if (!waits.has(key)) waits.set(key, reckon());
  return waits.get(key);
}
/** The block a place goes with, 1 for the next one. @param {number} place */
function turnOf(place) {
  const k = Math.min(queue.lists.length - (queue.rest ? 0 : 1), queue.groupAt(place));
  return k + 1 + (k === queue.lists.length ? Math.floor((place - queue.starts[k]) / 1e6) : 0);
}
/** Seconds a rate usually takes from a place. @param {number} rate @param {number} place */
function takes(rate, place) {
  const turn = turnOf(place);
  return once(`${rate} ${turn}`, () => wait(rate, turn).usually);
}
const yourTime = () => takes(typed(you.rate), you.place);
/** By its first payments, when a group goes. @param {number} k */
const groupTakes = (k) => { const first = queue.starts[k] + 1; return takes(rateAt(first), first); };
/** Yours takes twice as long as the group it stands in, or more: it will most likely be overtaken, and that group goes without it. */
const overtaken = () => yourTime() >= 2 * groupTakes(queue.groupAt(you.place));
/** What a group says of its time. The one yours goes with says yours, a few minutes more than its first ones take, as yesterday somebody now and then overtook such a fee; so does the
 * one where the other offer stands, or its time would change with the press. @param {number} k */
function timeOf(k) {
  const own = groupTakes(k), other = otherOffer(), goesWith = (/** @type {number} */ seconds) => aboutShort(seconds < 2 * own ? Math.max(seconds, own) : own);
  if (stands() && k === queue.groupAt(you.place)) return goesWith(yourTime());
  return other && k === queue.groupAt(other.place) ? goesWith(other.takes) : aboutShort(own);
}
/** A payment already sent, in seconds: as sure as can be said without giving a time far off, 90 of 100 down to 75; and half of those like it. */
function outlook() {
  const { rate } = you, turn = turnOf(you.place);
  return once(`sent ${rate} ${turn}`, () => {
    const { usually, within } = wait(rate, turn), near = Math.max(4 * usually, 7200);
    return { sure: [0.9, 0.85, 0.8].map(within).find((seconds) => seconds <= near) ?? within(0.75), half: within(0.5) };
  });
}
/** What yours says of its own, when it isn't its group's: so that nobody reads the group's as theirs. */
function ownTime() {
  const own = aboutShort(yourTime());
  if (you.sent && outlook().sure > LONG) return outlook().half < DAY ? "maybe today" : "not today";
  return overtaken() && own !== timeOf(queue.groupAt(you.place)) ? own : "";
}

// What lies below

const toTop = () => scrollTo({ top: 0, behavior: calm.matches ? "auto" : "smooth" });
const deep = below(form, { up: toTop });
/** What was last made: what it said of yours, how many groups were read, and when. */
const made = { yours: "", groups: 0, at: -Infinity };
let due = false, soon = 0;
const yours = () => `${cost(you.rate)} ${aboutShort(yourTime())}`;
const groupsRead = (/** @type {Look} */ look) => look.lists.filter((list) => list.length).length;
/** Makes it anew a moment later, so that many changes make it once; not while something moves or somebody reads it. Groups that weren't there yet come in at once: their places are empty. */
function remake() {
  due = true;
  clearTimeout(soon);
  soon = setTimeout(async () => {
    if (!shown || !size || wayOut()) return;
    const now = { yours: yours(), groups: groupsRead(shown), at: performance.now() }, stops = () => !!wayOut() || (now.groups <= made.groups && (moving || you.held || !!run));
    if (stops() || (now.groups <= made.groups && deep.reading)) return;
    const price = cost(you.rate), who = you.sent ? "Yours" : "You";
    const isDone = await deep.show({
      lists: queue.lists,
      starts: queue.starts,
      rest: queue.rest,
      times: queue.lists.map((_, k) => timeOf(k)),
      you: stands() ? { place: you.place, says: `${who}, ${price}`, time: ownTime(), name: you.sent ? who : `${who}, at ${price}` } : null,
    }, stops);
    if (!isDone) return; // (begun again once what stopped it is over)
    due = false;
    Object.assign(made, now);
  }, 150);
}
addEventListener("scroll", () => { moving = true; });
addEventListener("scrollend", () => { moving = false; if (due) remake(); redraw(); });

// New numbers

/** Where yours stands now: where it was put, a sent one where it is, any other among those that pay the same. */
function place() {
  if (you.put !== null) return clamp(you.put, ...among(you.rate));
  return (you.sent && queue.find(you.sent.id)?.place) ?? placeOf(you.rate);
}
/** @param {Look} look @param {boolean} ran a block has just taken the first group */
function show(look, ran) {
  shown = look;
  waits.clear();
  const { sent } = you, stood = sent?.state === "waiting" && queue.find(sent.id);
  queue.look(look, ran);
  front.look(ran);
  offer = offers();
  if (!you.chosen && !you.sent) you.rate = offer.now;
  if (!you.held) you.place = place();
  // A payment that stands in the queue is there. Any other, asked for in vain, or no longer or not yet among those read here: what became of it? One that just left is told no time meanwhile.
  if (sent && !you.goes && sent.state !== "arrived" && !(sent.state === "waiting" && queue.find(sent.id))) {
    if (stood) sent.state = "looking";
    lookFor(sent);
  }
  // News comes every four seconds and changes little: what lies below follows a block, new groups, your price and your time at once, the rest every half minute.
  if (ran || deep.reading || groupsRead(look) > made.groups || yours() !== made.yours || performance.now() - made.at > 30_000) remake();
}

// Drawing

let size = "";
function lay() {
  // The first screen's own height, 100svh: Safari's bars come and go while one scrolls, and it keeps the height it has with them.
  const w = innerWidth, h = $("front").offsetHeight;
  if (size === `${w}x${h}` || w < 200) return; // (a window can be 1 px wide as it opens: nothing is drawn before it has a size)
  size = `${w}x${h}`;
  const all = measures(w, h), right = all.edge + all.thick, style = document.documentElement.style;
  front.fit(all);
  style.setProperty("--unit", `${all.unit}px`);
  for (const [name, px] of Object.entries({ edge: all.edge, beside: right + 14 * all.unit, top: all.top, foot: all.foot })) style.setProperty(`--${name}`, `${px}px`);
  measurePrice();
  if (shown) { deep.lay(); if (due) remake(); redraw(); }
}
let frame = 0, last = 0;
function redraw() { frame ||= requestAnimationFrame(tick); }
/** @param {number} now */
function tick(now) {
  frame = 0;
  if (!size) return;
  if (moving && !run && !(next && groupsRead(next) > made.groups)) { last = 0; return; }
  const dt = Math.min(0.05, last ? (now - last) / 1000 : 0.016);
  last = now;
  let busy = step(dt);
  if (shown) {
    // Once yours has left, the orange one is your next payment: it comes back with the price.
    const grow = !stands() ? 0 : you.goes && run >= STANDS ? clamp((run - OVER + 0.5) / 0.4) : 1;
    front.put(grow || run < STANDS ? { to: you.place, grow, price: you.sent ? "Yours" : cost(you.rate), time: run ? "" : ownTime() } : null);
    const second = otherOffer();
    front.other = second && { to: second.place, price: cost(second.rate), time: aboutShort(second.takes) === timeOf(queue.groupAt(second.place)) ? "" : aboutShort(second.takes).replace("about ", "") };
    busy = front.draw({ moment: run < STANDS ? run : 0, goes: you.goes, held: you.held, dt, still: calm.matches || scrollY >= front.is.h, dark: dark.matches }) || busy;
    const [x, y] = front.point(front.spot);
    handle.style.translate = `${x}px ${y}px`;
    handle.hidden = !stands() || !!run;
    say();
  }
  if (busy) redraw();
  else last = 0;
}
/** A block's run goes on, or new numbers come in. @param {number} dt @returns {boolean} whether it goes on */
function step(dt) {
  if (!run) {
    if (next && !you.held) { show(next, went); next = null; went = false; }
    return false;
  }
  if (next && run + dt >= STANDS) {
    const ran = run < STANDS;
    if (ran) you.put = null;
    show(next, ran);
    next = null;
    if (ran && deep.reading) deep.gone();
  }
  run += dt;
  if (run > OVER) {
    if (you.sent && you.goes) you.sent.state = "arrived";
    endRun();
    remake();
  }
  return true;
}
/** @param {Set<string> | null} ids what went into the block, null when there were several */
function block(ids) {
  const lowest = queue.lists[0].reduce((least, p) => (ids?.has(p.id) ? Math.min(least, p.fee / p.v) : least), Infinity);
  you.goes = !!ids && (you.sent ? ids.has(you.sent.id) : you.place < queue.first && you.rate >= lowest);
  you.held = false;
  // Further down it's said, not run; and so it is when several went while the page was left alone.
  if (!ids || scrollY > 4) {
    if (you.sent && you.goes) you.sent.state = "arrived";
    went = true;
    you.goes = false;
    if (ids || deep.reading) deep.gone();
    return;
  }
  if (you.sent && you.goes) you.sent.state = "waiting";
  run = 0.001;
  body.classList.add("run");
}
/** A run is over, or cut short because one now looks at something else: what the block did with yours was said of the one before. */
function endRun() {
  if (run && run < STANDS) went = true; // (the queue it left behind comes in with the next frame)
  run = 0;
  you.goes = false;
  body.classList.remove("run");
}

// Words

/** Seconds since the last block. */
const sinceBlock = () => { const block = heard.day?.at(-1); return block ? Date.now() / 1000 - block.timestamp : 0; };
function say() {
  const waited = !silentSince && !run && !you.sent && !isOpen() && !deep.reading && sinceBlock() > 1500, here = $("here");
  here.classList.toggle("late", waited);
  write(here, waited ? `Last block ${Math.round(sinceBlock() / 60)} min ago` : (here.dataset.at ?? ""));
  if (run) {
    // ("Not yet" is said of one that stands in the queue the block left behind. What became of any other is being asked, and said when the run is over.)
    const plain = !you.sent || you.goes || (!you.sent.replaced && !!queue.find(you.sent.id));
    return run > TOLD && plain ? tellOutcome(you.goes, you.sent ? "" : cost(you.rate), !!you.sent?.replaced) : tellBlock();
  }
  if (you.sent) return saySent(you.sent);
  const rate = typed(you.rate), quiet = hasRoom(), other = $("other");
  write($("rate"), String(rate));
  tellPrice(rate, yourTime(), quiet, silentSince);
  handle.ariaValueNow = String(rate);
  handle.ariaValueText = priceSaid();
  const second = otherOffer();
  other.hidden = !second;
  if (!second) return;
  write(other, `${second.why} ${cost(second.rate)}, ${about(second.takes)}`);
  other.onclick = () => choose(second.rate);
}
/** The other of the two offers, when it isn't what is said already: a button under the price, and a mark on the line where it stands.
 * @returns {null | { why: string, rate: number, place: number, takes: number }} */
function otherOffer() {
  const rate = typed(you.rate), { now, later } = offer;
  if (you.sent || hasRoom()) return null;
  const waits = !!later && rate > later * 1.04, other = waits ? later : later || rate < now * 0.96 ? now : 0;
  if (!other) return null;
  const place = placeOf(other);
  return { why: waits ? "I can wait." : "I’m in a hurry.", rate: other, place, takes: takes(other, place) };
}
/** @param {Sent} sent */
function saySent({ state, replaced, last }) {
  if (state === "arrived") return tellPayment.arrived(replaced);
  if (silentSince || state === "silent") return tellPayment.silent(silentSince);
  if (state === "last") return tellPayment.last(/** @type {NonNullable<Sent["last"]>} */ (last));
  if (state !== "waiting") return tellPayment[state]();
  const { sure, half } = outlook();
  if (replaced) tellPayment.replaced(sure > LONG ? null : sure);
  else if (sure > LONG) tellPayment.late(you.place < queue.first, half < DAY);
  else tellPayment.soon(sure);
}

// The hand. The first screen begins where the page does, so a place on the page is a place on it.

const handle = $("you"), free = () => !!shown && !you.sent && !run;
/** @param {number} rate */
function choose(rate) {
  Object.assign(you, { rate, chosen: true, put: null });
  you.place = place();
  remake();
  redraw();
}
/** @param {number} x @param {number} y */
function drop(x, y) {
  you.put = you.place = clamp(front.back(front.nearest(x, y)), 0, Math.max(1, queue.end - 1));
  you.rate = Math.max(LEAST, rateAt(you.put));
  you.chosen = true;
  redraw();
}
// Safari on the iPhone keeps the first press after a drag to itself (the moves arrive, the click doesn't) unless the page listens for touches.
addEventListener("touchstart", () => {}, { passive: true });
let off = [0, 0];
handle.addEventListener("pointerdown", ({ pointerId, pageX, pageY }) => {
  if (!free()) return;
  handle.setPointerCapture(pointerId);
  you.held = true;
  const [x, y] = front.point(front.spot);
  off = [x - pageX, y - pageY];
});
handle.addEventListener("pointermove", ({ pageX, pageY }) => { if (you.held) drop(pageX + off[0], pageY + off[1]); });
for (const end of ["pointerup", "pointercancel"]) handle.addEventListener(end, () => {
  if (!you.held) return;
  you.held = false;
  you.place = place();
  remake();
  redraw();
});
handle.addEventListener("keydown", (event) => {
  const by = { ArrowUp: 1.12, ArrowRight: 1.12, ArrowDown: 1 / 1.12, ArrowLeft: 1 / 1.12 }[event.key];
  if (!by || !free()) return;
  event.preventDefault();
  choose(Math.max(LEAST, you.rate * by));
});
scene.addEventListener("click", ({ pageX, pageY }) => {
  if (!free()) return;
  const second = otherOffer(), mid = front.other?.mid, [x, y] = mid === undefined ? [Infinity, 0] : front.point(mid);
  if (second && Math.hypot(pageX - x, pageY - y) < 26) return choose(second.rate);
  drop(pageX, pageY);
  remake();
});
$("copy").onclick = async () => {
  const label = $("copy").children[0];
  // (Not there on a plain-http page that isn't localhost, as a Bitview of one's own.)
  const done = await navigator.clipboard?.writeText($("rate").textContent).then(() => true, () => false);
  label.textContent = done ? "Copied" : "Can’t copy: type it in";
  setTimeout(() => { label.textContent = "Copy for your wallet"; }, 1600);
};

// A payment already sent. The sheet and what it found are each one step of the browser's Back, as is each level opened below.

/** The way out stands beside the logo while anything is open. */
function wayBack() {
  const asked = !!you.sent || isOpen();
  body.classList.toggle("asked", asked);
  body.classList.toggle("sent", !!you.sent);
  write($("back"), `‹ ${wayOut() ?? (asked ? "What it costs now" : "Price")}`);
  redraw();
}
onLevels(wayBack);
const isAway = () => !!wayOut() || !!you.sent || isOpen();
/** The copied id last answered without the sheet: pressed again with the same one, one wants another. */
let answered = "";
$("sent").onclick = async () => {
  const id = await copied();
  if (isAway()) return;
  history.pushState("asked", "");
  if (id && id !== answered) return find((answered = id));
  openSheet();
  wayBack();
};
$("dim").onclick = () => history.back();
$("back").onclick = () => (isAway() ? history.back() : toTop());
addEventListener("keydown", ({ key }) => { if (key === "Escape" && isAway()) history.back(); });
addEventListener("popstate", ({ state }) => {
  if (closeTo(state)) { if (due) remake(); return; }
  if (isOpen()) closeSheet();
  else if (you.sent) {
    endRun();
    Object.assign(you, { sent: null, chosen: false, put: null, rate: offer.now });
    you.place = place();
    remake();
  }
  wayBack();
});
onId((id) => {
  closeSheet(); // (its step of Back is now the payment's)
  find(id);
});
/** @param {string} id a payment's, or an address */
function find(id) {
  endRun();
  you.sent = { id, state: "looking", replaced: false, seen: false, amounts: null, asking: false };
  sentChanged(you.sent);
  lookFor(you.sent);
}
/** What an address says of itself: its newest payment, waiting ones first. One that waits is followed by its own id from then on. One that arrived before may be any, so the address goes
 * on being asked: how many have paid it, and its payments (up to 1 MB) only when that has changed. @param {Sent} sent @returns {Promise<Partial<Sent>>} */
async function newestTo({ id: address, paid, last }) {
  const known = await ask(`/api/address/${address}`);
  if (!known) return { state: "unknown" };
  const now = `${known.chainStats.fundedTxoCount} ${known.mempoolStats.fundedTxoCount}`;
  if (now === paid) return { state: last ? "last" : "unknown" };
  // (What it spends itself is no payment to it: part of that may only come back.)
  const to = (/** @type {any} */ tx) =>
    tx.vin.some((/** @type {any} */ spent) => spent.prevout?.scriptpubkeyAddress === address) ? 0 : tx.vout.reduce((/** @type {number} */ sum, /** @type {any} */ out) => sum + (out.scriptpubkeyAddress === address ? out.value : 0), 0);
  const tx = (await ask(`/api/address/${address}/txs`))?.find(to);
  if (!tx) return { state: "unknown", paid: now };
  return tx.status.confirmed ? { state: "last", paid: now, last: { time: tx.status.blockTime, sats: to(tx) } } : { id: tx.txid };
}
/** Asks what became of it. @param {Sent} sent */
async function lookFor(sent) {
  if (sent.asking) return;
  sent.asking = true;
  let rate = you.rate, news = /** @type {Partial<Sent>} */ ({ state: "silent" });
  try {
    const { id = sent.id, ...said } = sent.id.length === 64 ? {} : await newestTo(sent);
    if (said.state) news = said;
    else {
      const [fate, own] = await Promise.all([fateOf(id, sent.seen), sent.amounts ? null : ask(`/api/tx/${id}`)]), tx = fate.id === id ? own : await ask(`/api/tx/${fate.id}`);
      const amounts = tx ? tx.vout.map((/** @type {{ value: number }} */ out) => out.value).filter(Boolean) : fate.id === sent.id ? sent.amounts : null;
      news = { id: fate.id, state: fate.state, replaced: sent.replaced || fate.id !== id, seen: fate.state !== "unknown", amounts };
      rate = fate.rate ?? rate;
    }
  } catch (error) {
    console.warn(error);
  }
  sent.asking = false;
  if (you.sent !== sent || you.goes || sent.state === "arrived") return; // (one looks at another, or a block has just said it)
  const known = () => `${sent.id} ${sent.state} ${sent.last?.time} ${you.rate}`, before = known();
  Object.assign(sent, news);
  you.rate = rate;
  if (known() !== before) sentChanged(sent);
}
/** Says and shows what is now known of it. @param {Sent} sent */
function sentChanged({ id, amounts }) {
  Object.assign(you, { chosen: false, put: null });
  you.place = place();
  remake();
  wayBack();
  const name = `${id.slice(0, 5)}…${id.slice(-5)}${amounts?.length ? ". Show the amount" : ""}`, which = $("which");
  if (which.dataset.name !== name) write(which, (which.dataset.name = name)); // (who reads the amount goes on reading it)
  which.onclick = () => write(which, which.textContent === name && amounts?.length ? amountSaid(id, amounts) : name);
}
/** @param {string} id @param {number[]} amounts */
function amountSaid(id, amounts) {
  const all = amounts.reduce((a, b) => a + b, 0), known = queue.find(id)?.payment;
  if (known && !known.change) return known.self ? "All of it goes back to an address it came from." : `${money(known.value)} sent, at most.`;
  if (amounts.length === 1) return `${money(all)}.`;
  if (amounts.length === 2) return `${amounts.map(money).join(" and ")}. One may go back to the sender.`;
  return `${money(all)} to ${number(amounts.length)} addresses, change included.`;
}

history.replaceState(null, ""); // (after a reload nothing is open)
lay();
addEventListener("resize", lay);
dark.onchange = redraw;
follow({
  look(look, ids) {
    next = look;
    silentSince = null;
    if (!shown) {
      show(look, false);
      next = null;
      body.classList.remove("silent");
      document.documentElement.removeAttribute("data-drawing");
    } else if (ids !== undefined) block(ids);
    redraw();
  },
  silent(since) {
    if (!shown) { body.classList.add("silent"); return tellSilent(); }
    if (since && Date.now() - since > 60_000) silentSince = since;
    redraw();
  },
});
