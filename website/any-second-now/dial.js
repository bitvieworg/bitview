// @ts-check
// The timer. Now is a mark that stands still at the top. Ahead of it, light: each ray one real wait between two blocks that got at least as far as this one, at the minutes it had left.
// A ray runs from now to its place. The first ones do it one by one and say what they are: the block could come then. When it does come, the wait that ended runs to its own place among them.
// A ray that comes round to the mark goes out, and another wait that got this far is lit, as long as there are any: past an hour or so the light thins. The middle counts what has been waited.
// With hands it's an ordinary clock (the whole screen, left on): the same light, ahead of the minute hand.
import { calm, clamp, dark, TURN } from "./draw.js";
import { first as firstOf } from "./waits.js";

const FULL = 57, AHEAD = 45; // minutes a ray can stand ahead: on the clock nearly a turn of the hand, on the timer three quarters, so none stands behind now
const OUT = 600; // ms a ray takes to go out
const LIT = 600; // ms a ray takes to be lit where it stands
const TOLD = 400, SEEN = 2600; // ms a ray keeps its words when it has got to its place: one of the first, and the wait that has just ended
const PASSING = 2400, BEAT = 260; // ms ten more minutes take, and how long the thinned fan stands before it opens again
const RAYS = 100, NEXT = "10 more min";
const PLATE = 0.37; // the round plate in the middle of the timer
const RAIL = 0.935, LABEL = 0.075, LETTER = 0.088; // where the labels run, half their height and their letters, in the clock's radius

/** The two looks of one object. `ray`: the light by minutes ahead of the hand. */
const NIGHT = {
  add: true, ray: [[0, 255, 150, 84], [5, 255, 126, 54], [12, 255, 88, 50], [20, 238, 66, 112], [32, 158, 84, 240], [60, 76, 116, 255]],
  rim: ["#3a3d47", "#1b1d24", "#0c0d11"], edge: ["#8d92a0", "#2a2c34", "#4a4d58"], groove: "#07080b", face: ["#1b1d25", "#101116"], mark: "#d9d6cc", tick: "#5d606b",
  hand: ["#fffdf6", "#d8d4c6"], hub: ["#f4f1e8", "#8c897f"], past: "#7d8290", pastBead: ["#c9ccd4", "#8b909c"], next: "#ff9d2e", nextBead: ["#ffc069", "#f58a10"], bead: "#14151a", pastInk: "#14151a", between: "#0005",
  shade: "#000c", cast: "#000", halo: 0.5, glass: 0.055, lift: "#ffffff14",
};
const DAY = {
  add: false, ray: [[0, 255, 158, 10], [5, 255, 142, 24], [12, 252, 98, 48], [20, 232, 58, 110], [32, 142, 74, 226], [60, 58, 100, 238]],
  rim: ["#ffffff", "#e3e6ea", "#b9bec6"], edge: ["#ffffff", "#aab0b9", "#7f858f"], groove: "#c3c8cf", face: ["#ffffff", "#f3f4f5"], mark: "#16181d", tick: "#9a9fa8",
  hand: ["#2a2d35", "#0e0f13"], hub: ["#3a3d46", "#0c0d10"], past: "#7f8692", pastBead: ["#6d7480", "#4a505b"], next: "#f7931a", nextBead: ["#ffae3f", "#f0850a"], bead: "#14151a", pastInk: "#fff", between: "#fff7",
  shade: "#1b233355", cast: "#26304a", halo: 0, glass: 0, lift: "#ffffff80",
};

const make = (/** @type {number} */ w, /** @type {number} */ h) => {
  const c = Object.assign(document.createElement("canvas"), { width: Math.ceil(w), height: Math.ceil(h) });
  return { c, g: /** @type {CanvasRenderingContext2D} */ (c.getContext("2d")) };
};
const ease = (/** @type {number} */ t) => (t < 0.5 ? 4 * t ** 3 : 1 - 4 * (1 - t) ** 3), out = (/** @type {number} */ t) => 1 - (1 - t) ** 3;
/** Time goes by at one pace; it only sets off and stops softly. */
const flow = (/** @type {number} */ t) => { const s = 0.18, v = 1 / (1 - s); return t < s ? (v * t * t) / (2 * s) : t > 1 - s ? 1 - (v * (1 - t) ** 2) / (2 * s) : v * (t - s / 2); };

/** @typedef {{ wait: number, lit: number, gone: number, run?: number, told?: number, own?: boolean }} Ray the minutes that wait lasted, when it was lit and went out here; how long it runs from now to its place, how long it says there what it is, and whether it is the wait that has just ended */
/** @typedef {{ last?: number, sorted: Float64Array, more: number }} Now  `last`: when the last block came, ms; `sorted`: the year's waits, seconds, shortest first; `more`: minutes waited on, in thought */

/** @param {HTMLCanvasElement} canvas  @param {{ now?: () => number }} [set] */
export function dial(canvas, { now = Date.now } = {}) {
  const g = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  let look = NIGHT, sharp = 1, width = 0, height = 0, r = 0;
  /** @type {HTMLCanvasElement} */ let body, /** @type {HTMLCanvasElement} */ glass, /** @type {HTMLCanvasElement[]} */ beams = [], /** @type {HTMLCanvasElement | undefined} */ halo;
  /** @type {Ray[]} */ let rays = [];
  /** @type {number | undefined} */ let last;
  let sorted = new Float64Array(), more = 0, came = { at: -1e9, after: 0, told: 0 }; // `came`: when a block came while somebody watched, after how many minutes, and until when the middle says so
  /** @type {{ ray: Ray, until: number } | undefined} */ let held; // the ray under a finger
  let rim = ""; // what the rim says where no ray is left
  let unsure = false; // a newer block may have come: then the wait is at most as long as it says
  let timer = true, opening = false; // `opening`: the first rays say what they are, until somebody touches anything
  let shown = true; // whether any of it is on the screen
  let frame = 0, beat = 0, beats = 0, backing = false, passing = false; // `passing`: minutes are waited on, and no ray is lit again until they are over
  /** @type {Map<string, (t: number) => boolean>} */ const moves = new Map();

  // ---- the waits that got this far

  const waited = () => (last === undefined ? 0 : Math.max(0, (now() - last) / 60_000)) + more;
  const first = (/** @type {number} */ minutes) => firstOf(sorted, (wait) => wait > minutes * 60);
  /** A new hundred. */
  function choose() {
    const t = performance.now();
    for (const ray of rays) ray.gone ||= t;
    pass(t);
  }
  const running = (/** @type {number} */ minutes) => 260 + minutes * 14; // ms
  /** Sends the rays from now to their places: these one by one, each with its words, then all the others at once. @param {Ray[]} first @param {number} at */
  function send(first, at) {
    if (calm.matches) return;
    const w = waited();
    for (const ray of first) { ray.run = running(ray.wait - w) + 160; ray.lit = at; ray.told ??= TOLD; at += ray.run + ray.told * 0.85; }
    for (const ray of rays) if (!ray.gone && !first.includes(ray)) { ray.run = running(ray.wait - w); ray.lit = at + 900 * Math.sqrt(Math.random()); }
  }
  /** Every ray is where it belongs, and nothing is told any more. */
  function arrive() { const t = performance.now(); for (const ray of rays) { ray.lit = Math.min(ray.lit, t - LIT); ray.run = ray.told = 0; } came.at = came.told = -1e9; held = undefined; opening = false; }
  /** Those the hand has reached go out; as many others that got this far are lit, `sweep` ms later for each minute they stand ahead. One for every hundredth part, from the shortest to the longest: so the fan always has its true shape. */
  function pass(/** @type {number} */ t, sweep = 0) {
    const w = waited();
    for (const ray of rays) if (!ray.gone && (ray.wait <= w || (ray.own && ray.wait - w > AHEAD && t > ray.lit + (ray.run ?? 0) + (ray.told ?? 0)))) ray.gone = t;
    rays = rays.filter((ray) => !ray.gone || t - ray.gone < OUT);
    if (passing || last === undefined) return;
    const from = first(w), left = sorted.length - from, n = Math.min(RAYS, left), on = rays.filter((ray) => !ray.gone);
    if (on.length >= n) return;
    const held = new Set(on.map((ray) => Math.floor(((first(ray.wait) - 1 - from) / left) * n))), free = Array.from({ length: n }, (_, i) => i).filter((i) => !held.has(i));
    for (let k = on.length; k < n; k++) {
      const [i] = free.splice(Math.floor(Math.random() * free.length), 1), wait = sorted[from + Math.floor(((i + Math.random()) / n) * left)] / 60;
      rays.push({ wait, lit: t + (wait - w) * sweep, gone: 0 });
    }
  }

  // ---- what stands still, drawn once for a size and a light

  const line = (/** @type {CanvasRenderingContext2D} */ c, /** @type {string[]} */ colours, /** @type {number} */ span) => {
    const f = c.createLinearGradient(-span * 0.6, -span, span * 0.6, span);
    colours.forEach((colour, i) => f.addColorStop(i / (colours.length - 1), colour));
    return f;
  };
  const disc = (/** @type {CanvasRenderingContext2D} */ c, /** @type {number} */ radius) => { c.beginPath(); c.arc(0, 0, radius, 0, TURN); };

  function build() {
    look = dark.matches ? NIGHT : DAY;
    sharp = devicePixelRatio; width = canvas.clientWidth; height = canvas.clientHeight; r = Math.min(width, height) * 0.443;
    if (!r) return;
    canvas.width = 0; canvas.width = Math.round(width * sharp); canvas.height = Math.round(height * sharp);
    const { c, g: b } = make(canvas.width, canvas.height);
    body = c;
    b.scale(sharp, sharp); b.translate(width / 2, height / 2);
    const lift = b.createRadialGradient(0, 0, r * 0.8, 0, 0, Math.min(width, height) / 2);
    lift.addColorStop(0, look.lift); lift.addColorStop(1, "#fff0"); b.fillStyle = lift; b.fillRect(-width / 2, -height / 2, width, height);
    // Its shadow on the wall: a close dark one and a long soft one. (A canvas shadow is measured in the screen's own pixels.)
    for (const [far, soft, alpha] of [[0.02, 0.03, 0.5], [0.055, 0.1, 0.45]]) {
      b.save(); b.globalAlpha = alpha; b.shadowColor = look.cast; b.shadowBlur = r * soft * sharp; b.shadowOffsetX = r * far * 0.6 * sharp; b.shadowOffsetY = r * far * sharp;
      b.fillStyle = look.cast; disc(b, r * 0.985); b.fill(); b.restore();
    }
    b.fillStyle = line(b, look.rim, r); disc(b, r); b.fill();
    b.strokeStyle = line(b, look.edge, r); b.lineWidth = r * 0.012; disc(b, r * 0.994); b.stroke();
    if (!timer) {
      // The groove the labels run in.
      b.lineWidth = r * 0.036; b.strokeStyle = look.groove; disc(b, r * RAIL); b.stroke();
      b.lineWidth = r * 0.006; b.strokeStyle = line(b, ["#0006", "#0000", look.add ? "#fff3" : "#fff"], r); disc(b, r * (RAIL + 0.02)); b.stroke();
    }
    // The face, a little deeper than its rim.
    const deep = b.createRadialGradient(-r * 0.2, -r * 0.35, 0, 0, 0, r * 0.87);
    deep.addColorStop(0, look.face[0]); deep.addColorStop(1, look.face[1]); b.fillStyle = deep; disc(b, r * 0.87); b.fill();
    b.save(); disc(b, r * 0.87); b.clip(); b.shadowColor = look.shade; b.shadowBlur = r * 0.05 * sharp; b.shadowOffsetX = r * 0.012 * sharp; b.shadowOffsetY = r * 0.022 * sharp;
    b.strokeStyle = look.rim[1]; b.lineWidth = r * 0.04; disc(b, r * 0.89); b.stroke(); b.restore();
    // (An ordinary clock's four figures, between the rays' ends and the rim: what the hands show is the time.)
    if (!timer) {
    b.fillStyle = look.mark; b.font = `600 ${r * 0.105}px Jost`; b.textAlign = "center"; b.textBaseline = "alphabetic";
    for (const [text, x, y] of /** @type {[string, number, number][]} */ ([["12", 0, -1], ["3", 1, 0], ["6", 0, 1], ["9", -1, 0]])) b.fillText(text, x * r * 0.8175, y * r * 0.8175 + r * 0.037);
    for (let m = 0; m < 60; m++) {
      if (m % 15 === 0) continue;
      const hour = m % 5 === 0;
      b.save(); b.rotate((m / 60) * TURN); b.fillStyle = hour ? look.mark : look.tick;
      const w = r * (hour ? 0.026 : 0.008), top = r * 0.845, long = r * (hour ? 0.06 : 0.028);
      b.fillRect(-w / 2, -top, w, long); b.restore();
    }
    }

    // A ray for every other minute ahead: a thin line in its own light, wider away from the middle.
    const from = r * (timer ? PLATE * 0.9 : 0.1), to = r * (timer ? 0.85 : 0.765), open = 0.05, h = 2 * to * Math.tan(open) * sharp + 4;
    beams = Array.from({ length: FULL / 2 + 1 }, (_, i) => {
      const { c, g: b } = make(to * sharp, h), at = i * 2, k = look.ray.findIndex((stop) => stop[0] > at), [a, z] = [look.ray[Math.max(0, k - 1)], look.ray[k]], part = (at - a[0]) / (z[0] - a[0]);
      const rgb = [1, 2, 3].map((n) => Math.round(a[n] + (z[n] - a[n]) * part)).join(" ");
      b.translate(0, h / 2);
      const wedge = (/** @type {number} */ angle, /** @type {number} */ alpha) => { b.fillStyle = `rgb(${rgb} / ${alpha})`; b.beginPath(); b.moveTo(0, 0); b.lineTo(to * sharp, Math.tan(angle) * to * sharp); b.lineTo(to * sharp, -Math.tan(angle) * to * sharp); b.fill(); };
      for (let n = 1; n <= 10; n++) wedge((open * n) / 10, (look.add ? 0.024 : 0.016) * (1 + at / 30));
      wedge(0.0062, look.add ? 0.75 : 0.85);
      b.globalCompositeOperation = "destination-in";
      const f = b.createLinearGradient(0, 0, to * sharp, 0);
      if (timer) { f.addColorStop(from / to, "#000"); f.addColorStop(0.7, "#000b"); } else { f.addColorStop(from / to, "#0000"); f.addColorStop(0.55, "#000a"); } f.addColorStop(0.985, "#000"); f.addColorStop(1, "#0000");
      b.fillStyle = f; b.fillRect(0, -h / 2, to * sharp, h);
      return c;
    });

    // The light it throws on the wall, turned with the hand.
    halo = undefined;
    if (look.halo) {
      const size = Math.min(width, height), { c, g: b } = make(size, size);
      b.translate(size / 2, size / 2);
      const round = b.createConicGradient(0, 0, 0);
      // (It is brightest three minutes ahead and falls off to both sides: on a wall no light ends sharply.)
      for (let m = 0; m <= 50; m += 2) { const k = Math.max(1, look.ray.findIndex((stop) => stop[0] > m)), s = look.ray[k - 1]; round.addColorStop(m / 60, `rgb(${s[1]} ${s[2]} ${s[3]} / ${Math.exp(-m / 13) * ease(clamp((m + 4) / 9)) * look.halo})`); }
      round.addColorStop(56 / 60, "#0000"); round.addColorStop(1, `rgb(255 186 92 / ${ease(4 / 9) * look.halo})`);
      b.fillStyle = round; b.fillRect(-size / 2, -size / 2, size, size);
      b.globalCompositeOperation = "destination-in";
      const far = b.createRadialGradient(0, 0, r * 0.96, 0, 0, size / 2);
      far.addColorStop(0, "#000"); far.addColorStop(0.35, "#0006"); far.addColorStop(1, "#0000"); b.fillStyle = far; b.fillRect(-size / 2, -size / 2, size, size);
      b.globalCompositeOperation = "destination-out"; b.fillStyle = "#000"; disc(b, r * 0.87); b.fill();
      halo = c;
    }
    const shine = make(canvas.width, canvas.height);
    glass = shine.c;
    if (look.glass) {
      const s = shine.g; s.scale(sharp, sharp); s.translate(width / 2, height / 2);
      const f = s.createLinearGradient(-r * 0.5, -r * 0.8, r * 0.1, r * 0.2); f.addColorStop(0, `rgb(255 255 255 / ${look.glass * 1.6})`); f.addColorStop(1, "#fff0");
      s.fillStyle = f; s.beginPath(); s.arc(0, 0, r * 0.855, 0, TURN); s.fill();
      s.globalCompositeOperation = "destination-out"; s.beginPath(); s.arc(r * 0.42, r * 0.62, r * 1.16, 0, TURN); s.fill();
    }
    draw(performance.now());
  }

  // ---- what moves

  /** A hand, or with `lift` only the shade it throws on the face, over which the light then lies. */
  function hand(/** @type {number} */ minute, /** @type {number} */ long, /** @type {number} */ wide, /** @type {number} */ lift = 0) {
    g.save(); g.rotate((minute / 60) * TURN);
    if (lift) { g.shadowColor = look.shade; g.shadowBlur = lift * 1.6 * sharp; g.shadowOffsetX = lift * 0.6 * sharp; g.shadowOffsetY = lift * sharp; }
    const f = g.createLinearGradient(-wide / 2, 0, wide / 2, 0); f.addColorStop(0, look.hand[0]); f.addColorStop(0.5, look.hand[0]); f.addColorStop(0.5, look.hand[1]); f.addColorStop(1, look.hand[1]);
    g.fillStyle = f; g.beginPath(); g.moveTo(-wide / 2, r * 0.13); g.lineTo(-wide * 0.42, -long); g.lineTo(wide * 0.42, -long); g.lineTo(wide / 2, r * 0.13); g.closePath(); g.fill();
    if (!lift) { g.strokeStyle = look.between; g.lineWidth = r * 0.005; g.stroke(); } // (one hand on the other stays two)
    g.restore();
  }
  const letters = (/** @type {string} */ text) => { g.font = `600 ${r * LETTER}px Jost`; return g.measureText(text).width; };
  /** Half of what a label takes of the rim, in minutes. */
  const half = (/** @type {string} */ text) => ((letters(text) / 2 + r * LABEL) / (r * RAIL) / TURN) * 60;
  /** A label in the groove, bent with it, its words upright at the top and at the bottom. */
  function label(/** @type {number} */ minute, /** @type {string} */ text, /** @type {string[]} */ colours, /** @type {string} */ ink) {
    const at = (((minute / 60) * TURN) % TURN + TURN) % TURN - TURN / 4, open = letters(text) / 2 / (r * RAIL), a = at - open, z = at + open, rail = r * RAIL, thick = r * LABEL, shape = new Path2D();
    shape.arc(0, 0, rail + thick, a, z); shape.arc(Math.cos(z) * rail, Math.sin(z) * rail, thick, z, z + TURN / 2);
    shape.arc(0, 0, rail - thick, z, a, true); shape.arc(Math.cos(a) * rail, Math.sin(a) * rail, thick, a + TURN / 2, a + TURN); shape.closePath();
    g.save(); g.shadowColor = look.shade; g.shadowBlur = thick * 0.6 * sharp; g.shadowOffsetX = thick * 0.15 * sharp; g.shadowOffsetY = thick * 0.3 * sharp;
    g.fillStyle = line(g, colours, r); g.fill(shape);
    g.shadowColor = "transparent"; g.strokeStyle = line(g, ["#fff9", "#fff0", "#0003"], r); g.lineWidth = thick * 0.09; g.stroke(shape);
    g.fillStyle = ink; along(g, text, at, r * LETTER);
    g.restore();
  }

  /** What a ray says, at its end: the block could come then, or did. @param {number} ahead @param {boolean} [did] */
  function tell(ahead, did) {
    const n = Math.max(1, Math.round(ahead)), [, a, b, c] = /** @type {number[]} */ (look.ray.findLast((stop) => stop[0] <= ahead)), colour = `rgb(${a} ${b} ${c})`;
    label(ahead, did ? `${n} min` : `in ${n} min?`, [colour, colour], look.bead);
  }
  /** A block has come: the rim lights up from now both ways round, and the wall behind it. @param {number} age ms since */
  function shine(age) {
    const bright = clamp(age / 120) * (1 - ease(clamp((age - 900) / 1300))); if (bright <= 0) return;
    const open = (out(clamp(age / 700)) * TURN) / 2, [, a, b, c] = look.ray[0];
    g.save(); g.globalAlpha = bright; g.shadowColor = `rgb(${a} ${b} ${c})`; g.shadowBlur = r * 0.12 * sharp;
    g.strokeStyle = g.createConicGradient(-TURN / 4, 0, 0); for (const [at, n] of [[0, 0], [0.25, 1], [0.5, 2], [0.75, 1], [1, 0]]) { const [, x, y, z] = look.ray[n]; /** @type {CanvasGradient} */ (g.strokeStyle).addColorStop(at, `rgb(${x} ${y} ${z})`); }
    g.lineWidth = r * 0.1; g.beginPath(); g.arc(0, 0, r * RAIL, -TURN / 4 - open, -TURN / 4 + open); g.stroke();
    g.restore();
    if (halo) for (let n = 0; n < 4; n++) { const size = halo.width; g.save(); g.globalAlpha = bright; g.rotate((n * TURN) / 4); g.drawImage(halo, -size / 2, -size / 2); g.restore(); }
  }

  /** The round plate in the middle, and the minutes on it. @param {number} w @param {boolean} over the wait has ended */
  function plate(w, over) {
    g.save(); g.shadowColor = look.shade; g.shadowBlur = r * 0.09 * sharp; g.shadowOffsetX = r * 0.012 * sharp; g.shadowOffsetY = r * 0.03 * sharp;
    g.fillStyle = line(g, look.rim, r * PLATE); disc(g, r * PLATE); g.fill(); g.restore();
    g.strokeStyle = line(g, look.edge, r * PLATE); g.lineWidth = r * 0.008; disc(g, r * PLATE); g.stroke();
    if (last === undefined) return;
    g.fillStyle = look.mark; g.textAlign = "center"; g.textBaseline = "alphabetic";
    g.font = `600 ${r * 0.36}px Jost`; g.fillText(String(over ? Math.round(w) : Math.floor(w)), 0, r * 0.1); // (a wait that's over is rounded, one still running counted)
    g.font = `600 ${r * 0.088}px Jost`; g.fillText(over ? "min" : unsure ? "min at most" : "min so far", 0, r * 0.215);
  }

  /** Words along the rim, upright, their middle at `at` (radians). */
  function along(/** @type {CanvasRenderingContext2D} */ c, /** @type {string} */ text, /** @type {number} */ at, /** @type {number} */ size) {
    c.font = `600 ${size}px Jost`; c.textAlign = "center"; c.textBaseline = "alphabetic";
    const wide = (/** @type {string} */ part) => c.measureText(part).width, rail = r * RAIL, all = wide(text);
    const way = Math.sin(at) > 0.25 ? -1 : 1; // (below the middle the words run the other way round, or they'd stand on their heads)
    for (let i = 0; i < text.length; i++) {
      const x = wide(text.slice(0, i + 1)) - wide(text[i]) / 2 - all / 2;
      c.save(); c.rotate(at + (way * x) / rail); c.translate(rail, 0); c.rotate((way * TURN) / 4); c.fillText(text[i], 0, size * 0.34); c.restore();
    }
  }

  function draw(/** @type {number} */ t) {
    if (!r) return;
    const time = new Date(now() + more * 60_000), at = timer ? 0 : time.getMinutes() + time.getSeconds() / 60 + time.getMilliseconds() / 60_000, w = waited(), age = t - came.at, back = Math.min(59.9, Math.max(w, came.after * (1 - ease(clamp(age / 700)))));
    const turned = (/** @type {number} */ minute) => (minute / 60) * TURN - TURN / 4;
    g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, canvas.width, canvas.height);
    g.drawImage(body, 0, 0);
    g.setTransform(sharp, 0, 0, sharp, (width / 2) * sharp, (height / 2) * sharp);
    const hands = (/** @type {number} */ lift) => { hand((((time.getHours() % 12) + at / 60) / 12) * 60, r * 0.5, r * 0.062, lift * 0.7); hand(at, r * 0.862, r * 0.042, lift); };
    if (!timer) hands(r * 0.026);
    if (timer) shine(age);
    let on = 0;
    /** @type {[ahead: number, did?: boolean][]} */ const told = [];
    if (look.add) g.globalCompositeOperation = "lighter";
    for (const ray of rays) {
      const ahead = ray.wait - w, left = ray.gone ? 1 - clamp((t - ray.gone) / OUT) : 1;
      if ((ahead > (timer ? AHEAD : FULL) && !ray.own) || (ahead < 0 && !ray.gone)) continue;
      const run = ray.run ?? 0, ran = run ? clamp((t - ray.lit) / run) : 1, lit = calm.matches ? 1 : run ? Number(t > ray.lit) : out(clamp((t - ray.lit) / LIT));
      if (lit <= 0) continue;
      const here = ahead * (1 - (1 - ran) ** 1.6), beam = beams[Math.min(beams.length - 1, Math.max(0, Math.floor(here / 2)))];
      if (held ? held.ray === ray : ray.told && t < ray.lit + run + ray.told && (ran === 1 || !ray.own)) told.push([here, ray.own]);
      // (What it leaves behind while it runs.)
      for (let n = 1; ran < 1 && n < 9; n++) { const tail = here - n * 0.35 * (1 - ran) * Math.min(3, ahead / 5); if (tail < 0) break; g.save(); g.globalAlpha = 0.32 * (1 - n / 9); g.rotate(turned(at + tail)); g.drawImage(beam, 0, -beam.height / sharp / 2, beam.width / sharp, beam.height / sharp); g.restore(); }
      if (!ray.gone) on += lit;
      g.save(); g.globalAlpha = lit * left ** 2 * (held && held.ray !== ray ? 0.25 : 1); g.rotate(turned(at + here));
      // It flares as it gets to its place, under a finger, and as the hand reaches it; lit where it stands, it shoots out from the middle.
      for (let n = held?.ray === ray || (run && t < ray.lit + run + 260) || (ray.gone && t < ray.gone + OUT * 0.3) ? 3 : 1; n; n--) g.drawImage(beam, 0, 0, beam.width * lit, beam.height, 0, -beam.height / sharp / 2, (beam.width * lit) / sharp, beam.height / sharp);
      g.restore();
    }
    if (halo && last !== undefined) { const size = halo.width; g.save(); g.globalAlpha = on / RAYS; g.rotate(turned(at)); g.drawImage(halo, -size / 2, -size / 2); g.restore(); }
    g.globalCompositeOperation = "source-over";
    if (timer && rim && on < 1) { g.fillStyle = look.mark; along(g, rim, TURN / 4, r * LETTER); }
    // (Ten more minutes holds even while the last block isn't known; the grey label and the light don't.)
    if (!timer) {
    g.lineCap = "round"; g.lineWidth = r * 0.03;
    if (last !== undefined) { g.strokeStyle = look.past; g.beginPath(); g.arc(0, 0, r * RAIL, turned(at - back), turned(at)); g.stroke(); }
    g.strokeStyle = look.next; g.beginPath(); g.arc(0, 0, r * RAIL, turned(at), turned(at + 10)); g.stroke();
    }
    if (!timer) hands(0); else { g.fillStyle = look.hand[0]; g.beginPath(); g.roundRect(-r * 0.014, -r * 0.985, r * 0.028, r * 0.115, r * 0.014); g.fill(); const over = t < came.told; plate(over ? came.after : w, over); for (const one of told) tell(...one); }
    if (!timer) { g.save(); g.shadowColor = look.shade; g.shadowBlur = r * 0.03 * sharp; g.shadowOffsetY = r * 0.014 * sharp; g.fillStyle = line(g, look.hub, r * 0.05); disc(g, r * 0.052); g.fill(); g.restore(); }
    if (last !== undefined && !timer) {
      // Two labels can't share one place in the groove: near fifty minutes the grey one stands beside the other.
      const text = w < 1 ? "just now" : `${Math.floor(w)} min ago`, room = half(text) + half(NEXT), near = 60 - back - 10, aside = Math.abs(near) < room ? near - Math.sign(near || 1) * room : 0;
      label(at - back - aside, text, look.pastBead, look.pastInk);
    }
    if (!timer) label(at + 10, NEXT, look.nextBead, look.bead);
    g.setTransform(1, 0, 0, 1, 0, 0); g.drawImage(glass, 0, 0);
  }

  function step(/** @type {number} */ t) {
    frame = 0;
    for (const [name, move] of moves) if (move(t)) moves.delete(name);
    if (held && (t > held.until || held.ray.gone)) held = undefined;
    if (!backing) pass(t);
    if (shown) draw(t);
    if (moves.size || t < came.told || t - came.at < 2300 || held || rays.some((ray) => ray.gone || t < ray.lit + LIT + (ray.run ?? 0) + (ray.told ?? 0))) run();
  }
  const run = () => { frame ||= requestAnimationFrame(step); };
  /** Moves a value to where it goes, and answers when it is there. */
  const move = (/** @type {string} */ name, /** @type {number} */ from, /** @type {number} */ to, /** @type {number} */ ms, /** @type {(t: number) => number} */ curve, /** @type {(value: number) => void} */ set) => new Promise((done) => {
    if (calm.matches) { set(to); run(); return done(0); }
    const t0 = performance.now();
    moves.set(name, (t) => { const p = clamp((t - t0) / ms); set(from + (to - from) * curve(p)); if (p === 1) done(0); return p === 1; });
    run();
  });
  const tick = () => { clearTimeout(beat); beat = window.setTimeout(tick, 1000 - (now() % 1000)); if (document.hidden) return; if (++beats % 60 === 0) mend(); run(); }; // (left on for days, nobody touches it: it looks for itself once a minute)

  // WebKit empties every canvas without a word when its graphics process ends (a tab that waited on a phone): one known dot tells.
  const lost = () => !(/** @type {CanvasRenderingContext2D} */ (body.getContext("2d")).getImageData(Math.round(canvas.width / 2), Math.round(canvas.height / 2), 1, 1).data[3]);
  const mend = () => { if (r && !document.hidden && lost()) build(); };
  for (const seen of ["pointerdown", "keydown", "scrollend"]) addEventListener(seen, mend, { passive: true });
  dark.addEventListener("change", build);
  for (const touch of ["pointerdown", "wheel", "keydown", "touchmove"]) addEventListener(touch, () => { if (opening) { arrive(); run(); } }, { passive: true, capture: true });
  /** A finger or a pointer on a ray: it says when that would be. @param {PointerEvent} e */
  const point = (e) => {
    const box = canvas.getBoundingClientRect(), x = e.clientX - box.left - width / 2, y = e.clientY - box.top - height / 2, far = Math.hypot(x, y) / r, on = ((Math.atan2(x, -y) / TURN) * 60 + 60) % 60, w = waited(), t = performance.now();
    if (!timer || passing || backing || t < came.told || far < PLATE || far > 1.02) { held = undefined; return run(); }
    const off = (/** @type {Ray} */ ray) => Math.abs(ray.wait - w - on), ray = rays.filter((ray) => !ray.gone && t > ray.lit + (ray.run ?? 0)).sort((a, b) => off(a) - off(b))[0];
    held = ray && off(ray) < 3 ? { ray, until: Infinity } : undefined; run();
  };
  for (const kind of /** @type {const} */ (["pointerdown", "pointermove"])) canvas.addEventListener(kind, point);
  for (const kind of /** @type {const} */ (["pointerup", "pointerleave", "pointercancel"])) canvas.addEventListener(kind, () => { if (held?.until === Infinity) held.until = performance.now() + 1500; run(); }); // (a tap is over before it's read)
  new IntersectionObserver(([entry]) => { shown = entry.isIntersecting; if (shown) run(); }, { rootMargin: "100px" }).observe(canvas);
  new ResizeObserver(() => { if (canvas.clientWidth !== width || canvas.clientHeight !== height) build(); }).observe(canvas);
  document.fonts.load("600 20px Jost").then(build);
  document.addEventListener("visibilitychange", () => { mend(); tick(); });
  build(); tick();

  return {
    /** The waits are here, or a block has come. While somebody watches, the rim lights up, and the wait that has ended runs to its place in the new fan. Without a `how` the fan is there at once. @param {number} at when it came, ms @param {Float64Array} all @param {"opening" | "seen"} [how] @returns {number} the minutes waited for it */
    block(at, all, how) {
      const t = performance.now(), seen = how === "seen", on = waited(), after = on - more, still = calm.matches;
      arrive(); moves.clear(); passing = backing = false;
      for (const ray of rays) { ray.wait -= on; ray.gone ||= still ? t - OUT : seen ? t + 500 : t; } // (they stay where they are, and go out)
      last = at; sorted = all; more = 0;
      /** @type {Ray} */ const own = { wait: after + waited(), lit: t, gone: 0, told: SEEN, own: true };
      if (seen) rays.push(own);
      pass(t);
      const near = rays.filter((ray) => !ray.gone && !ray.own && ray.wait - waited() < AHEAD).sort((a, b) => a.wait - b.wait);
      if (seen) send([own], t + 1500);
      else if (how && timer) { send([...new Set([0.7, 0.1, 0.93].map((part) => near[Math.floor(near.length * part)]))].filter(Boolean), t + 100); opening = !still; }
      else arrive();
      if (seen && !still) came = { at: t, after, told: own.lit + (own.run ?? 0) + 700 };
      run(); return after;
    },
    /** Waits on, in thought: the minutes pass, the rays they reach go out for good and the fan thins. Then it opens again, as full as before: whoever has waited ten minutes has them still ahead. @param {number} minutes */
    async wait(minutes) {
      arrive(); backing = false; passing = true;
      await move("more", more, minutes, PASSING, flow, (v) => (more = v)); // (pressed again on the way, only the last one gets past here)
      await new Promise((done) => setTimeout(done, calm.matches ? 0 : BEAT));
      if (!passing || more !== minutes) return;
      passing = false; pass(performance.now(), calm.matches ? 0 : 16); run();
    },
    /** Back to now, among another hundred. */
    async now() { arrive(); passing = false; const from = more; more = 0; choose(); more = from; backing = true; await move("more", from, 0, 900, ease, (v) => (more = v)); backing = false; },
    /** Nothing is known of the blocks any more: it only tells the time. */
    dark() { const t = performance.now(); arrive(); for (const ray of rays) ray.gone ||= t; last = undefined; more = 0; run(); },
    /** Whether a newer block may have come than the one it counts from. @param {boolean} value */
    doubt(value) { if (unsure !== value) { unsure = value; run(); } },
    /** What the rim says once no ray is left ahead. @param {string} words */
    say(words) { if (rim !== words) { rim = words; run(); } },
    /** What it says to who can't see it. */
    name(/** @type {string} */ words) { if (canvas.ariaLabel !== words) canvas.ariaLabel = words; },
    /** Whether minutes pass, onwards or back: the rays are fewer then, or on their way. */
    moving: () => passing || backing,
    /** Minutes from now to where each ray stands. */
    rays: () => rays.filter((ray) => !ray.gone).map((ray) => ray.wait - waited()),
    /** The timer, or with its hands an ordinary clock. @param {boolean} on */
    hands(on) { timer = !on; build(); },
    waited, time: now,
  };
}
