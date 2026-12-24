// @ts-check
// The page: one glass, one hand, and the time that runs when the glass is turned over.

import { ask, gpu as chip } from "./chip.js";
import { createBody, times } from "./body.js";
import { createDraw } from "./draw.js";
import { createSand } from "./sand.js";
import { FIRST, GRAINS, PER_GRAIN, dayOf, grainsBy } from "./schedule.js";
import { numberPicture } from "./number.js";
import { HALF } from "./shape.js";
import { run, stand } from "./thread.js";
import { FULL_VIEW, viewReach } from "./view.js";
import { UNDER, bitcoinLeft, button, count, exist as onSand, offer, onEmptied, onNews, sentence, today, written as inWords } from "./words.js";

const gpu = /** @type {GPUDevice} */ (chip), number = (/** @type {string} */ name, /** @type {number} */ or) => Number(ask.get(name) ?? or);
const STEP = 1 / 120, YEARS = 12, MOST = 60_000 * STEP; // seconds from 2009 to today, were it even; grains a step, for more fall in clods, so the first years take longer

const canvas = /** @type {HTMLCanvasElement} */ (document.getElementById("sand"));
const N = GRAINS, out = Math.round((1 - number("left", bitcoinLeft()) / (GRAINS * PER_GRAIN)) * N); // (left: for the last screen's picture)

button.onclick = press;
gpu.addEventListener("uncapturederror", (e) => { console.error(e.error.message), giveUp(); });
gpu.lost.then(giveUp);
let gone = false;
/** The chip refuses the drawing, or is lost, as in a tab that waited long on a phone: the film goes on in its place. */
function giveUp() {
  if (gone) return;
  gone = true;
  count(null), stand(), onSand.style.opacity = sentence.style.opacity = "";
  import("./film.js");
}
const context = /** @type {GPUCanvasContext} */ (canvas.getContext("webgpu")), format = navigator.gpu.getPreferredCanvasFormat();
context.configure({ device: gpu, format, alphaMode: "opaque" });
const sand = createSand(gpu, { grains: N, below: out, across: 56, sweeps: 6 });
const picture = createDraw(gpu, context, format, sand), body = createBody();

// --- The eye ---
const FOV = Math.tan((11 * Math.PI) / 180), LOOK = (12 * Math.PI) / 180, LIGHT = /** @type {const} */ ([-0.5, 0.74, 0.45]);
let wide = 1, high = 1, moving = false; // (moving: sand is seen to move, and is drawn a little coarser on a phone, which nobody sees and keeps its 60 frames)
function resize() {
  if (gone) return;
  const dense = Math.min(devicePixelRatio, number("dpr", devicePixelRatio > 2 ? (moving ? 1.4 : 1.75) : 2)); // (on a phone of 3 the eye loses nothing)
  wide = canvas.clientWidth, high = canvas.clientHeight;
  canvas.width = Math.round(wide * dense), canvas.height = Math.round(high * dense);
  picture.resize(canvas.width, canvas.height, written(canvas.width, canvas.height));
}
/** The number, for the glass to refract. (bare: for the pictures, which would show an old one) @param {number} w @param {number} h */
const written = (w, h) => numberPicture(w, h, ask.has("bare") ? "" : inWords(), ask.has("bare") ? "" : UNDER, true);
const dark = matchMedia("(prefers-color-scheme: dark)");
/** What shows of the room, half its height. (reach: close up, for the pictures below) */
const reach = () => (ask.has("reach") ? number("reach", 1) : viewReach(wide / high, Math.acos(Math.min(1, Math.abs(body.frame[1][1])))));
function draw(/** @type {GPUCommandEncoder} */ commands) {
  const away = reach() / FOV, f = FOV / number("zoom", 1), aim = (ask.get("aim") ?? "0,0,0").split(",").map(Number), [x, y, z] = body.frame, inside = (/** @type {readonly number[]} */ v) => [0, 1, 2].map((i) => x[i] * v[0] + y[i] * v[1] + z[i] * v[2]);
  const s = Math.sin(LOOK), c = Math.cos(LOOK), eye = [aim[0] - body.at[0], aim[1] + HALF - 0.27 + away * s - body.at[1], aim[2] + away * c - body.at[2]]; // (zoom and aim: for the last screen's picture)
  const night = dark.matches, ground = night ? [0.010, 0.016, 0.034] : [0.030, 0.185, 0.62];
  const l = Math.hypot(...LIGHT);
  picture.draw(commands, {
    eye: [...inside(eye), ask.has("dry") || streams ? 1 : 0], right: [...inside([1, 0, 0]), high / wide / f], up: [...inside([0, c, -s]), 1 / f], ahead: [...inside([0, -s, -c]), ink],
    x: [...x, 0], y: [...y, body.at[1]], z: [...z, night ? 0.92 : 1], light: [...inside(LIGHT.map((v) => v / l)), 0], ground: [...ground, 1],
  });
}

// --- Time: it runs when there's sand above that should be below, and the glass stands ---
let settled = true; // the sand lies still: it leans with a glass that is only tipped a little, as sand does, and nothing is worked out until it's picked up
let day = today, pouring = false, pace = 1, shut = 0, steps = 0, quiet = 0, tidyAt = 0, untidy = false; // (shut: the step at which the neck last shut)
const dues = new Float64Array(512); // how many should have been below at each of the last steps
const below = () => (body.lean > 0 ? N - sand.now.above : sand.now.above);
// (By the calendar alone today's count is a little off, and a test may ask for fewer grains: stretched to meet what lies below.)
const stretch = () => out / grainsBy(today), due = () => Math.round(grainsBy(day) * stretch());
/** @param {GPUCommandEncoder} commands */
function step(commands) {
  const felt = body.step(STEP);
  if (settled && steps) return;
  const k = sand.S * STEP * STEP, up = body.lean > 0 ? 1 : -1, upright = !body.held && Math.abs(body.lean) > 0.94;
  if (!pouring && upright && sand.now.step > shut && below() < out - 1) pouring = true, tidyAt = steps + 30, day = Math.min(today, dayOf(below() / stretch())), dues.fill(below());
  if (pouring && !upright) pouring = false, shut = steps;
  let flow = 0;
  if (pouring) {
    let next = Math.min(today, day + ((today - FIRST) / YEARS) * STEP);
    flow = (grainsBy(next) - grainsBy(day)) * stretch();
    if (flow > MOST) next = day + ((next - day) * MOST) / flow, flow = MOST;
    // The date slows for the sand, never the other way round. (The count comes back some steps late, on a phone a hundred: it's
    // held against what was due then. Gently, over more steps than the count is late: stopped and started again, the neck ran dry for half a second.)
    dues[steps & 511] = due();
    const behind = (dues[(sand.now.step - 1) & 511] - below()) / (1500 + flow * 150);
    day += (next - day) * Math.min(1, Math.max(0, 1 - behind));
    if (day >= today && below() >= out - 1) pouring = false, shut = steps;
  }
  share = flow / MOST;
  sand.step(commands, times(felt.pull, k), times(felt.turn, STEP), times(felt.twist, STEP * STEP), felt.down, {
    up, target: up > 0 ? N - due() : due(), flow: pouring ? Math.max(flow, 1) : 0, speed: 190 * STEP,
  });
  steps++;
}

let share = 0, streams = false; // how much of the fullest stream falls; whether it's the strip of thread.js that shows it: while the glass stands. Leaning, the grains themselves are seen.
let ink = 1; // how much of the number shows: it is about today, so it goes while the glass shows other years
const LOWER = (100 * Math.cos(LOOK)) / 2 / FULL_VIEW; // a bulb's radius down the axis, in hundredths of the picture
let onScreen = true, running = false, untouched = true, last = 0, asked = 0, left = STEP; // (asked: the one frame asked for; left: one step, so the first picture knows where the sand is)
function wake() { if (!running && !gone) last = 0, quiet = 0, again(); }
/** (The browser keeps a hidden page's frame and gives it back later: without the cancel it would run beside the new one.) */
function again() { running = true, cancelAnimationFrame(asked), asked = requestAnimationFrame(tick); }
let over = -1; // how far it has been turned over by itself, 0 to 1
let stopped = false; // time stands until the next press
/** The button, and a tap: at rest the glass goes round as if by a hand; from then on it stops and goes on. (Stopped while it still turns, it stops in 2009.) */
function press() {
  if (moving || over >= 0) return stopped = !stopped, wake();
  untouched = settled = false, untidy = true, over = 0, body.grab(), wake();
}
/** @param {number} by a share of the whole turn */
function turnOn(by) {
  const at = (/** @type {number} */ t) => { const a = t * t * (3 - 2 * t) * Math.PI; return /** @type {[number, number, number]} */ ([Math.sin(a), Math.cos(a), 0]); };
  const next = Math.min(1, over + by);
  body.drag(at(over), at(next), [0, 0, 0]), over = next;
  if (over === 1) over = -1, body.letGo();
}
/** @param {number} now */
function tick(now) {
  if (gone) return;
  const gap = last ? now - last : 1000 / 60;
  last = now;
  // Stopped, or under a still finger, time itself stands: it slows to nothing and the grains hang where they are.
  const holding = (stopped || (finger && !finger.moved)) && pouring;
  pace += ((holding ? 0 : 1) - pace) * (1 - Math.exp(-gap / (holding ? 45 : 90)));
  if (holding && pace < 0.02) pace = 0;
  // At full pace a frame is always as many steps as fit a sixtieth of a second, so nothing stutters. A late one gets
  // no more: three steps made the next frame later still, and an iPhone's pour fell to 40 frames. Sand that can't keep up falls slower.
  if (!untouched) left = pace > 0.98 ? Math.min(2, Math.max(1, Math.round(gap / 1000 / STEP))) * STEP : left + (gap / 1000) * pace;
  if (over >= 0) turnOn(Math.min(gap, 100) / 800); // (all the way in one late frame is no turn at all: it stayed where it was)
  const commands = gpu.createCommandEncoder();
  for (; left >= STEP * 0.98; left -= STEP) step(commands);
  // (The words are about today: they step back while the glass is turned, and while the sand runs the line under it says the year.)
  const astir = !untouched && !(body.still && !pouring && !finger && sand.now.above * body.lean < (N / 2) * body.lean);
  if (astir !== moving) moving = astir, resize();
  if (!astir) stopped = false;
  offer(!astir ? "watch" : finger?.moved || !(over >= 0 || below() < out - 1) ? null : stopped ? "go" : "stop");
  streams = pouring && !finger?.moved && Math.abs(body.lean) > 0.999;
  astir ? run(sand.now.top * LOWER, streams ? share : 0, !!holding) : stand(sand.now.top ? sand.now.top * LOWER + 0.4 : undefined);
  const present = !pouring && body.lean * (N - 2 * sand.now.above) > 0;
  onSand.style.opacity = astir ? "0" : "1", sentence.style.opacity = astir && !pouring ? "0" : "1", count(pouring ? day : null), ink += ((present ? 1 : 0) - ink) * (1 - Math.exp(-gap / 90));
  // Tidied soon after a flip, now and then while it pours, and last thing before sleep, so the next touch finds it so.
  if ((pouring && steps >= tidyAt) || (quiet > 200 && untidy)) sand.tidy(commands), tidyAt = steps + 180, untidy = pouring;
  sand.ask(commands), draw(commands);
  gpu.queue.submit([commands.finish()]), canvas.classList.add("drawn");
  // Asleep once nothing is to be seen moving (`moving` counts one grain in sixteen), or a few seconds after it came to stand.
  quiet = body.still && !pouring && !finger && (settled || (sand.now.step > shut + 60 && !(below() < out - 1))) ? quiet + (settled || sand.now.moving < 40 ? 12 : 1) : 0;
  if (quiet > 240) settled = true;
  if (untouched || !onScreen || quiet > 240 || (holding && !pace)) return void (running = false);
  again();
}

// --- The hand ---
/** `ours`: it set off sideways, so the page may no longer scroll under it. @type {{ id: number, x: number, y: number, from: [number, number], side: number, moved: boolean, ours: boolean } | null} */ let finger = null;
/** Where a finger is on the ball the glass turns in. @param {number} x @param {number} y @returns {[number, number, number]} */
function ball(x, y) {
  const r = (high / 2 / reach()) * HALF * 0.85, a = (x - wide / 2) / r, b = (high / 2 - y) / r, d = a * a + b * b;
  const v = /** @type {[number, number, number]} */ ([a, b, d < 0.5 ? Math.sqrt(1 - d) : 0.5 / Math.sqrt(d)]), n = Math.hypot(...v);
  return [v[0] / n, v[1] / n, v[2] / n];
}
canvas.addEventListener("pointerdown", (e) => {
  if (finger || e.button) return;
  untouched = false;
  canvas.setPointerCapture(e.pointerId);
  finger = { id: e.pointerId, x: e.clientX, y: e.clientY, from: [e.clientX, e.clientY], side: ball(e.clientX, e.clientY)[1] < 0 ? -1 : 1, moved: false, ours: e.pointerType === "mouse" };
  wake();
});
canvas.addEventListener("pointermove", (e) => {
  if (finger?.id !== e.pointerId) return;
  if (!finger.moved) {
    const across = Math.abs(e.clientX - finger.from[0]), along = Math.abs(e.clientY - finger.from[1]);
    if (Math.hypot(across, along) < 6) return;
    if (!finger.ours && along > across) return void (finger = null, wake()); // up or down: the page's
    finger.moved = finger.ours = true, over = -1, stopped = settled = false, untidy = true, body.grab();
  }
  const per = (2 * reach()) / high;
  body.drag(ball(finger.x, finger.y), ball(e.clientX, e.clientY), [(e.clientX - finger.x) * per, (finger.y - e.clientY) * per, 0], 1.6, finger.side); // (so that a thumb's way across the screen turns it over)
  finger.x = e.clientX, finger.y = e.clientY, wake();
});
const lift = (/** @type {PointerEvent} */ e) => {
  if (finger?.id !== e.pointerId) return;
  const tapped = e.type === "pointerup" && !finger.moved; // (however long: a slow press that didn't count left people with a glass they couldn't stop)
  if (finger.moved) body.letGo();
  finger = null, wake();
  if (tapped) press();
};
canvas.addEventListener("touchmove", (e) => { if (finger?.ours && e.cancelable) e.preventDefault(); }, { passive: false });
canvas.addEventListener("pointerup", lift), canvas.addEventListener("pointercancel", lift);
new ResizeObserver(() => (resize(), wake())).observe(canvas), dark.addEventListener("change", wake), onNews(() => (resize(), wake())), onEmptied(() => (resize(), wake()));
document.addEventListener("visibilitychange", () => { if (!document.hidden) running = false, wake(); });

new IntersectionObserver(([seen]) => { onScreen = seen.isIntersecting; if (onScreen) wake(); }).observe(canvas);

resize(), wake();
// (For the scripts that film it.)
if (ask.size) Object.assign(globalThis, { hourglass: { gpu, sand, body, get state() { return { pouring, day: new Date(day * 86_400_000).toISOString().slice(0, 10), below: below(), out }; } } });
