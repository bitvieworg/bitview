// @ts-check
// More of what the waits tell: the longest of each year, a second's chance, every hour of a year, six blocks in a row, and why it stays ten minutes.
import * as waits from "./waits.js";
import { pay } from "./pay.js";
import { $, announce, calm, clamp, colour, drawings, keep, light, minutes, sheet, TURN, whole } from "./draw.js";

const orange = () => colour("--next"), ink = () => colour("--ink"), soft = () => colour("--soft");
const words = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine"], blocks = (/** @type {number} */ n) => `${words[n] ?? n} block${n === 1 ? "" : "s"}`;

/** Each year's longest wait, and how far this one has come. */
function ever() {
  const canvas = $("#ages"), all = waits.longest().map(({ year, minutes }) => ({ year, m: Math.round(minutes) })), LEFT = 50, HEAD = 26, NUMBER = 40, top = Math.round(waits.record()); // (the record's bar ends where its number still fits; the first two years run over the edge)
  const now = () => Math.floor((waits.now() - waits.last()) / 60_000); let shown = -1;
  $("#was-it-ever-stuck p").textContent = `Not since its beginnings. In 2009, when hardly any computers were looking for blocks, whole days went by without one. Since 2011 no wait has lasted longer than ${top} minutes.`;
  $("#since").textContent = "The longest wait of each year, in minutes. The line is the wait you’re in.";
  keep(canvas, () => {
    const [c, w, h] = sheet(canvas), row = (h - HEAD) / all.length, thick = Math.min(14, row * 0.56), x = (/** @type {number} */ m) => LEFT + (m / top) * (w - LEFT - NUMBER);
    c.textBaseline = "middle"; shown = now();
    all.forEach(({ year, m }, i) => {
      const y = HEAD + row * (i + 0.5), over = m > top, loud = i === 0 || m === top, text = over ? `${Math.round(m / 30) / 2} hours` : String(m); // (the two that the words speak of)
      c.fillStyle = loud ? light(60) : soft(); c.globalAlpha = loud ? 1 : 0.38; c.beginPath(); c.roundRect(LEFT, y - thick / 2, (over ? w + 20 : x(m)) - LEFT, thick, thick / 2); c.fill(); c.globalAlpha = 1;
      c.font = `${loud ? 600 : 500} 15px Jost`; c.fillStyle = loud ? ink() : soft(); c.textAlign = "left"; c.fillText(String(year), 0, y); if (!over) return c.fillText(text, x(m) + 8, y);
      c.textAlign = "right"; const wide = c.measureText(text).width; c.fillStyle = colour("--ground"); c.beginPath(); c.roundRect(w - wide - 42, y - 10, wide + 14, 20, 10); c.fill(); c.fillStyle = loud ? ink() : soft(); c.fillText(text, w - 35, y);
    });
    const at = Math.min(w - 1.5, x(shown)), text = shown < 1 ? "now" : `now, ${shown} min`; c.font = "600 15px Jost"; const wide = c.measureText(text).width;
    c.fillStyle = orange(); c.fillRect(at - 1.5, HEAD - 6, 3, h - HEAD + 6); c.fillStyle = ink(); c.textAlign = "left"; c.fillText(text, Math.min(w - wide, Math.max(0, at - wide / 2)), 9);
  });
  return () => { if (now() !== shown) drawings.get(canvas)?.(); };
}

/** As many lamps as a wait has seconds: each second one lights up, and one of them is a block. */
function lamps() {
  const canvas = $("#lamps"), count = Math.round((waits.mean() * 60) / 10) * 10, HIT = Math.floor(count * 0.43), GLOW = 14, FAST = 6; // lamps to a picture at its fastest, so that a block comes within a few seconds; (the orange one, a little off the middle)
  $("#odds").textContent = String(count);
  /** @type {number[]} */ let trail = []; let seconds = 0, found = 0, pace = 1, fast = false, seen = false, timer = 0;
  const tell = () => {
    const left = ` The next second has one chance in ${count}, like every other.`;
    if (found) announce(`A block, after ${found < 60 ? `${found} seconds` : minutes(Math.round(found / 60))}.`);
    $("#lit").textContent = found ? `A block, after ${found < 60 ? `${found} seconds` : minutes(Math.round(found / 60))}. The next one is again anybody’s guess.` : `${seconds < 60 ? `${seconds} second${seconds === 1 ? "" : "s"}` : minutes(Math.floor(seconds / 60))} and no block.${left}`;
  };
  const draw = () => {
    const [c, w, h] = sheet(canvas), across = Math.round(Math.sqrt((count * w) / h)), down = Math.ceil(count / across), step = Math.min(w / across, h / down), r = step * 0.3;
    const spot = (/** @type {number} */ n) => [(n % across) * step + step / 2, Math.floor(n / across) * step + step / 2];
    const dot = (/** @type {number} */ n, /** @type {number} */ size) => { const [x, y] = spot(n); c.beginPath(); c.arc(x, y, size, 0, TURN); c.fill(); };
    c.fillStyle = soft(); c.globalAlpha = 0.32; for (let n = 0; n < count; n++) if (n !== HIT) dot(n, r);
    c.fillStyle = orange(); c.globalAlpha = 1; dot(HIT, r * 1.25);
    c.fillStyle = ink(); trail.forEach((n, i) => { c.globalAlpha = calm.matches ? Number(i === trail.length - 1) : ((i + 1) / trail.length) ** 2; if (n !== HIT) dot(n, r * (i === trail.length - 1 ? 1.45 : 1.1)); }); c.globalAlpha = 1;
    if (found) { const [x, y] = spot(HIT), f = c.createRadialGradient(x, y, 0, x, y, step * 4); f.addColorStop(0, "rgb(255 190 90)"); f.addColorStop(0.25, "rgb(247 147 26 / .75)"); f.addColorStop(1, "rgb(247 147 26 / 0)"); c.fillStyle = f; c.beginPath(); c.arc(x, y, step * 4, 0, TURN); c.fill(); }
  };
  /** One second, or what passes for it. */
  const second = () => {
    timer = 0; if (!seen || document.hidden) return;
    if (found) { found = seconds = 0; trail = []; }
    if (fast) pace = Math.min(FAST, pace + 0.1);
    for (let k = Math.floor(pace); k && !found; k--) { const n = Math.floor(Math.random() * count); trail = [...trail, n].slice(-GLOW); seconds++; if (n === HIT) found = seconds; }
    if (found && fast) press();
    draw(); tell(); next(found ? 6000 : fast ? 1000 / 60 : 1000);
  };
  const next = (/** @type {number} */ ms) => { clearTimeout(timer); timer = window.setTimeout(second, ms); };
  function press() { fast = !fast; pace = 1; $("#fast").textContent = fast ? "One a second" : "Faster"; if (!found) next(0); }
  $("#fast").addEventListener("click", () => { if (found) { found = seconds = 0; trail = []; tell(); } press(); });
  new IntersectionObserver(([entry]) => { seen = entry.isIntersecting; if (seen && !timer) next(1000); }).observe(canvas);
  document.addEventListener("visibilitychange", () => { if (!document.hidden && seen && !timer) next(1000); });
  tell(); keep(canvas, draw);
}

/** Every full hour of the year, heaped by the blocks it brought. */
function hours() {
  const canvas = $("#heaps"), stamps = waits.blocks(), from = Math.ceil(stamps[0] / 3600), to = Math.floor(stamps[stamps.length - 1] / 3600), each = new Uint8Array(to - from), FOOT = 30;
  for (const at of stamps) { const k = Math.floor(at / 3600) - from; if (k >= 0 && k < each.length) each[k]++; }
  const most = Math.max(...each), heaps = Array.from({ length: most + 1 }, (_, n) => each.filter((k) => k === n).length), top = Math.max(...heaps); let picked = 0;
  const hour = (/** @type {number} */ n) => `${whole(n)} hour${n === 1 ? "" : "s"}`;
  $("#alike").textContent = `On average six blocks come in an hour. Here is every hour of the past year, each a dot. ${heaps[0] ? `${hour(heaps[0])} brought none at all` : "Every one brought a block"}, and ${heaps[most] === 1 ? "one" : heaps[most]} brought ${most}.`;
  canvas.ariaValueMin = "0"; canvas.ariaValueMax = String(most);
  const tell = () => { canvas.ariaValueNow = String(picked); canvas.ariaValueText = `${blocks(picked)}: ${hour(heaps[picked])} of ${whole(each.length)}`; $("#heap").textContent = `${canvas.ariaValueText}. Press or slide to see another heap.`; };
  const draw = () => {
    const [c, w, h] = sheet(canvas), wide = w / heaps.length, foot = h - FOOT, pitch = Math.sqrt(((foot - 6) * (wide - 3)) / top), across = Math.max(1, Math.floor((wide - 3) / pitch)), step = Math.min(pitch, (foot - 6) / Math.ceil(top / across));
    c.font = "500 15px Jost"; c.textAlign = "center";
    heaps.forEach((n, k) => {
      const left = k * wide + (wide - across * step) / 2; c.fillStyle = light(clamp((13 - k) / 13) * 60); c.globalAlpha = k === picked ? 1 : 0.62;
      for (let i = 0; i < n; i++) c.fillRect(left + (i % across) * step, foot - 2 - (Math.floor(i / across) + 1) * step, step * 0.74, step * 0.74);
      c.globalAlpha = 1; if (k % (w < 500 ? 3 : 1) === 0 && Math.abs(k - picked) > (w < 500 ? 1 : 0)) { c.fillStyle = soft(); c.fillText(String(k), (k + 0.5) * wide, foot + 20); }
    });
    c.fillStyle = soft(); c.fillRect(0, foot, w, 1.5); c.font = "600 16px Jost"; c.fillStyle = ink(); c.fillText(String(picked), (picked + 0.5) * wide, foot + 20); c.fillRect(picked * wide + 1, foot - 1, wide - 2, 3);
  };
  const pick = (/** @type {number} */ k) => { k = Math.max(0, Math.min(most, k)); if (k !== picked) { picked = k; draw(); tell(); } };
  const point = (/** @type {PointerEvent} */ e) => { const box = canvas.getBoundingClientRect(); pick(Math.floor(((e.clientX - box.left) / box.width) * heaps.length)); };
  canvas.addEventListener("pointerdown", point); canvas.addEventListener("pointermove", point);
  canvas.addEventListener("keydown", (/** @type {KeyboardEvent} */ e) => { const by = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[e.key]; if (by) { e.preventDefault(); pick(picked + by); } });
  tell(); keep(canvas, draw);
}

/** Six blocks in a row, from moments picked by chance. */
function six() {
  const canvas = $("#tracks"), stamps = waits.blocks(), LAST = stamps.length - 7, COUNT = 12;
  /** The first block after a moment. */ const after = (/** @type {number} */ s) => waits.first(stamps, (at) => at > s);
  const span = stamps[LAST] - stamps[0], took = Array.from({ length: 20_000 }, (_, i) => { const s = stamps[0] + ((i + 0.5) / 20_000) * span; return (stamps[after(s) + 5] - s) / 60; }).sort((a, b) => a - b), part = (/** @type {number} */ p) => Math.round(took[Math.floor(took.length * p)]);
  $("#span").textContent = `In the past year, one in ten took less than ${part(0.1)} minutes, and one in ten more than ${part(0.9)}.`;
  /** @type {number[][]} */ let tracks = [];
  const choose = () => { tracks = Array.from({ length: COUNT }, () => { const s = stamps[0] + Math.random() * span, k = after(s); return stamps.slice(k, k + 6).map((at) => (at - s) / 60); }); };
  const draw = () => {
    const [c, w, h] = sheet(canvas), FOOT = 30, END = Math.max(130, ...tracks.map((t) => t[5] + 4)), row = (h - FOOT) / COUNT, thick = row * 0.6, x = (/** @type {number} */ m) => (m / END) * w;
    tracks.forEach((track, i) => track.forEach((at, k) => {
      const from = k ? track[k - 1] : 0, wide = Math.max(1.5, x(at) - x(from) - 2); c.fillStyle = light(at - from); c.beginPath(); c.roundRect(x(from), row * (i + 0.5) - thick / 2, wide, thick, Math.min(4, wide / 2)); c.fill();
    }));
    c.fillStyle = soft(); c.fillRect(0, h - FOOT, w, 1.5); c.font = "600 15px Jost"; c.fillStyle = ink(); c.fillRect(x(60) - 1, 0, 2, h - FOOT);
    for (let m = 0; m < END - 12; m += 30) { c.textAlign = m ? "center" : "left"; c.fillText(m === 60 ? "an hour" : m ? String(m) : "0 min", x(m), h - 9); }
  };
  $("#others").addEventListener("click", () => { choose(); draw(); });
  choose(); keep(canvas, draw);
}

/** Ever more guesses, ever the same wait. */
async function ten() {
  const read = async (/** @type {string} */ name) => /** @type {number[]} */ ((await waits.ask(`series/${name}/year?start=1`)).data);
  const [guesses, seconds] = await Promise.all([read("hashrate_sma_1y"), read("block_interval_avg_1y")]), grown = guesses[guesses.length - 1] / guesses[0];
  const [size, name] = grown >= 1e12 ? [1e12, "trillion"] : [1e9, "billion"], canvas = $("#hill");
  $("#harder").textContent = `The computers that look for blocks make ${Math.round(grown / size)} ${name} times as many guesses a second as in 2010. A block still takes about ten minutes.`;
  $("#why-ten-minutes").hidden = false;
  keep(canvas, () => {
    const [c, w, h] = sheet(canvas), n = guesses.length, wide = w / n, ground = h * 0.56, top = Math.max(...guesses), deep = 62, foot = h - 28, x = (/** @type {number} */ i) => (i + 0.5) * wide;
    c.font = "600 16px Jost"; c.fillStyle = ink(); c.textAlign = "left"; c.fillText("guesses a second", 0, 14); c.fillText("minutes for a block", 0, foot - deep - 12);
    const f = c.createLinearGradient(0, 0, 0, ground); f.addColorStop(0, light(0)); f.addColorStop(1, light(16)); c.fillStyle = f; c.beginPath(); c.moveTo(0, ground);
    guesses.forEach((g, i) => c.lineTo(x(i), ground - (g / top) * (ground - 4))); c.lineTo(w, ground - (guesses[n - 1] / top) * (ground - 4)); c.lineTo(w, ground); c.fill();
    seconds.forEach((s, i) => { const tall = (s / 600) * deep; c.fillStyle = light(10); c.beginPath(); c.roundRect(i * wide + 1.5, foot - tall, wide - 3, tall, 3); c.fill(); });
    c.font = "600 13px Jost"; c.textAlign = "center"; c.fillStyle = "#17181d"; seconds.forEach((s, i) => { if (wide > 19) c.fillText(String(Math.round(s / 60)), x(i), foot - 9); });
    c.font = "500 15px Jost"; c.fillStyle = soft(); for (let i = 0; i < n; i += w < 500 ? 4 : 2) { c.textAlign = i === n - 1 ? "right" : i ? "center" : "left"; c.fillText(String(2010 + i), i === n - 1 ? w - 1 : i ? x(i) : 0, h - 6); }
  });
}

/** @returns what to call after each reading */
export function more() { pay(); const again = ever(); lamps(); hours(); six(); ten().catch(console.warn); return again; }
