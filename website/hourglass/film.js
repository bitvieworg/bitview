// @ts-check
// The glass without a graphics chip: filmed frames of the same glass, turned by the finger, then left to run.
// The turn has a frame every five degrees, each way round, turned on and faded into the next. The pour has one every
// quarter second, faded into the next, as sand sinks slowly; what falls fast is the strip in thread.js. At rest nothing is drawn: the still
// picture shows, and nothing runs. By day a frame is
// the night's, a fifth darker, with a veil of light laid over it, a small soft picture.
//
// |                 | finger down | sideways        | lets go after turning         | press, or button   | hidden page |
// | film not in yet | -           | -               | -                             | turns over once in | -           |
// | at rest         | -           | turns with it   | -                             | turns over         | -           |
// | turning         | -           | turns with it   | goes to the end it leans to   | will stop in 2009  | goes on after |
// | sand running    | time stops  | -               | -                             | stops              | goes on after |
// | stopped         | -           | -               | -                             | goes on            | stays       |

import { FIELD, FULL_VIEW, viewReach } from "./view.js";
import { FIRST } from "./schedule.js";
import { run, stand } from "./thread.js";
import { button, count, exist, number, offer, onEmptied, sentence, today } from "./words.js";

const before = /** @type {HTMLCanvasElement} */ (document.getElementById("sand")), canvas = /** @type {HTMLCanvasElement} */ (before.cloneNode()); // (one the chip has drawn on takes no other pen)
canvas.classList.remove("drawn"), before.replaceWith(canvas);
const pen = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
const dark = matchMedia("(prefers-color-scheme: dark)");

/** @typedef {{ at: number, size: number, turn: number, day: number, top: number, round?: [number, number] }} Frame turn: degrees, or in the pour how many thousand grains are down; top: how far under the neck the heap's top is, in bulb radii; round: the point it turns round to become the next, in the picture's pixels */
/** One file: how long its list is, the list, then the pictures one after the other. @param {string} name */
async function pictures(name) {
  const answer = await fetch(`/hourglass/${name}.bin`);
  if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
  const all = await answer.arrayBuffer(), long = new DataView(all).getUint32(0, true);
  const frames = /** @type {Frame[]} */ (JSON.parse(new TextDecoder().decode(new Uint8Array(all, 4, long))));
  return { frames, picture: (/** @type {number} */ i) => createImageBitmap(new Blob([new Uint8Array(all, 4 + long + frames[i].at, frames[i].size)], { type: "image/webp" })) };
}
/** @param {string} way @param {boolean} night */
async function reel(way, night) {
  const [{ frames, picture }, veil] = await Promise.all([pictures(`film-${way}`), night ? null : pictures(`veil-${way}`)]);
  const lit = async (/** @type {number} */ i) => {
    const [base, light] = await Promise.all([picture(i), veil?.picture(i)]);
    if (!light) return base;
    const both = new OffscreenCanvas(base.width, base.height), pen = /** @type {OffscreenCanvasRenderingContext2D} */ (both.getContext("2d"));
    pen.globalAlpha = 0.8, pen.drawImage(base, 0, 0), pen.globalAlpha = 1, pen.globalCompositeOperation = "lighter", pen.drawImage(light, 0, 0, base.width, base.height), base.close(), light.close();
    return both.transferToImageBitmap();
  };
  /** @type {Map<number, ImageBitmap | null>} */ const ready = new Map(); // (null: being unpacked)
  return {
    frames,
    /** The picture, or nothing if it isn't unpacked yet: then it's asked for. @param {number} i @returns {ImageBitmap | null} */
    get(i) {
      if (i < 0 || i >= frames.length) return null;
      if (!ready.has(i)) {
        ready.set(i, null);
        lit(i).then((b) => { ready.has(i) ? ready.set(i, b) : b.close(); wake(); });
        for (const k of ready.keys()) if (ready.size > 14 && Math.abs(k - i) > 7) ready.get(k)?.close(), ready.delete(k);
      }
      return ready.get(i) ?? null;
    },
    forget() { for (const b of ready.values()) b?.close(); ready.clear(); },
  };
}
/** @typedef {Awaited<ReturnType<typeof reel>>} Reel */
/** @type {{ right?: Reel, left?: Reel, pour?: Reel }} */ let had = {};
/** The nearest first: a turn to the right is what the button does, too. */
function load() {
  const mine = /** @type {typeof had} */ ({}), next = (/** @type {"right" | "left" | "pour"} */ k) => reel(k, dark.matches).then((r) => (mine[k] = r, r.get(0), r));
  had = mine;
  const right = next("right"), pour = right.then(() => next("pour")), left = pour.then(() => next("left"));
  offer("watch");
  pour.then(() => { if (had !== mine) return; ready = true; if (wanted) press(); }, () => { if (had === mine) offer(null); }); // (it can't be had: the still picture, without a button)
  for (const film of [right, left]) film.catch(() => {}); // (said once, by the browser itself)
}

let wide = 1, high = 1, state = /** @type {"rest" | "turning" | "running"} */ ("rest"), running = false, last = 0, asked = 0; // (asked: the one frame asked for)
let angle = 0, speed = 0, landed = 0, time = 0, way = /** @type {"right" | "left"} */ ("right"); // (angle in degrees the way it goes; landed: seconds since it came round)
/** @type {{ id: number, x: number, y: number, at: number, from: [number, number], side: number, ours: boolean, moved: boolean } | null} */ let finger = null;
const DOWN = (100 * Math.cos((12 * Math.PI) / 180)) / 2 / FULL_VIEW, MOST = 15; // a radius in hundredths of the picture, as the eye looks down on it; thousands of grains a frame at the fullest
const SECONDS = 0.25, LANDING = 1 / 15; // a frame of the pour; one of the landing

/** How wide a frame is on the screen. @param {number} lean degrees from upright */
const across = (lean) => (high * FIELD * FULL_VIEW) / viewReach(wide / high, (lean * Math.PI) / 180);
/** @param {ImageBitmap} picture @param {number} lean degrees from upright @param {number} strong @param {number} [on] turned on by so many degrees, clockwise @param {[number, number]} [round] round which of its points */
function put(picture, lean, strong, on = 0, round = [0, 0]) {
  const side = across(lean), size = side / picture.width, [x, y] = round;
  pen.save(), pen.translate((wide - side) / 2 + x * size, (high - side) / 2 + y * size), pen.rotate((on * Math.PI) / 180), pen.scale(size, size);
  pen.globalAlpha = strong, pen.drawImage(picture, -x, -y), pen.restore();
}
/** Under the frames, whose sides fade into it: on a wide screen the shadow would end at a line. @param {number} lean degrees from upright */
function ground(lean) {
  const side = across(lean), fade = pen.createLinearGradient((wide - side) / 2, 0, (wide + side) / 2, 0);
  fade.addColorStop(0, "#000"), fade.addColorStop(0.1, "#0000"), fade.addColorStop(0.9, "#0000"), fade.addColorStop(1, "#000");
  pen.globalAlpha = 1, pen.globalCompositeOperation = "destination-out", pen.fillStyle = fade, pen.fillRect(0, 0, wide, high);
  pen.globalCompositeOperation = "destination-over", pen.fillStyle = getComputedStyle(document.documentElement).backgroundColor, pen.fillRect(0, 0, wide, high);
  pen.globalCompositeOperation = "source-over";
}

function wake() { if (!running && state !== "rest") last = 0, again(); }
/** @param {number} now */
function tick(now) {
  running = false;
  if (document.hidden || state === "rest") return;
  const dt = last ? (now - last) / 1000 : 1 / 60;
  last = now;
  state === "turning" ? turning(Math.min(0.05, dt)) : pouring(Math.min(SECONDS, dt)); // (a spring takes small steps; the years keep their pace on a slow phone)
}
/** (The browser keeps a hidden page's frame and gives it back later: without the cancel it would run beside the new one.) */
const again = () => { running = true, cancelAnimationFrame(asked), asked = requestAnimationFrame(tick); };

/** @param {number} dt */
function turning(dt) {
  const film = had[way];
  if (!film) return void again();
  const turns = film.frames.findIndex((f) => f.turn >= 179.5), end = turns < 0 ? film.frames.length - 1 : turns;
  if (!finger?.moved) { // a spring to the end it leans to, its speed soon spent
    const to = angle + speed * 0.18 > 90 || over ? 180 : 0;
    speed += ((to - angle) * 90 - speed * 17) * dt, angle += speed * dt;
    if (to ? angle > 179.2 : angle < 0.6 && speed < 20) angle = to, speed = 0;
  }
  if (angle === 0 && !finger) return rest();
  // Between two frames: the one before, turned on to where the glass is, and over it the one after, turned back, the stronger the nearer.
  const f = film.frames, last = f.length - 1;
  let i = Math.max(0, f.findLastIndex((frame, k) => k < end && frame.turn <= angle)), part = Math.min(1, Math.max(0, (angle - f[i].turn) / (f[i + 1].turn - f[i].turn)));
  if (angle === 180) { // it stands: the last frames are its landing
    landed += dt;
    const at = Math.min(last - end, landed / LANDING);
    i = Math.min(last - 1, end + Math.floor(at)), part = end + at - i;
    if (part === 1 && had.pour?.get(0)) return state = "running", time = 0, over = false, offer(stopped ? "go" : "stop"), void again();
  }
  for (let k = 1; k < 4; k++) film.get(i + (speed < 0 ? -k : k + 1));
  const a = film.get(i), b = film.get(i + 1), side = way === "right" ? 1 : -1, picture = a && b;
  if (picture) pen.clearRect(0, 0, wide, high), put(a, angle, 1, side * (Math.min(180, angle) - Math.min(180, f[i].turn)), f[i].round), put(b, angle, part, side * (angle - f[i + 1].turn), f[i].round), ground(angle), canvas.classList.add("drawn");
  if (!finger || !picture || angle === 180) again();
}
let over = false, stopped = false; // a tap: all the way; time stands until the next press

/** @param {number} dt */
function pouring(dt) {
  const film = /** @type {Reel} */ (had.pour), f = film.frames;
  const i = Math.min(f.length - 1, Math.floor(time / SECONDS)), a = film.get(i), b = film.get(i + 1), part = Math.min(1, time / SECONDS - i);
  film.get(i + 2), film.get(i + 3);
  if (a && (b || i === f.length - 1)) {
    pen.clearRect(0, 0, wide, high), put(a, 0, 1);
    if (b) put(b, 0, part);
    ground(0);
    const n = f[Math.min(i + 1, f.length - 1)], mix = (/** @type {"day" | "top"} */ k) => f[i][k] + (n[k] - f[i][k]) * part;
    count(FIRST + ((mix("day") - FIRST) * (today - FIRST)) / (f[f.length - 1].day - FIRST)), sentence.style.opacity = "1", run(mix("top") * DOWN, Math.max(0, n.turn - f[i].turn) / MOST, !!finger || stopped);
    if (finger || stopped) return;
    if (i === f.length - 1) return rest();
    time += dt;
  }
  again();
}

function begin() { state = "turning", landed = 0, run(0, 0), sentence.style.opacity = exist.style.opacity = number.style.opacity = "0"; }
/** Back to the still picture, which the last frame matches. */
function rest() { state = "rest", over = stopped = false, angle = speed = 0, canvas.classList.remove("drawn"), count(null), sentence.style.opacity = exist.style.opacity = number.style.opacity = "", stand(), offer("watch"); }
let ready = false, wanted = false; // the film is in; it was asked for before that
/** The button, and a tap. */
function press() {
  if (state !== "rest") stopped = !stopped, offer(stopped ? "go" : "stop"), wake();
  else if (ready) wanted = false, way = "right", over = true, begin(), offer("stop"), wake();
  else if (!button.hidden) wanted = !wanted, offer(wanted ? "wait" : "watch");
}

// --- The hand ---
canvas.addEventListener("pointerdown", (e) => {
  if (finger || e.button) return;
  finger = { id: e.pointerId, x: e.clientX, y: e.clientY, at: e.timeStamp, from: [e.clientX, e.clientY], side: e.clientY - canvas.getBoundingClientRect().top < high / 2 ? -1 : 1, ours: e.pointerType === "mouse" || state === "turning", moved: false }, canvas.setPointerCapture(e.pointerId);
});
canvas.addEventListener("pointermove", (e) => {
  if (finger?.id !== e.pointerId) return;
  if (!finger.moved) {
    const across = Math.abs(e.clientX - finger.from[0]), along = Math.abs(e.clientY - finger.from[1]);
    if (Math.hypot(across, along) < 6) return;
    if (!finger.ours && along > across) return void (finger = null, wake()); // up or down: the page's
    finger.moved = finger.ours = true;
    if (state === "running" || !ready) return;
    over = stopped = false, offer(null);
    if (state === "rest") begin();
  }
  if (state !== "turning") return;
  // It turns round its middle under the finger; held near the middle or past it, as if held a little to the side the finger came from.
  const box = canvas.getBoundingClientRect(), least = high * 0.2, x = finger.x - box.left - wide / 2, y = finger.side * Math.max(least, finger.side * (finger.y - box.top - high / 2));
  const by = ((x * (e.clientY - finger.y) - y * (e.clientX - finger.x)) / (x * x + y * y)) * (180 / Math.PI) * 1.35, dt = Math.max(1, e.timeStamp - finger.at) / 1000;
  let signed = (way === "right" ? angle : -angle) + by;
  if (!had.left) signed = Math.max(0, signed); // (still on its way)
  if (angle >= 180) signed = Math.sign(signed) * 180; // (round already: it stands)
  if (Math.sign(signed) && angle < 170) way = signed > 0 ? "right" : "left";
  const was = angle;
  angle = Math.min(180, Math.abs(signed)), speed += ((angle - was) / dt - speed) * 0.4, landed = 0;
  finger.x = e.clientX, finger.y = e.clientY, finger.at = e.timeStamp, wake();
});
canvas.addEventListener("pointerup", (e) => {
  if (finger?.id !== e.pointerId) return;
  const tapped = !finger.moved; // (however long: a slow press that didn't count left people with a glass they couldn't stop)
  if (e.timeStamp - finger.at > 90) speed = 0;
  finger = null, tapped ? press() : wake();
});
canvas.addEventListener("pointercancel", (e) => { if (finger?.id === e.pointerId) finger = null, wake(); });
canvas.addEventListener("touchmove", (e) => { if (finger?.ours && e.cancelable) e.preventDefault(); }, { passive: false });
button.onclick = press;

function fit() {
  const dense = Math.min(devicePixelRatio, 2);
  wide = canvas.clientWidth, high = canvas.clientHeight, canvas.width = Math.round(wide * dense), canvas.height = Math.round(high * dense), pen.setTransform(dense, 0, 0, dense, 0, 0), wake();
}
new ResizeObserver(fit).observe(canvas), fit();
onEmptied(() => { for (const film of Object.values(had)) film.forget(); canvas.width = 0, fit(); }); // (0 first: at the size it had, WebKit brings only part of the drawing back)
document.addEventListener("visibilitychange", () => { if (!document.hidden) running = false, wake(); });
dark.addEventListener("change", () => { ready = wanted = false, rest(), load(); });
document.readyState === "complete" ? load() : addEventListener("load", load, { once: true }); // (after the page itself)
