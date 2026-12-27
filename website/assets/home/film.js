// @ts-check
// A film of the part that moves lies on its picture and begins with the very moment the picture shows; the rest is the picture's own. New frames of a picture: a line here and its file.
import { over, rest } from "./living.js";
/** The film of a picture has its name (films/NAME.bin). The picture's size and the film's part of it (x, y, width, height), both in the picture's points; `edge`: the film's own outline, where it isn't a box. @typedef {{ size: number[], box: number[], edge?: string }} Film */
const SAND = { size: [800, 1200], box: [296, 384, 208, 304] };
/** Never's is its water, from the row where it begins, as narrow as the streaks allow: they lie flat, so its width is made up on the screen. */
const water = (/** @type {number} */ w, /** @type {number} */ h, /** @type {number} */ top) => ({ size: [w, h], box: [0, top, w, h - top] });
/** @type {Record<string, Film>} */
const FILMS = {
  "hourglass-tall-light": SAND, "hourglass-tall-dark": SAND, "hourglass-tall-light-sharp": SAND, "hourglass-tall-dark-sharp": SAND,
  "never-gap-tall": water(1040, 1612, 706), "never-gap": water(2072, 980, 430), "never-tall": water(960, 1440, 794),
};

/** @param {import("./living.js").Poster} poster @param {Film} [its] */
export default function film(poster, its = FILMS[poster.name]) {
  if (!its) return;
  /** @type {HTMLVideoElement | null} */ let shown = null;
  let moves = false, frame = /** @type {HTMLElement | null} */ (null);
  // (Laid once the page rests: a browser stops the page for up to 0.2 s as a film begins.)
  // (Whole before it plays: it never stops for a slow line, nor asks again each time round. Asked for the first time it would move.)
  const whole = () => fetch(import.meta.resolve(`/assets/home/films/${poster.name}.bin`), /** @type {any} */ ({ priority: "low" })).then(async (r) => { if (!r.ok) throw new Error(`${poster.name}'s film: ${r.status}`); return new Blob([await r.arrayBuffer()], { type: "video/mp4" }); });
  /** @type {Promise<Blob | null> | null} */ let bytes = null;
  async function play() {
    if (!shown) {
      const all = await (bytes ??= whole().catch(() => (bytes = null))); await rest(); // (one that didn't come is asked for the next time it would move)
      if (!all || shown || !moves) return;
      const it = document.createElement("video");
      it.muted = it.playsInline = it.loop = it.disableRemotePlayback = true; it.src = URL.createObjectURL(all); it.style.cssText = `object-fit:fill;opacity:0;transition:opacity .7s linear${its.edge ? `;clip-path:${its.edge}` : ""}`;
      it.requestVideoFrameCallback(() => { it.style.opacity = "1"; });
      shown = it; frame = over(poster, its.size, its.box, it);
    }
    // (In Low Power Mode Safari starts no film: the picture goes on standing.)
    shown.play().catch((e) => { if (e.name === "NotAllowedError") away(); });
  }
  function away() { if (shown) URL.revokeObjectURL(shown.src); frame?.remove(); shown = frame = null; }
  poster.lives(.15, (now) => { moves = now; now ? play() : shown?.pause(); });
  poster.signal.addEventListener("abort", () => { if (shown) URL.revokeObjectURL(shown.src); }); // (else each round of the top kept one more film)
  // (A page the browser keeps has its films emptied, and they would lie black on their pictures.)
  addEventListener("pagehide", away, { signal: poster.signal }); addEventListener("pageshow", (e) => { if (e.persisted && moves) play(); }, { signal: poster.signal });
}
