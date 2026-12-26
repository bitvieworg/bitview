// @ts-check
// The first screen: the clock, its words, and the clock alone on the whole screen.
import { dial } from "./dial.js";
import { below, fan } from "./below.js";
import * as waits from "./waits.js";
import { clock as hours, dated, local } from "/modules/bitview-charts/dates.js";
import { watchTip } from "/modules/live/index.js";
import { announce, minutes } from "./draw.js";
import { find } from "./pay.js";
import * as sounds from "./sound.js";

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
const clock = dial($("dial"), { now: waits.now });
const POSED = 19.5; // the wait its share card and Home's pictures show, in rays (scripts/home.mjs marks both)
const posed = ["card", "picture"].some((mark) => mark in document.documentElement.dataset);
const LOOK = 10_000, AWAY = 60_000, SAID = 9_000, CHECK = 10; // how often it asks for what changes without a block, after how long away it no longer goes by the last block it knew; how long it speaks of a block that came; minutes of waiting after which it asks whether the server itself is behind
const at = (/** @type {number} */ ms) => hours(local(ms));

let renew = () => {}; // the parts below, after each reading once the year is in
let arrived = { minutes: 0, until: 0 }; // the wait that a block just ended, and how long the page speaks of it
/** @type {AudioContext | undefined} */ let sound;
let bell = false, due = false, set = 0, payment = "", stopped = ""; // whether it rings when the block comes; whether that has come and only the sound is missing; when it was set, ms; the ID of the payment it waits for, "" for any block; why it went off by itself
let still = 0, stood = -1; // for how many seconds the sound's own time has stood still, and where
/** @type {{ since?: number } | undefined} */ let unsure; // Bitview itself may not know of the last block
let opened = true; try { opened = !!sessionStorage.getItem("opened"); sessionStorage.setItem("opened", "1"); } catch {} // (a browser may refuse to keep anything: then it doesn’t play its opening)
let known = false, answered = Date.now(), gone = false, failed = false, away = false, checked = 0; // `away`: nobody has seen the page since it last asked

/** How often a wait gets this long: at least once, for one that did. @param {number} waited */
function often(waited) {
  const n = waits.reached(waited) || 1, times = (/** @type {number} */ k) => (k === 1 ? "once" : k === 2 ? "twice" : `${k} times`);
  for (const [name, many] of /** @type {[string, number][]} */ ([["day", 365], ["week", 52], ["month", 12]])) if (n >= many * 0.75) { const k = Math.round(n / many); return k > 1 ? `come ${times(k)} a ${name}` : `come about once a ${name}`; }
  return `came ${times(n)} in the past year`;
}
const STOPPED = "The bell is off: this device stopped its sound. You can set it again.", UNKNOWN = "The bell is off: Bitview’s Bitcoin node no longer knows your payment. A newer version may have taken its place.";
const TEN = "10 more minutes", ANY = "It could also come any second now.", LONG = 20; // minutes after which people ask whether something is wrong
/** The year that last had a wait so long. */ const year = (/** @type {number} */ waited) => waits.lastAs(waited).year;
const RARE = 9; // so few in a year aren't an everyday wait any more
/** That the block is here, as its sentence begins. */ const after = () => { const text = `${minutes(arrived.minutes)} after the last one, a Bitcoin block`; return text[0].toUpperCase() + text.slice(1); };
/** The first screen's words: small, big, and what follows. The wait decides which comes first: the joke, or for whoever has waited long, whether something is wrong. That nothing is, is said only while Bitview itself hears of new blocks. @returns {[string, string, string]} */
function words() {
  const w = Math.floor(clock.waited()), always = /** @type {const} */ (["However long you’ve waited for a Bitcoin block, it’s", TEN]), average = "However long it’s been, the next block takes 10 more minutes on average.";
  if (Date.now() < arrived.until) return [after(), "is here", `${arrived.minutes >= LONG ? "It wasn’t stuck. " : ""}${arrived.minutes > 45 && waits.count() ? `Waits this long ${often(arrived.minutes)}.` : "The next one is 10 minutes away, on average."}`];
  if (gone) return [...always, `on average. ${failed ? `No connection since ${at(answered)}, so a block may have come${bell ? ", and it can’t ring" : ""}.` : "Looking for the latest block."}`];
  if (!known) return [...always, `on average. ${Date.now() - answered > LOOK ? "The last block can’t be read yet. Trying again." : ANY}`];
  if (unsure) return [`Bitview’s last block is ${minutes(w)} old. Is there a newer one?`, "Bitview can’t tell", `${unsure.since ? `It has heard nothing from its Bitcoin node since ${at(unsure.since)}` : "It is still catching up"}${bell ? ", so the bell may come late" : ", so this timer may be wrong"}.`];
  const rings = bell ? `It rings once when ${payment ? "your payment is in a block" : "it comes"}, if this page stays open and the sound on.` : stopped;
  if (w < LONG || !waits.count()) return [...always, `on average. ${rings || ANY}`]; // (whether a long one is rare, only the year tells: until it's in, what stands there from the start is true too)
  const n = waits.reached(w), lead = `${minutes(w)} without a Bitcoin block?`;
  if (clock.waited() > waits.record()) return [lead, "Is it stuck?", rings || `Bitcoin hasn’t been without a block for this long since ${year(clock.waited())}.`];
  return [lead, n >= RARE ? "It isn’t stuck" : "That’s rare", rings || (n ? `Waits this long ${often(w)}. ${average}` : `It’s the longest wait since ${dated(waits.lastAs(clock.waited()).at, true)}. ${average}`)];
}
/** What the lines below stand for. */
function key() {
  const waited = clock.waited(), w = Math.floor(waited), n = waits.reached(w), side = "They stand side by side, each at the minute it ended.";
  if (!w) return `Each line is an earlier wait for a block, from the past year. ${side}`;
  if (n >= 100) return `Each line is an earlier wait for a block, from the past year, that got as far as this one, ${minutes(w)}, and then went on. ${side}`;
  const older = waits.older().filter((/** @type {number} */ long) => long > waited), few = `${n > 1 ? `Only ${n} waits` : n ? "Only one wait" : "No wait"} of the past year lasted ${minutes(w)}.`;
  if (!older.length) return `${few} ${n ? side : `None since ${year(waited)} has been longer than this one, so no line is left.`}`;
  return `${few} ${older.length > 1 ? `${older.length} lines are longer waits from earlier years, each the longest of its year` : `One line is from ${year(older[0])}, the longest wait of that year`}. ${side}`;
}
/** @type {Map<string, string>} */ const said = new Map();
function put(/** @type {string} */ id, /** @type {string} */ words) { if (said.get(id) !== words) { said.set(id, words); $(id).innerHTML = words; } }
function say() {
  clock.doubt(!!unsure); const [lead, big, so] = words(); put("lead", lead); put("big", big); put("so", so);
  put("ring", bell ? "Don’t ring" : Date.now() < arrived.until ? "Ring next time" : "Ring when it comes"); $("ring").hidden = !sounds.audible || (!bell && (!known || gone || !!unsure)); // (no promise that can't be kept)
  if (waits.count() && !gone && said.get("key") !== key()) { put("key", key()); fan(waits.ahead(clock.waited())); }
  clock.name(known && !gone && !unsure ? `A timer, a ray of light for each minute. The last block came ${minutes(Math.floor(clock.waited()))} ago, and the next takes about 10 more, as always.` : "A timer. About 10 more minutes, as always.");
}


/** The block is here while somebody watches: said for a while. */
function come(/** @type {number} */ waited) { arrived = { minutes: waited, until: Date.now() + SAID }; announce(`${after()} is here.`); }
/** One soft stroke of a small bell. */
function ring() {
  if (!sound) return;
  const t = sound.currentTime;
  for (const [part, loud, long] of [[1, 0.1, 2.8], [2.76, 0.03, 1.2], [5.4, 0.008, 0.5], [0.5, 0.05, 3.4]]) {
    const tone = sound.createOscillator(), force = sound.createGain(); tone.frequency.value = 587 * part;
    force.gain.setValueAtTime(0, t); force.gain.linearRampToValueAtTime(loud, t + 0.012); force.gain.exponentialRampToValueAtTime(0.0001, t + long);
    tone.connect(force).connect(sound.destination); tone.start(t); tone.stop(t + long);
  }
}
// How much older than the bell's setting a block may be that it still rings for, ms: a server that catches up hands out blocks of hours ago, and a maker's clock was seen more than ten minutes late once in the past year. After how many seconds of silence the bell is called off.
const SLACK = 600_000, DEAF = 5;
/** Whether it rings, and for which payment, "" for any block: then the screen stays awake. Its first stroke is for whoever presses, and as quiet as the phone: only the ring itself is heard on one switched to silent. @param {boolean} value */
function arm(value, id = "") {
  if (value) { sound = sounds.start(false); set = waits.now(); still = 0; stood = -1; ring(); } else { const old = sound; sound = undefined; if (old) setTimeout(sounds.end, 4000, old); if (!on) lock?.release(); } // (the last stroke dies away first)
  bell = value; payment = id; due = false; stopped = ""; awake(); say(); document.dispatchEvent(new Event("bell"));
}
/** Rings for the block that has come, as soon as the sound runs. */
function toll() { if (bell && due && sound && !still) { sounds.hear(sound); ring(); arm(false); } }
function off(/** @type {string} */ why) { arm(false); stopped = why; announce(why); say(); }
/** Each second: does the sound still run? A phone stops it when its screen is locked, for a call or for another app, and its time stands still. Then it's asked to go on; if it doesn't while somebody watches, the bell can't ring, and that's said. */
function tend() {
  if (!bell || !sound) return;
  still = sound.currentTime !== stood ? 0 : document.hidden ? 1 : still + 1; stood = sound.currentTime;
  if (still) sound.resume().catch(console.warn);
  if (still > DEAF) off(STOPPED); else toll();
}
/** After the page was away the sound has to show again that it runs. */
function doubt() { if (!sound) return; still = 1; stood = sound.currentTime; sound.resume().catch(console.warn); }
$("ring").addEventListener("click", () => arm(!bell));
/** Is the payment the bell waits for in a block by now? */
async function land(/** @type {string} */ id) {
  const { at, rate } = await find(id); if (!bell || payment !== id) return; // (the bell may have been set anew meanwhile)
  if (at) { due = true; toll(); announce("Your payment is in a block."); } else if (rate === undefined) off(UNKNOWN);
}
/** Where the wait is counted from. (Its pictures always show the same wait: a picture is no timer.) */
const from = () => (posed ? clock.time() - POSED * 60_000 : waits.last());
/** Reads a new block. One that comes while the page is watched counts from now, any other, like the old ones of a server that catches up, from the minute its maker wrote on it. The bell rings for a new block alone, never for an answer that comes back. @param {string} [hash] @returns whether that one is among those read */
async function look(hash) {
  const live = known && !gone && !away && !document.hidden && Date.now() - answered < 2.5 * LOOK, first = !known;
  if (await waits.look()) {
    known = true; gone = false; answered = Date.now();
    const seen = live && waits.now() - waits.last() < 3 * SLACK, waited = clock.block(seen ? clock.time() : from(), seen ? "seen" : first && !opened ? "opening" : undefined);
    if (seen) come(waited);
    stopped = ""; due ||= bell && !payment && waits.last() > set - SLACK; toll();
    document.body.classList.add("known");
    checked = 0; check();
  }
  return !hash || waits.holds(hash);
}
/** After each look at the newest block. @param {boolean} ok this page has it; else it hasn't for a while */
function looked(ok) {
  failed = !ok;
  if (ok) { if (gone) { gone = false; clock.block(from()); say(); } answered = Date.now(); away = false; check(); }
  else { lapse(); if (!known) lost(); say(); }
}
let checking = false;
/** What changes without a block: the day, whether Bitview itself lags, and the payment that the bell waits for; and the past year, until it's in. */
async function check() {
  if (checking || Math.abs(Date.now() - checked) < LOOK) return; checking = true; checked = Date.now();
  try {
    if (!waits.count()) recall();
    renew(); unsure = posed || clock.waited() < CHECK ? undefined : await waits.behind().catch(() => ({})); say(); // (a picture never says that Bitview lags: it outlives that)
    if (bell && payment && !due) await land(payment).catch(console.warn);
  } finally { checking = false; }
}
let recalling = false;
/** Reads the past year, for the parts below, while the timer runs already; after a failure again with the next check. */
async function recall() {
  if (recalling) return; recalling = true;
  try { await waits.year(); } catch (error) { console.warn(error); return lost(); } finally { recalling = false; }
  document.body.classList.remove("lost"); renew = fill(); say(); requestAnimationFrame(built);
}
/** The parts below can't tell anything yet, and say so. */
function lost() { document.body.classList.add("lost"); built(); }
const built = () => document.documentElement.removeAttribute("data-drawing");
/** So long without an answer, a sleep included, that nothing is known of the last block any more. */
function lapse(long = 0) { if (known && !gone && Date.now() - answered > long) { gone = true; clock.dark(); } }
setInterval(() => { lapse(AWAY); tend(); if (!document.hidden) { say(); wall(); } }, 1000);
document.addEventListener("visibilitychange", () => { away = true; checked = 0; doubt(); lapse(AWAY); say(); awake(); });

// ---- the clock alone, left on: the whole screen, kept awake, dim at night

const HUSH = 6_000, LIT = 30_000; // after a touch: how long its two words stay, and how long the night lets it be bright
/** @type {WakeLockSentinel | undefined} */ let lock;
let on = false, touched = 0;
async function awake() {
  if (!(on || bell) || document.hidden || (lock && !lock.released)) return;
  try { lock = await navigator.wakeLock.request("screen"); if (on) $("note").textContent = ["The screen stays awake.", whole()].join(" "); } catch (error) { console.warn(error); if (on) $("note").textContent = "This device may let its screen sleep. Check its battery saver."; }
}
function wall() {
  if (!on) return;
  const hour = new Date().getHours(), since = Date.now() - touched, step = Math.floor(Date.now() / 60_000), walk = (/** @type {number} */ span) => Math.abs((step % (2 * span)) - span) - span / 2;
  document.body.classList.toggle("hush", since > HUSH);
  clock.night(document.body.classList.toggle("night", (hour >= 22 || hour < 7) && since > LIT));
  $("dial").style.translate = `${walk(12)}px ${walk(10)}px`; // (a few pixels, one a minute, so that no part of the screen always shows the same)
}
/** How to be rid of the browser's bars where a page can't do it itself: an iPhone. */
const whole = () => (document.documentElement.requestFullscreen || matchMedia("(display-mode: standalone), (display-mode: fullscreen)").matches ? "" : "To lose the bars, add it to your Home Screen.");
const TITLE = document.title, NAME = /** @type {HTMLMetaElement} */ (document.querySelector("[name=apple-mobile-web-app-title]")), CALLED = NAME.content;
function leave(/** @type {boolean} */ value) {
  if (on === value) return;
  on = value; touched = Date.now();
  document.body.classList.toggle("alone", on); clock.hands(on);
  document.title = on ? "Clock · Bitview" : TITLE; NAME.content = on ? "Clock" : CALLED; // (what the Home Screen calls it)
  if (on) {
    scrollTo(0, 0);
    $("note").textContent = whole();
    document.documentElement.requestFullscreen?.({ navigationUI: "hide" }).catch(console.warn);
    awake(); wall();
  } else {
    document.body.classList.remove("hush", "night");
    $("dial").style.translate = "";
    if (!bell) lock?.release();
    if (document.fullscreenElement) document.exitFullscreen();
  }
}
const alone = () => new URLSearchParams(location.search).has("alone");
$("leave").addEventListener("click", () => { const to = new URL(location.href); to.searchParams.set("alone", ""); /** @type {any} */ (window).entryPlace.start(to.pathname + to.search, 0, { state: { ours: true } }); leave(true); });
/** Out again: the way back in the browser, or the page itself for who came straight here. */
function out() { if (!on) return; if (history.state?.ours) history.back(); else { const to = new URL(location.href); to.searchParams.delete("alone"); history.replaceState(history.state, "", to); leave(false); } }
$("out").addEventListener("click", out);
addEventListener("popstate", () => leave(alone()));
addEventListener("keydown", (event) => { if (event.key === "Escape") out(); touched = Date.now(); wall(); });
for (const kind of ["pointerdown", "pointermove"]) addEventListener(kind, () => { touched = Date.now(); wall(); }, { passive: true });
document.addEventListener("fullscreenchange", () => document.fullscreenElement || out());

const fill = below({ audible: sounds.audible, for: () => (bell ? payment : ""), set: (id) => { if (bell) arm(false); if (id) arm(true, id); } });
if (alone()) leave(true);
if (!document.hidden) await look().catch(console.warn); // (what it asks for is on its way since the page's head)
watchTip(look, { whileHidden: () => bell, looked });
