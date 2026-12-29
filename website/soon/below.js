// @ts-check
// The parts below the timer: a hundred earlier waits side by side, a die that nobody keeps count of, and yesterday as a ring to land on and listen to.
import * as waits from "./waits.js";
import { $, clamp, colour, dark, drawings, figures, keep, light, middle as disc, minutes, play, sheet, TURN, whole } from "./draw.js";
import { more } from "./more.js";
import * as sounds from "./sound.js";

// ---- a hundred waits

/** A hundred waits that got as far as this one: each stands over the minutes it had left. */
/** @type {number[]} */ let ahead = [];
export function fan(/** @type {number[]} */ minutes) { ahead = minutes; drawings.get($("#fan"))?.(); word(); }
/** The last word of the page, made of the same lines: bright where one stands, dimmer between them. */
function word() {
  const svg = $("svg.bitview-word"), END = 45, [, , wide] = svg.getAttribute("viewBox").split(" ").map(Number); if (!ahead.length) return svg.style.removeProperty("fill");
  /** @type {[at: number, strong: number][]} */ const stops = Array.from({ length: END / 3 + 1 }, (_, i) => [i * 3, 0.62]); for (const at of ahead) if (at < END) stops.push([at - 0.18, 0.62], [at, 1], [at + 0.18, 0.62]);
  svg.querySelector("defs")?.remove();
  svg.insertAdjacentHTML("afterbegin", `<defs><linearGradient id="light" gradientUnits="userSpaceOnUse" x1="0" x2="${wide}">${stops.sort((a, b) => a[0] - b[0]).map(([at, strong]) => `<stop offset="${clamp(at / END)}" stop-color="${light(at)}" stop-opacity="${strong}"/>`).join("")}</linearGradient></defs>`);
  svg.style.fill = "url(#light)";
}
function rays() {
  const canvas = $("#fan"), END = 60;
  keep(canvas, () => {
    const [c, w, h] = sheet(canvas), foot = h - 30, x = (/** @type {number} */ at) => 1 + (at / END) * (w - 2);
    for (const at of ahead) {
      if (at > END) continue;
      for (const [wide, strong] of [[9, 0.1], [5, 0.16], [1.6, 0.95]]) {
        const f = c.createLinearGradient(0, 0, 0, foot); f.addColorStop(0, light(at, 0)); f.addColorStop(0.35, light(at, strong * 0.7)); f.addColorStop(1, light(at, strong));
        c.fillStyle = f; c.fillRect(x(at) - wide / 2, 0, wide, foot);
      }
    }
    c.fillStyle = colour("--soft"); c.fillRect(0, foot, w, 1.5);
    c.font = "600 15px Jost"; c.fillStyle = colour("--ink");
    for (const at of [0, 10, 20, 30, 40, 50]) { c.textAlign = at ? "center" : "left"; c.fillText(at ? (at === 50 ? "50 min" : String(at)) : "now", at ? x(at) : 0, h - 8); }
  });
}

// ---- the die

/** The six faces: outward, and the two ways along them. Opposite faces add up to seven. */
/** @type {[number, number[]][]} */ const FACES = [[1, [0, 0, 1]], [6, [0, 0, -1]], [2, [0, 1, 0]], [5, [0, -1, 0]], [3, [1, 0, 0]], [4, [-1, 0, 0]]];
const PIPS = [[], [[0, 0]], [[-1, -1], [1, 1]], [[-1, -1], [0, 0], [1, 1]], [[-1, -1], [1, 1], [-1, 1], [1, -1]], [[-1, -1], [1, 1], [-1, 1], [1, -1], [0, 0]], [[-1, -1], [1, 1], [-1, 1], [1, -1], [-1, 0], [1, 0]]];
const cross = (/** @type {number[]} */ a, /** @type {number[]} */ b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const YAW = 0.5; // how far it is turned to the side
/** How the die lies so that `n` is up, seen from above and a little from the front. */
const LIES = /** @type {Record<number, [number, number]>} */ ({ 1: [0, 0], 6: [Math.PI, 0], 2: [Math.PI / 2, 0], 5: [-Math.PI / 2, 0], 3: [0, -Math.PI / 2], 4: [0, Math.PI / 2] });
const spin = (/** @type {number[]} */ [x, y, z], /** @type {number} */ a, /** @type {number} */ b, /** @type {number} */ yaw) => {
  [x, z] = [x * Math.cos(b) + z * Math.sin(b), -x * Math.sin(b) + z * Math.cos(b)];
  [y, z] = [y * Math.cos(a) - z * Math.sin(a), y * Math.sin(a) + z * Math.cos(a)];
  [x, y] = [x * Math.cos(yaw) - y * Math.sin(yaw), x * Math.sin(yaw) + y * Math.cos(yaw)];
  const tip = 0.62; // the eye leans over it by this much
  return [x, y * Math.cos(tip) - z * Math.sin(tip), y * Math.sin(tip) + z * Math.cos(tip)];
};
/** How it is turned with `n` up so that no six faces the reader from the side. */
const turned = (/** @type {number} */ n) => [0, 1, 2, 3].map((k) => YAW + (k * TURN) / 4).find((yaw) => n === 6 || spin(FACES[1][1], ...LIES[n], yaw)[2] <= 0.02) ?? YAW;
/** @param {CanvasRenderingContext2D} c @param {number} x @param {number} y @param {number} half @param {[number, number]} lie @param {number} yaw @param {boolean} six */
function die(c, x, y, half, [a, b], yaw, six) {
  const night = dark.matches, R = 0.3, put = (/** @type {number[]} */ v) => { const [px, py, pz] = spin(v, a, b, yaw), near = 1 + pz * 0.07; return [x + px * half * near, y + py * half * near]; };
  const base = six ? [255, 160, 48] : night ? [240, 237, 226] : [252, 252, 250], sun = [-0.42, -0.5, 0.76];
  const shade = (/** @type {number} */ k) => `rgb(${base.map((v) => Math.round(v * k)).join(" ")})`;
  // Its body: eight balls at the corners, drawn as one outline.
  const balls = [-1, 1].flatMap((i) => [-1, 1].flatMap((j) => [-1, 1].map((k) => put([i * (1 - R), j * (1 - R), k * (1 - R)])))), outline = new Path2D();
  const sorted = balls.sort((p, q) => p[0] - q[0] || p[1] - q[1]), turn = (/** @type {number[]} */ o, /** @type {number[]} */ p, /** @type {number[]} */ q) => (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0]);
  const side = (/** @type {number[][]} */ points) => { /** @type {number[][]} */ const s = []; for (const p of points) { while (s.length > 1 && turn(s[s.length - 2], s[s.length - 1], p) <= 0) s.pop(); s.push(p); } return s.slice(0, -1); };
  side(sorted).concat(side([...sorted].reverse())).forEach(([px, py], i) => (i ? outline.lineTo(px, py) : outline.moveTo(px, py))); outline.closePath();
  const f = c.createLinearGradient(x - half, y - half * 1.2, x + half * 0.8, y + half * 1.3); f.addColorStop(0, shade(1)); f.addColorStop(0.5, shade(0.86)); f.addColorStop(1, shade(0.5));
  c.fillStyle = c.strokeStyle = f; c.lineJoin = "round"; c.lineWidth = half * R * 2; c.stroke(outline); c.fill(outline);
  for (const [n, out] of FACES) {
    const v = spin(out, a, b, yaw); if (v[2] <= 0.02) continue;
    const u = out[0] ? [0, 1, 0] : [1, 0, 0], w = cross(out, u), at = (/** @type {number} */ i, /** @type {number} */ j, lift = 1) => put([0, 1, 2].map((k) => out[k] * lift + u[k] * i + w[k] * j));
    const bright = 0.52 + 0.5 * Math.max(0, v[0] * sun[0] + v[1] * sun[1] + v[2] * sun[2]), flat = 1 - R * 0.62, round = 0.26;
    c.beginPath();
    for (let k = 0; k < 4; k++) for (let q = 0; q <= 4; q++) { const t = (k + q / 4) * (Math.PI / 2), [ci, cj] = [[1, 1], [-1, 1], [-1, -1], [1, -1]][k], [px, py] = at(ci * (flat - round) + Math.cos(t) * round, cj * (flat - round) + Math.sin(t) * round); if (k + q) c.lineTo(px, py); else c.moveTo(px, py); }
    c.closePath(); c.fillStyle = shade(Math.min(1.02, bright)); c.fill();
    for (const [i, j] of PIPS[n]) {
      c.beginPath(); const wide = n === 1 ? 0.21 : 0.155;
      for (let q = 0; q < 20; q++) { const t = (q / 20) * TURN, [px, py] = at(i * 0.45 + Math.cos(t) * wide, j * 0.45 + Math.sin(t) * wide); if (q) c.lineTo(px, py); else c.moveTo(px, py); }
      c.fillStyle = "#17181d"; c.fill();
    }
  }
}
function dice() {
  const canvas = $("#die");
  let past = [3, 1, 5, 2, 4, 4, 1, 5, 2], up = 2, busy = false, since = 9; // (nine throws that came to no six, the ninth still lying there, so that the question is there at once)
  /** @param {number} p 0 to 1: how far the throw is */
  const draw = (p = 1) => {
    const [c, w, h] = sheet(canvas), half = 52, row = Math.min(38, w / 9), small = row * 0.36, x = w / 2, floor = h - half * 1.95;
    past.slice(-9).forEach((n, i) => { c.globalAlpha = p === 1 && i === 8 ? 1 : 0.55; flat(c, x + (i - 4) * row, small + 2, small, n); }); c.globalAlpha = 1; // (the one that lies there is the last of them)
    const back = 1 - p, far = back ** 1.6, hop = Math.abs(Math.sin(p * p * Math.PI * 2.5)) * back * 60, left = x - far * (w * 0.62), n = up, [a, b] = LIES[n];
    c.save(); c.translate(left + half * 0.25, floor + half * 0.95); c.scale(1, 0.36); const shadow = c.createRadialGradient(0, 0, half * 0.5, 0, 0, half * 1.9); shadow.addColorStop(0, dark.matches ? "#000" : "#26304a77"); shadow.addColorStop(1, "#0000"); c.globalAlpha = 1 - hop / 160; c.fillStyle = shadow; c.fillRect(-half * 2, -half * 2, half * 4, half * 4); c.restore();
    die(c, left, floor - hop, half, [a + far * 9, b - far * 7], turned(n) - far * 3, up === 6 && p === 1);
  };
  /** A throw that is over, small and from above. */
  function flat(/** @type {CanvasRenderingContext2D} */ c, /** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ half, /** @type {number} */ n) {
    c.fillStyle = n === 6 ? "#ff9d2e" : dark.matches ? "#e4e1d5" : "#fff"; c.beginPath(); c.roundRect(x - half, y - half, half * 2, half * 2, half * 0.42); c.fill(); if (!dark.matches) { c.strokeStyle = "#14161b40"; c.lineWidth = 1; c.stroke(); } // (white on a ground that's nearly white)
    c.fillStyle = "#17181d"; for (const [i, j] of PIPS[n]) { c.beginPath(); c.arc(x + i * half * 0.52, y + j * half * 0.52, half * 0.18, 0, TURN); c.fill(); }
  }
  const roll = async () => {
    if (busy) return;
    busy = true;
    up = 1 + Math.floor(Math.random() * 6);
    await play(1100, (p) => p < 1 && draw(p));
    past.push(up); draw();
    since = up === 6 ? 0 : since + 1;
    $("#threw").textContent = up === 6 ? "A six! It had one chance in six, and so has the next." : `A ${["", "one", "two", "three", "four", "five"][up]}. No six in ${since === 1 ? "one throw" : `${since} throws`}, and the next still has one chance in six.`;
    $("#throw").textContent = "Throw again"; busy = false;
  };
  $("#throw").addEventListener("click", roll); canvas.addEventListener("click", roll);
  keep(canvas, () => draw());
}

// ---- yesterday, a ring to land on and to listen to

const ROUND = 24; // seconds for a day of sound
/** Yesterday by the visitor's own clock, and its waits, the two that reach over its ends included. */
function yesterday() {
  const now = new Date(), hour = (/** @type {number} */ h, days = -1) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + days, h).getTime() / 1000, from = hour(0), end = hour(0, 0);
  // (Just after midnight the day's last wait is still going on.)
  const ends = [...waits.blocks(), Date.now() / 1000], a = ends.findIndex((s) => s >= from), z = ends.findIndex((s) => s >= end);
  const arcs = ends.slice(a, z + 1).map((s, i) => ({ start: ends[a - 1 + i], end: s, long: (s - ends[a - 1 + i]) / 60 }));
  return { from, end, arcs, blocks: z - a, name: now.toDateString(), hours: /** @type {[string, number][]} */ ([["midnight", from], ["6", hour(6)], ["noon", hour(12)], ["18", hour(18)]]) };
}
function ring() {
  const canvas = $("#day"), listen = $("#listen");
  let day = yesterday();
  /** @type {number | undefined} */ let here; /** @type {number[]} */ let tries = [];
  const angle = (/** @type {number} */ s) => ((s - day.from) / (day.end - day.from)) * TURN - TURN / 4, at = (/** @type {number} */ s) => day.arcs.find((arc) => arc.start <= s && s < arc.end);
  /** @param {number} p how far the ball has fallen  @param {number} [heard] the moment the sound is at */
  const draw = (p = 1, heard) => {
    const [c, w, h] = sheet(canvas), r = Math.min(w, h) / 2 - 25, now = heard ?? here, inside = now === undefined ? undefined : at(now), pale = dark.matches ? "#fffdf6" : "#14161b";
    c.translate(w / 2, h / 2); c.fillStyle = disc(colour("--ground")); c.beginPath(); c.arc(0, 0, r, 0, TURN); c.fill();
    for (const arc of day.arcs) {
      const s = angle(Math.max(day.from, arc.start)), e = angle(Math.min(day.end, arc.end)), slit = Math.min(0.0045, (e - s) * 0.3);
      c.globalAlpha = inside && arc !== inside ? 0.28 : 1; c.fillStyle = light(arc.long);
      c.beginPath(); c.arc(0, 0, r, s + slit, e - slit); c.arc(0, 0, r * 0.64, e - slit, s + slit, true); c.closePath(); c.fill();
    }
    c.globalAlpha = 1; c.textAlign = "center"; c.textBaseline = "middle"; c.fillStyle = colour("--soft"); c.font = "500 15px Jost";
    for (const [text, s] of day.hours) c.fillText(text, Math.cos(angle(s)) * (r + 14), Math.sin(angle(s)) * (r + 14));
    const middle = (/** @type {string} */ large, /** @type {number} */ size, /** @type {string[]} */ ...small) => {
      const step = Math.max(18, r * 0.13), top = -(small.length * step) / 2;
      c.fillStyle = colour("--ink"); c.font = `600 ${size}px Jost`; c.fillText(large, 0, top);
      c.font = `500 ${Math.max(14, r * 0.092)}px Jost`; small.forEach((text, i) => c.fillText(text, 0, top + size * 0.5 + step * (i + 0.6)));
    };
    if (heard !== undefined) {
      c.save(); c.rotate(angle(heard)); c.shadowColor = "#0008"; c.shadowBlur = 10; c.fillStyle = pale; c.beginPath(); c.roundRect(r * 0.62, -r * 0.012, r * 0.4, r * 0.024, r * 0.012); c.fill(); c.restore();
      const n = day.arcs.filter((arc) => arc.end <= heard).length;
      middle(`${String(new Date(heard * 1000).getHours()).padStart(2, "0")}:00`, r * 0.2, `${n} block${n === 1 ? "" : "s"}`);
    } else if (inside && here !== undefined) {
      const t = angle(here), gone = Math.round((here - inside.start) / 60), all = Math.max(gone, Math.round(inside.long));
      c.save(); c.globalAlpha = p; c.shadowColor = "#0008"; c.shadowBlur = 14; c.shadowOffsetY = 6; c.fillStyle = pale; c.beginPath(); c.arc(Math.cos(t) * r * 0.82, Math.sin(t) * r * 0.82 - (1 - p) * 60, r * 0.065, 0, TURN); c.fill(); c.restore();
      middle(String(all), r * 0.27, `minute${all === 1 ? "" : "s"} in all:`, `${gone} gone, ${all - gone} to come`);
    } else middle("Yesterday", r * 0.17, "orange: short waits", "violet: long waits");
  };
  const go = (/** @type {number} */ s) => {
    quiet();
    here = Math.min(day.end - 1, Math.max(day.from, s));
    tries.push(/** @type {typeof day.arcs[0]} */ (at(here)).long);
    const mean = (/** @type {number[]} */ all) => Math.round(all.reduce((x, y) => x + y, 0) / all.length);
    $("#tries").textContent = tries.length === 1 ? "Try a few more." : `Your ${tries.length} waits lasted ${minutes(mean(tries))} on average. All of yesterday’s: ${mean(day.arcs.map((arc) => arc.long))}.`;
    play(350, draw);
  };
  const turn = () => day.end - day.from;
  $("#in").addEventListener("click", () => go(day.from + Math.random() * turn()));
  canvas.addEventListener("click", (/** @type {MouseEvent} */ event) => { const box = canvas.getBoundingClientRect(), t = Math.atan2(event.clientY - box.top - box.height / 2, event.clientX - box.left - box.width / 2) + TURN / 4; go(day.from + (((t + TURN) % TURN) / TURN) * turn()); });

  /** The day in sound, a click for each block, only once somebody asks. @type {AudioContext | undefined} */ let sound;
  const quiet = () => { if (!sound) return; sounds.end(sound); sound = undefined; listen.textContent = "Hear the day"; draw(); };
  listen.addEventListener("click", () => {
    if (sound) return quiet();
    listen.style.minWidth = `${listen.offsetWidth}px`; listen.textContent = "Stop";
    const mine = (sound = sounds.start(true)), t0 = mine.currentTime + 0.1, fast = turn() / ROUND;
    for (const { end } of day.arcs) {
      if (end >= day.end) continue;
      const tone = mine.createOscillator(), loud = mine.createGain(), t = t0 + (end - day.from) / fast;
      tone.frequency.setValueAtTime(1500, t); tone.frequency.exponentialRampToValueAtTime(700, t + 0.03); tone.connect(loud).connect(mine.destination);
      loud.gain.setValueAtTime(0.3, t); loud.gain.exponentialRampToValueAtTime(0.001, t + 0.07); tone.start(t); tone.stop(t + 0.08);
    }
    const follow = () => { if (sound !== mine) return; const s = day.from + Math.max(0, mine.currentTime - t0) * fast; if (s >= day.end) return quiet(); draw(1, s); requestAnimationFrame(follow); };
    follow();
  });
  // Out of sight, by scrolling or by leaving the page, it ends: its button is gone with it.
  new IntersectionObserver(([entry]) => entry.isIntersecting || quiet()).observe(canvas);

  const half = Math.round(waits.met() / 2), first = [...$("#tries").childNodes];
  const tell = () => { const usual = Math.round(waits.count() / 365); figures("#walk", Math.round(waits.mean()), day.blocks, usual, half * 2, half, half); figures("#that", day.blocks, usual); $("#tries").replaceChildren(...first); };
  tell();
  keep(canvas, () => draw());
  document.addEventListener("visibilitychange", () => document.hidden && quiet());
  /** Left open past midnight: another day, once the blocks have been read anew. */
  return () => { if (new Date().toDateString() !== day.name) { quiet(); day = yesterday(); here = undefined; tries = []; tell(); draw(); } };
}

// ---- the year's long waits

/** Everything below the first screen. @returns what to call once the waits are read; that returns what to call after each reading */
export function below(/** @type {import("./pay.js").Bell} */ bell) {
  $("#listen").hidden = $("#click").hidden = !bell.audible;
  dice(); const rest = more(bell);
  const all = () => drawings.forEach((draw) => draw());
  document.fonts.load("600 20px Jost").then(all);
  dark.addEventListener("change", () => { all(); word(); });
  // (WebKit can empty every canvas without a word: the middle of the ring's disc tells.)
  const lost = () => { const c = $("#day"); return c.clientWidth > 0 && !c.getContext("2d").getImageData(c.width >> 1, c.height >> 1, 1, 1).data[3]; };
  const mend = () => { if (!document.hidden && lost()) all(); };
  document.addEventListener("visibilitychange", mend); for (const seen of ["pointerdown", "scrollend"]) addEventListener(seen, mend, { passive: true });
  return () => {
    const left = (/** @type {number} */ from) => Math.round((1 - waits.reached(from + 10) / waits.reached(from)) * 100), fresh = left(0), old = left(30);
    figures("#same", fresh, `${fresh === old ? "again " : ""}${old}`); figures("#year", whole(waits.count()), Math.round(waits.mean()));
    rays(); const day = ring(), again = rest();
    return () => { day(); again(); };
  };
}
