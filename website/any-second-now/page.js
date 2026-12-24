// @ts-check
// The first screen: the clock, its words, and the clock alone on the whole screen.
import { dial } from "./dial.js";
import { below, fan } from "./below.js";
import * as waits from "./waits.js";
import { clock as hours, dated, local } from "/modules/bitview-charts/dates.js";
import { announce, minutes } from "./draw.js";
import * as sounds from "./sound.js";

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
const clock = dial(/** @type {HTMLCanvasElement} */ ($("dial")), { now: waits.now });
const LOOK = 10_000, LOST = 60_000, SAID = 9_000, CHECK = 10; // how often it asks for a new block, and for how long in vain before it says so; how long it speaks of a block that came; minutes of waiting after which it asks whether the server itself is behind
const at = (/** @type {number} */ ms) => hours(local(ms));

let more = 0; // minutes waited on, in thought
let renew = () => {}; // the parts below, once they're there
let arrived = { minutes: 0, until: 0 }; // the wait that a block just ended, and how long the page speaks of it
/** @type {AudioContext | undefined} */ let sound;
let bell = false, due = false, set = 0, stopped = false; // whether it rings when the block comes; whether that has come and only the sound is missing; when it was set, ms; whether the device has stopped it
let still = 0, stood = -1; // for how many seconds the sound's own time has stood still, and where
/** @type {{ since?: number } | undefined} */ let unsure; // Bitview itself may not know of the last block
let known = false, answered = Date.now(), gone = false, failed = false, away = false; // `away`: nobody has seen the page since it last asked

/** How often a wait gets this long: at least once, for one that did. @param {number} waited */
function often(waited) {
  const n = waits.reached(waited) || 1, times = (/** @type {number} */ k) => (k === 1 ? "once" : k === 2 ? "twice" : `${k} times`);
  for (const [name, many] of /** @type {[string, number][]} */ ([["day", 365], ["week", 52], ["month", 12]])) if (n >= many * 0.75) { const k = Math.round(n / many); return k > 1 ? `come ${times(k)} a ${name}` : `come about once a ${name}`; }
  return `came ${times(n)} in the past year`;
}
const STOPPED = "The bell is off: this device stopped its sound. You can set it again.";
const TEN = "10 more minutes", ANY = "It could also come any second now.", LONG = 20; // minutes after which people ask whether something is wrong
/** The year that last had a wait so long. */ const year = (/** @type {number} */ waited) => waits.lastAs(waited).year;
const RARE = 9; // so few in a year aren't an everyday wait any more
/** The first screen's words: small, big, and what follows. The wait decides which comes first: the joke, or for whoever has waited long, whether something is wrong. That nothing is, is said only while Bitview itself hears of new blocks. @returns {[string, string, string]} */
function words() {
  const w = Math.floor(clock.waited()), always = /** @type {const} */ (["However long you’ve waited for a Bitcoin block, it’s", TEN]), average = "On average, it’s 10 more minutes.";
  if (Date.now() < arrived.until) return [`${minutes(arrived.minutes)} after the last one, a Bitcoin block`, "is here", `${arrived.minutes >= LONG ? "It wasn’t stuck. " : ""}${arrived.minutes > 45 ? `Waits this long ${often(arrived.minutes)}.` : "That wait is now one of the rays."}`];
  if (more) { const n = waits.reached(w); return [...always, `on average, if it still hasn’t come. ${!known || gone || n >= 100 ? "" : `${n > 1 ? `Only ${n} waits` : n ? "Only one wait" : "No wait"} in the past year got this far.`}`]; }
  if (gone) return [...always, `on average. ${failed ? `No connection since ${at(answered)}, so a block may have come${bell ? ", and it can’t ring" : ""}.` : "Looking for the latest block."}`];
  if (!known) return [...always, `on average. ${Date.now() - answered > LOOK ? "The last block can’t be read yet. Trying again." : ANY}`];
  if (unsure) return [`The last block Bitview knows of is ${minutes(w)} old. Is there a newer one?`, "Bitview can’t tell", `${unsure.since ? `It has heard nothing from its Bitcoin node since ${at(unsure.since)}` : "It is still catching up"}${bell ? ", so the bell may come late" : ", so this timer may be wrong"}.`];
  const rings = bell ? "It rings once when it comes, if this page stays open and the sound on." : stopped ? STOPPED : "";
  if (w < LONG) return [...always, `on average. ${rings || ANY}`];
  const n = waits.reached(w), lead = `${minutes(w)} without a Bitcoin block?`;
  if (clock.waited() > waits.record()) return [lead, "Is it stuck?", rings || `Bitcoin hasn’t been without a block for this long since ${year(clock.waited())}.`];
  return [lead, n >= RARE ? "It isn’t stuck" : "That’s rare", rings || (n ? `Waits this long ${often(w)}. ${average}` : `It’s the longest wait since ${dated(waits.lastAs(clock.waited()).at, true)}. ${average}`)];
}
/** What the timer's light is. */
function key() {
  if (!known || gone) return "";
  const w = Math.floor(clock.waited()), n = waits.reached(w);
  if (!w) return "Each ray on the timer is an earlier wait for a block, from the past year. Here they stand side by side, each at the minute it ended.";
  if (n >= 100) return `Each ray on the timer is an earlier wait for a block, which had also lasted ${minutes(w)}. Here they stand side by side, each at the minute it ended.`;
  const waited = clock.waited(), older = waits.older().filter((/** @type {number} */ long) => long > waited), side = "Here they stand side by side, each at the minute it ended.", few = `${n > 1 ? `Only ${n} waits` : n ? "Only one wait" : "No wait"} of the past year lasted ${minutes(w)}.`;
  if (!older.length) return n ? `${few} ${n > 1 ? `Each is a ray on the timer. ${side}` : "Its ray stands where it ended."}` : `${few} None since ${year(waited)} has been longer than this one, so no ray is left on the timer.`;
  if (older.length === 1) return `${few} The ${n ? "other" : "only"} ray on the timer is from ${year(older[0])}, the longest of that year.${n ? ` ${side}` : ""}`;
  return `${few} ${n ? `The other rays on the timer are ${older.length} longer ones from earlier years` : `The rays on the timer are ${older.length} from earlier years`}, each the longest of its year. ${side}`;
}
/** @type {Map<string, string>} */ const said = new Map();
function put(/** @type {string} */ id, /** @type {string} */ words) { if (said.get(id) !== words) { said.set(id, words); $(id).innerHTML = words; } }
function say() {
  if (clock.moving() && Date.now() > arrived.until) return; // (what is said of a wait is said when it stands still)
  clock.doubt(!!unsure); clock.say(known && !gone && !unsure && clock.waited() > waits.record() ? `longer than any since ${year(clock.waited())}` : ""); const [lead, big, so] = words(); put("lead", lead); put("big", big); put("so", so);
  $("more").hidden = big !== TEN; // (the joke's own button: whoever worries gets the bell alone)
  put("ring", bell ? "Don’t ring" : Date.now() < arrived.until ? "Ring for the next one" : "Ring when it comes"); $("ring").hidden = !sounds.audible || (!bell && (!known || gone || !!unsure)); // (no promise that can't be kept)
  if (said.get("key") !== key()) { put("key", key()); fan(clock.rays()); }
  clock.name(known && !gone ? `A timer. ${minutes(Math.floor(clock.waited()))} so far, and about 10 more, as always. Ahead of now stands light: rays, each where an earlier wait ended.` : "A timer. About 10 more minutes, as always.");
  $("back").classList.toggle("on", more > 0);
}

$("more").addEventListener("click", () => { more += 10; say(); clock.wait(more).then(say); });
$("back").addEventListener("click", () => { more = 0; clock.now().then(say); });

/** The block is here while somebody watches: said for a while. */
function come(/** @type {number} */ waited) { arrived = { minutes: waited, until: Date.now() + SAID }; announce(`${minutes(waited)} after the last one, a Bitcoin block is here.`); }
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
/** Whether it rings: then the screen stays awake. Its first stroke is for whoever presses, and as quiet as the phone: only the ring itself is heard on one switched to silent. @param {boolean} value */
function arm(value) {
  if (value) { sound = sounds.start(false); set = waits.now(); still = 0; stood = -1; ring(); } else { const old = sound; sound = undefined; if (old) setTimeout(sounds.end, 4000, old); if (!on) lock?.release(); } // (the last stroke dies away first)
  bell = value; due = stopped = false; awake(); say();
}
/** Rings for the block that has come, as soon as the sound runs. */
function toll() { if (bell && due && sound && !still) { sounds.hear(sound); ring(); arm(false); } }
/** Each second: does the sound still run? A phone stops it when its screen is locked, for a call or for another app, and its time stands still. Then it's asked to go on; if it doesn't while somebody watches, the bell can't ring, and that's said. */
function tend() {
  if (!bell || !sound) return;
  still = sound.currentTime !== stood ? 0 : document.hidden ? 1 : still + 1; stood = sound.currentTime;
  if (still) sound.resume().catch(console.warn);
  if (still > DEAF) { arm(false); stopped = true; announce(STOPPED); } else toll();
}
/** After the page was away the sound has to show again that it runs. */
function doubt() { if (!sound) return; still = 1; stood = sound.currentTime; sound.resume().catch(console.warn); }
$("ring").addEventListener("click", () => arm(!bell));
/** Asks for a new block. One that comes while the page is watched counts from now, any other, like the old ones of a server that catches up, from the minute its maker wrote on it. (On its share card the wait has just begun: a picture is no timer.) The bell rings for a new block alone, never for an answer that comes back. */
async function look() {
  try {
    const live = known && !away && !document.hidden && Date.now() - answered < 2.5 * LOOK, came = await waits.look();
    if (came || gone) {
      more = 0;
      const first = !known;
      known = true; gone = false; answered = Date.now();
      const seen = live && came && !first && waits.now() - waits.last() < 3 * SLACK, waited = clock.block(seen || "card" in document.documentElement.dataset ? clock.time() : waits.last(), waits.all(), seen ? "seen" : first && !sessionStorage.getItem("opened") ? "opening" : undefined);
      sessionStorage.setItem("opened", "1");
      if (seen) come(waited);
      if (came) { stopped = false; due ||= bell && waits.last() > set - SLACK; toll(); }
      if (first) { document.body.classList.add("known"); renew = below(); }
    }
    answered = Date.now(); away = false; renew();
    failed = false; unsure = clock.waited() < CHECK ? undefined : await waits.behind().catch(() => ({}));
  } catch (error) {
    console.warn(error); failed = true; lapse();
  }
  say();
  document.documentElement.removeAttribute("data-drawing");
}
/** After a minute without an answer, a sleep included, nothing is known of the last block any more. */
function lapse() { if (known && !gone && Date.now() - answered > LOST) { gone = true; more = 0; clock.dark(); } }
let asked = 0, reading = false;
async function beat() { if (reading || (document.hidden && !bell) || Math.abs(Date.now() - asked) < LOOK - 500) return; reading = true; asked = Date.now(); await look().finally(() => (reading = false)); }
setInterval(() => { lapse(); beat(); tend(); if (!document.hidden) { say(); wall(); } }, 1000);
document.addEventListener("visibilitychange", () => { away = true; asked = 0; doubt(); lapse(); say(); beat(); awake(); });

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
  document.body.classList.toggle("night", (hour >= 22 || hour < 7) && since > LIT);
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

if (alone()) leave(true);
beat();
