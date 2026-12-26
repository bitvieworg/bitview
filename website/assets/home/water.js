// @ts-check
// Never's water: a film of it lies on the water of the picture and begins with the very moment the picture shows. The ball and the sky are the picture's own.
import { over } from "./living.js";
/** Each picture's size, and the row where its water begins. The film is as narrow as the streaks allow: they lie flat, so its width is made up on the screen. @type {Record<string, [number, number, number]>} */
const PICTURES = { "never-gap-tall": [1040, 1612, 706], "never-gap": [2072, 980, 430], "never-tall": [960, 1440, 794] };

/** @param {import("./living.js").Poster} poster */
export default function water(poster) {
  if (!PICTURES[poster.name]) return;
  const [w, h, top] = PICTURES[poster.name];
  /** @type {HTMLVideoElement | null} */ let film = null;
  let moves = false, frame = /** @type {HTMLElement | null} */ (null);
  // (Whole before it plays: it never stops for a slow line, nor asks again each time round. Asked for the first time it would move.)
  const whole = () => fetch(import.meta.resolve(`/assets/home/films/${poster.name}.bin`), /** @type {any} */ ({ priority: "low" })).then(async (r) => { if (!r.ok) throw new Error(`the water's film: ${r.status}`); return new Blob([await r.arrayBuffer()], { type: "video/mp4" }); });
  /** @type {Promise<Blob> | null} */ let bytes = null;
  async function play() {
    if (!film) {
      const url = URL.createObjectURL(await (bytes ??= whole())), it = document.createElement("video");
      if (film || !moves) return URL.revokeObjectURL(url);
      it.muted = it.playsInline = it.loop = it.disableRemotePlayback = true; it.src = url; it.style.cssText = "object-fit:fill;opacity:0;transition:opacity .7s linear";
      it.requestVideoFrameCallback(() => { it.style.opacity = "1"; });
      film = it; frame = over(poster, [w, h], [0, top, w, h - top], it);
    }
    // (In Low Power Mode Safari starts no film: the picture goes on standing.)
    film.play().catch((e) => { if (e.name === "NotAllowedError") away(); });
  }
  function away() { if (film) URL.revokeObjectURL(film.src); frame?.remove(); film = frame = null; }
  poster.lives(.15, (now) => { moves = now; now ? play() : film?.pause(); });
  // (A page the browser keeps has its films emptied, and they would lie black on their pictures.)
  addEventListener("pagehide", away); addEventListener("pageshow", (e) => { if (e.persisted && moves) play(); });
}
