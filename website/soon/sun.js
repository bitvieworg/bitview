// @ts-check
// The timer's picture: an eclipse that gains a ray a minute. Each stands where the minute hand would, counted from the last block at the top, in its own minute's colour, the same as in every picture below; the newest is the brightest. Past an hour the next ones stand between them.
// The light round the disc is always whole, however short the wait. In the first minute it's a fine crown, as nothing is counted yet; it melts into plain light as the first ray grows, so that every line is a minute.
import { light as shade, middle as centre, TURN } from "./draw.js";

/** Where the rays end, in half the picture's size. */ export const TIP = 0.91;
const HAIRS = 210; // the crown's
const SOFT = 4; // the wide glow is drawn so many times smaller: nobody sees it, and it costs a fraction
const UP = -TURN / 4;
/** The light round the disc on a light ground, paler and yellower outwards: orange thinned out turns to grey there. */
const gold = (/** @type {number} */ part, /** @type {number} */ strong) => { const p = Math.min(1, part * 1.8); return `rgb(255 ${Math.round(172 + 48 * p)} ${Math.round(30 + 90 * p)} / ${strong})`; };
const LAPS = [0, 0.5, 0.25, 0.75]; // where the rays of each hour stand between those of the first, in minutes

/** The same hairs in every crown. */
const chance = (/** @type {number} */ n) => { const x = Math.sin(n * 127.1 + 311.7) * 43758.5453; return x - Math.floor(x); };

/** @param {number} width @param {number} height @param {number} sharp the screen's pixels to one of the page's @param {number} share how much of the room it takes @param {string} ground the page's @param {boolean} night whether that is dark @param {number} begin where the rays begin, at the disc's edge, in half the picture's size */
export function sun(width, height, sharp, share, ground, night, begin) {
  const r = (Math.min(width, height) / 2) * share, from = r * begin, tip = r * TIP, ink = night ? "#f4f1e8" : "#14161b", middle = centre(ground, night);
  const light = (/** @type {number} */ at, alpha = 1) => shade(at, alpha, night);
  const layer = (/** @type {number} */ scale) => {
    const canvas = Object.assign(document.createElement("canvas"), { width: Math.ceil(width * scale), height: Math.ceil(height * scale) }), c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
    c.setTransform(scale, 0, 0, scale, (width / 2) * scale, (height / 2) * scale); return { canvas, c, scale };
  };
  const lay = (/** @type {CanvasRenderingContext2D} */ g, /** @type {HTMLCanvasElement} */ canvas) => g.drawImage(canvas, -width / 2, -height / 2, width, height);
  const disc = (/** @type {CanvasRenderingContext2D} */ c, /** @type {number} */ radius) => { c.beginPath(); c.arc(0, 0, radius, 0, TURN); };
  /** From the disc's edge outwards. */
  const outwards = (/** @type {CanvasRenderingContext2D} */ c, /** @type {number} */ end, /** @type {(part: number) => string} */ colour) => { const f = c.createRadialGradient(0, 0, from, 0, 0, end); for (let i = 0; i <= 12; i++) f.addColorStop(i / 12, colour(i / 12)); return f; };
  /** A ray at an angle: `wide` at the disc, `narrow` of that at its end. */
  function ray(/** @type {Path2D} */ path, /** @type {number} */ at, /** @type {number} */ wide, /** @type {number} */ end, /** @type {number} */ narrow) {
    const x = Math.cos(at), y = Math.sin(at), u = (-y * wide) / 2, v = (x * wide) / 2;
    path.moveTo(x * from + u, y * from + v); path.lineTo(x * end + u * narrow, y * end + v * narrow); path.lineTo(x * end - u * narrow, y * end - v * narrow); path.lineTo(x * from - u, y * from - v); path.closePath();
  }
  /** Rays with the light round them, dying away outwards, in a colour, or in black to be given one (tint). (A canvas shadow is measured in its own pixels.) */
  function shine(/** @type {{ c: CanvasRenderingContext2D, scale: number }} */ { c, scale }, /** @type {Path2D} */ path, /** @type {number} */ end, /** @type {number} */ strong, /** @type {number} */ tail, /** @type {number} */ glow, times = 1, tone = (/** @type {number} */ alpha) => `rgb(0 0 0 / ${alpha})`) {
    c.fillStyle = outwards(c, end, (part) => tone(strong * (1 - part) ** tail)); c.shadowColor = tone(1); c.shadowBlur = glow * r * scale;
    const aside = scale < sharp ? 2 * width : 0; c.save(); c.translate(-aside, 0); c.shadowOffsetX = aside * scale; // (of the small layers only the glow is wanted: their rays, drawn out of sight, would show their pixels)
    for (let i = 0; i < times; i++) c.fill(path);
    c.restore();
  }
  /** Gives what is drawn its colour. */
  function tint(/** @type {CanvasRenderingContext2D} */ c, /** @type {CanvasGradient} */ colours, how = "source-in") { c.globalCompositeOperation = /** @type {GlobalCompositeOperation} */ (how); c.shadowColor = "transparent"; c.fillStyle = colours; c.fillRect(-width / 2, -height / 2, width, height); c.globalCompositeOperation = "source-over"; }

  /** The minutes' colours, clockwise; beyond the newest the first one's, so that the glow of the ray at the top stays gold on both sides. (From half a minute on: the 60th ray is at the top, and one colour.) */
  function hours(/** @type {CanvasRenderingContext2D} */ c, /** @type {number} */ minutes) {
    const f = c.createConicGradient(UP + TURN / 120, 0, 0), end = Math.min(60, minutes + 2), tone = (/** @type {number} */ m) => light(night ? m : m + 3); // (the first gold is too pale on a light ground)
    for (let i = 0; i <= 24; i++) f.addColorStop(((i / 24) * end) / 60, tone(0.5 + (i / 24) * end)); if (end < 57) for (const at of [0.955, 1]) f.addColorStop(at, tone(0));
    return f;
  }

  // What stands still: the light round the disc, its edge, and the crown.
  const still = layer(sharp), crown = layer(sharp), fine = layer(sharp), wide = layer(sharp / SOFT);
  if (!night) { const f = still.c.createRadialGradient(0, 0, from, 0, 0, r); for (let i = 0; i <= 16; i++) f.addColorStop(i / 16, `rgb(255 252 243 / ${0.95 * Math.cos(((i / 16) * TURN) / 4) ** 2.4})`); still.c.fillStyle = f; disc(still.c, r); still.c.fill(); }
  still.c.fillStyle = outwards(still.c, r, (part) => (night ? light(part * 6, 0.42 * (1 - part) ** 2.4) : gold(part, 0.6 * (1 - part) ** 2.1))); disc(still.c, r); still.c.fill();
  still.c.fillStyle = middle; disc(still.c, from); still.c.fill();
  for (let band = 0; band < 3; band++) {
    const path = new Path2D(), end = r * (begin + 0.55);
    for (let k = band; k < HAIRS; k += 3) ray(path, ((k + 0.8 * chance(k)) / HAIRS) * TURN, r * (0.004 + 0.004 * chance(k + 500)), r * (begin + 0.08 + 0.45 * chance(k * 3 + 9) ** 2.2), 0.25);
    shine(crown, path, end, 0.16 + 0.14 * band, 1, 0.03); shine(crown, path, end, 0.3, 1, 0.1, 2);
  }
  tint(crown.c, outwards(crown.c, tip, (part) => light(part * 3)));
  const halo = outwards(still.c, r * 0.9, (part) => (night ? light(part * 5, 0.8 * (1 - part) ** 2.6) : gold(part, 0.6 * (1 - part) ** 2.4)));
  // Where the minutes to come will stand: a clock's sixty marks, every fifth a longer one, so that the first few rays are seen as minutes and not as a sign that something loads.
  still.c.strokeStyle = ink;
  for (let m = 1; m <= 60; m++) {
    const x = Math.cos(UP + (m / 60) * TURN), y = Math.sin(UP + (m / 60) * TURN), five = m % 5 === 0, inner = tip * (five ? 0.945 : 0.97);
    still.c.globalAlpha = five ? 0.75 : 0.42; still.c.lineWidth = r * (five ? 0.013 : 0.009); still.c.beginPath(); still.c.moveTo(x * inner, y * inner); still.c.lineTo(x * tip, y * tip); still.c.stroke();
  }

  let drawn = -1;
  /** The rays of so many minutes; between two whole numbers the newest is still growing. */
  function rays(/** @type {number} */ minutes) {
    if (drawn === minutes) return; drawn = minutes;
    const many = Math.ceil(minutes), thick = r * (many > 60 ? 0.017 : 0.026), old = new Path2D(), later = new Path2D(), last = new Path2D(), core = new Path2D(), end = from + (tip - from) * (minutes - many + 1), place = (/** @type {number} */ m) => UP + ((m + LAPS[Math.floor((m - 1) / 60) % 4]) / 60) * TURN;
    for (const { c } of [fine, wide]) c.clearRect(-width / 2, -height / 2, width, height);
    if (!many) return;
    for (let m = 1; m < many; m++) ray(m > 60 ? later : old, place(m), thick * 0.9, tip, 0.5);
    ray(last, place(many), thick, end, 0.6); ray(core, place(many), thick * 0.45, end, 0.6);
    const burn = (/** @type {Path2D} */ path, /** @type {number} */ times, /** @type {((alpha: number) => string) | undefined} */ tone = undefined) => { shine(fine, path, tip, 1, 0.12, 0.014, times, tone); shine(wide, path, tip, 0.55, 1, 0.1, 2, tone); shine(wide, path, tip, 0.5, 0.9, 0.26, 2, tone); };
    burn(old, 1); if (many <= 60) burn(last, 2);
    for (const { c } of [fine, wide]) tint(c, hours(c, minutes));
    if (many > 60) { const long = (/** @type {number} */ alpha) => light(60, alpha); burn(later, 1, long); burn(last, 2, long); } // (those of a second hour stay the colour of its 60th minute: a long wait looks long)
    for (const { c } of [fine, wide]) { tint(c, outwards(c, tip, (part) => light(0, (night ? 0.7 : 0.4) * (1 - part) ** 3)), "source-atop"); } // (gold where they begin)
    if (night) { fine.c.fillStyle = outwards(fine.c, tip, (part) => `rgb(255 248 235 / ${0.85 - 0.35 * part})`); fine.c.fill(core); }
  }

  return {
    still: still.canvas, ink, disc: middle,
    /** @param {CanvasRenderingContext2D} g its middle at 0, 0 @param {number} minutes so many rays @param {number} there how much of its light, 0 to 1 @param {number} flare how much brighter, as a block comes: 0 to 1 @param {number} start where the last block stands, from the top @param {number} shown how many of the rays are drawn: none for Home's picture, whose light is that of a wait being counted */
    draw(g, minutes, there, flare, start = 0, shown = minutes) {
      rays(shown);
      g.save(); g.globalAlpha = 0.3 + 0.7 * there; lay(g, still.canvas);
      if (night) g.globalCompositeOperation = "lighter";
      g.beginPath(); g.rect(-width / 2, -height / 2, width, height); g.arc(0, 0, from, 0, TURN, true); g.clip("evenodd");
      const add = (/** @type {{ canvas: HTMLCanvasElement }} */ { canvas }, /** @type {number} */ strong) => { if (strong > 0) { g.globalAlpha = Math.min(1, strong); lay(g, canvas); } };
      const glow = (/** @type {number} */ strong) => { if (strong > 0) { g.globalAlpha = Math.min(1, strong); g.fillStyle = halo; g.fillRect(-width / 2, -height / 2, width, height); } };
      add(still, flare); add(crown, flare); glow(flare);
      add(crown, there * (1 - minutes)); glow(there * Math.min(1, minutes)); g.rotate(start); add(wide, there * (night ? 0.4 : 1));
      g.globalCompositeOperation = "source-over"; add(fine, there); g.restore();
      g.lineWidth = r * 0.012; g.strokeStyle = light(0, 0.3 + 0.7 * there); disc(g, from); g.stroke();
    },
  };
}
