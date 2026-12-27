// @ts-check
// Miners' harbour. The next block hangs on the crane, uncoloured, for nobody has found it yet; now and then it is taken up, and another comes down. Under it the light on the water (a film).
// The box is one: three painted faces in the picture's own perspective (CSS 3D), so it turns and rises as a solid thing does. The browser moves it without the page: no picture is drawn again.
import { over, sheet } from "./living.js";
import film from "./film.js";
import cuts from "./harbour.json" with { type: "json" };
/** Metres, in the hook's own directions: x along the box, y across it, z up. @typedef {[number, number, number]} Point */
/** @typedef {{ from: Point, u: Point, v: Point, paint: string }} Face its corner, its two sides, and a picture or a colour */
const [LONG, WIDE, HIGH] = [2.45, 1, 1.05], IRON = "rgb(6 5 8)", IRON_UNDER = "rgb(9 6 7)";
/** What of a box one sees from below and from the left: its end, its side, and unless told not to its underside. @param {Point} size @param {Point} at @param {string[]} paint @returns {Face[]} */
const box = ([a, b, c], [x, y, z], [end, side, under]) => [
  { from: [x - a / 2, y + b / 2, z + c / 2], u: [0, -b, 0], v: [0, 0, -c], paint: end }, { from: [x - a / 2, y - b / 2, z + c / 2], u: [a, 0, 0], v: [0, 0, -c], paint: side },
  ...(under ? [{ from: /** @type {Point} */ ([x - a / 2, y - b / 2, z - c / 2]), u: /** @type {Point} */ ([a, 0, 0]), v: /** @type {Point} */ ([0, b, 0]), paint: under }] : []),
];
const pairs = (/** @type {number} */ x, /** @type {number} */ y) => [[-x, -y], [-x, y], [x, -y], [x, y]];
const LOAD = [
  ...box([LONG, WIDE, HIGH], [0, 0, 0], ["end", "side", "under"]), ...box([2.4, .9, .14], [0, 0, .78], [IRON, IRON, IRON_UNDER]), ...box([.7, .5, .3], [0, 0, 1], [IRON, IRON]),
  ...pairs(1.12, .42).flatMap(([x, y]) => box([.07, .07, .26], [x, y, .6], [IRON, IRON])), ...pairs(.3, .2).flatMap(([x, y]) => box([.028, .028, 9], [x, y, 5.6], [IRON, IRON])),
];
const UP = 5.4, ROUND = 48000; // how far up it is out of the picture, metres; from one block to the next, ms

/** @param {import("./living.js").Poster} poster */
export default async function harbour(poster) {
  const cut = /** @type {Record<string, any>} */ (cuts)[poster.name];
  if (!cut) return;
  if (cut.water) film(poster, cut.water);
  const { size, eye, unit, world, sky } = cut, [W, H] = size;
  /** @type {Animation[]} */ let moves = [];
  let on = false, asked = false;
  const div = (/** @type {string} */ css, /** @type {HTMLElement[]} */ ...inside) => { const it = document.createElement("div"); it.style.cssText = `position:absolute;transform-origin:0 0;transform-style:preserve-3d;${css}`; it.append(...inside); return it; };
  async function hang() {
    const paint = Object.fromEntries(await Promise.all(["end", "side", "under", "sky"].map(async (name) => [name, await sheet(`${poster.name}-${name}.webp`)])));
    if (poster.signal.aborted) return;
    /** Each a little larger than it is, on an edge that ends in nothing: so no light shows where two meet, and none has steps. */
    const face = (/** @type {Face} */ { from, u, v, paint: its }) => {
      const a = Math.hypot(...u) * unit, b = Math.hypot(...v) * unit, m = cut.edge, n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], long = Math.hypot(...n), at = (/** @type {number[]} */ p, /** @type {number} */ k) => p.map((q) => q * k).join();
      const it = div(`left:${-m}px;top:${-m}px;transform-origin:${m}px ${m}px;width:${a + 2 * m}px;height:${b + 2 * m}px;transform:matrix3d(${at(u, unit / a)},0,${at(v, unit / b)},0,${at(n, 1 / long)},0,${at(from, unit)},1);${paint[its] ? "" : `box-sizing:border-box;padding:${m / 2}px;background:${its} content-box`}`);
      if (paint[its]) { paint[its].style.cssText = "display:block;width:100%;height:100%"; it.append(paint[its]); }
      return it;
    };
    const load = div("", ...LOAD.map(face)), swings = div("", load), hook = div("", swings), scene = div(`width:${W}px;height:${H}px;perspective:${eye[2]}px;perspective-origin:${eye[0]}px ${eye[1]}px;transform-style:flat`, div(`transform:matrix3d(${world.join()})`, hook)), all = div("transform-style:flat;overflow:hidden");
    paint.sky.style.cssText = `position:absolute;left:${sky[0]}px;top:${sky[1]}px;width:${sky[2]}px;height:${sky[3]}px`; scene.prepend(paint.sky); all.append(scene);
    // (Not "over": what lies there grow.js copies as a picture. This one stands for the picture's own box, which a tapped card shows again.)
    over(poster, size, [0, 0, W, H], all, (k) => { scene.style.transform = `scale(${k})`; }).className = "lives";
    const turn = -14, z = (/** @type {number} */ m) => `translateZ(${m * unit}px)`, run = (/** @type {HTMLElement} */ it, /** @type {Keyframe[]} */ frames, /** @type {number} */ duration, iterations = Infinity) => it.animate(frames, { duration, iterations });
    load.style.transform = `rotateZ(${turn}deg)`;
    const sway = (/** @type {HTMLElement} */ it, /** @type {(k: number) => string} */ how, /** @type {number} */ ms) => run(it, [0, 1, 0, -1, 0].map((k, i) => ({ transform: how(k), easing: i % 2 ? "cubic-bezier(.47,0,.745,.715)" : "cubic-bezier(.39,.575,.565,1)" })), ms);
    moves = [
      run(all, [{ opacity: 0 }, { opacity: 1 }], 500, 1),
      run(hook, [{ transform: z(0) }, { transform: z(0), offset: .22, easing: "cubic-bezier(.5,0,.8,.7)" }, { transform: z(UP), offset: .42 }, { transform: z(UP), offset: .5, easing: "cubic-bezier(.12,.45,.3,1)" }, { transform: z(0), offset: .8 }, { transform: z(0) }], ROUND),
      sway(swings, (k) => `translateX(${k * .045 * unit}px)`, 6300), sway(load, (k) => `rotateZ(${turn + k * 1.1}deg)`, 9700),
    ];
    if (!on) moves.forEach((it) => it.pause());
  }
  // (Back from its page the picture shrinks to its place with the box as it was drawn: so the round begins anew.)
  addEventListener("pageshow", (e) => { if (e.persisted) for (const it of moves.slice(1)) it.currentTime = 0; }, { signal: poster.signal });
  poster.lives(.15, (now) => { on = now; if (now && !asked) { asked = true; hang(); } else moves.forEach((it) => (it.playState === "finished" ? 0 : now ? it.play() : it.pause())); });
}
