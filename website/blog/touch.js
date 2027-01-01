// @ts-check
// Pictures of a post that answer a finger, drawn by the post's own code (website/blog/<slug>/pictures.js): one of a row of
// things is picked, a year or a month, where a finger slides or a mouse is, or by the arrow keys, and stays picked. Each stands still
// in the page's HTML until it is drawn, and is drawn only while it's in view. For somebody who asked for less motion nothing in it
// moves by itself.

/**
 * A picture: `n` things to pick from (0: none, it follows the finger alone), `at` the one it rests on.
 * @typedef {object} Picture
 * @property {number} n @property {number} at @property {string} what what is picked from, "Year"
 * @property {(at: number) => string} says what is picked, in words, for who can't see it
 * @property {(c: CanvasRenderingContext2D, at: number, t: number, s: number, where: [number, number]) => boolean} draw the picture, 1080 wide: t its clock, s the seconds since this was picked, where the finger was last; whether it moves on
 */

/** @param {HTMLElement} figure its still, and its picture's name in data-touch @param {() => Promise<{ pictures: Record<string, Picture> }>} load its post's code */
export function touch(figure, load) {
  const near = new IntersectionObserver(async (seen) => {
    if (!seen.some((s) => s.isIntersecting)) return;
    near.disconnect();
    const { n, at: rest, what, says, draw } = (await load()).pictures[figure.dataset.touch ?? ""], still = /** @type {HTMLImageElement} */ (figure.querySelector("img")), tall = Number(still.getAttribute("height")) / Number(still.getAttribute("width"));
    const canvas = Object.assign(document.createElement("canvas"), { ariaHidden: "true" }), c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d", { alpha: false })), calm = matchMedia("(prefers-reduced-motion: reduce)");
    // (For the keyboard and a screen reader: unseen, over the picture, which takes the finger itself.)
    const range = n ? Object.assign(document.createElement("input"), { type: "range", max: String(n - 1), ariaLabel: what }) : null;
    let at = rest, t = 1, s = 9, rests = 0, last = 0, frame = 0, inView = false, where = /** @type {[number, number]} */ ([540, 1080 * tall]);
    const show = () => {
      const k = canvas.width / 1080;
      c.setTransform(k, 0, 0, k, 0, 0);
      return draw(c, at, t, calm.matches ? 9 : s, where) && !calm.matches;
    };
    const step = (/** @type {number} */ now) => {
      const by = Math.min(now - last, 100) / 1000;
      (t += by), (s += by), (last = now), (frame = show() && inView && t < rests ? requestAnimationFrame(step) : 0);
    };
    /** It moves for a while from now on, then rests: never beside somebody who reads. */
    const go = () => {
      rests = t + 6;
      if (!frame && inView) (last = performance.now()), (frame = requestAnimationFrame(step));
    };
    const pick = (/** @type {number} */ to) => {
      if (to === at) return;
      (at = to), (s = 0), go();
      if (range) (range.valueAsNumber = at), (range.ariaValueText = says(at));
    };
    const finger = (/** @type {PointerEvent} */ e) => {
      const box = canvas.getBoundingClientRect(), x = (e.clientX - box.left) / box.width;
      where = [x * 1080, ((e.clientY - box.top) / box.width) * 1080];
      // (The row stands between margins of a twentieth; past its ends, the last one stays.)
      if (n) pick(Math.max(0, Math.min(n - 1, Math.floor(((x - 0.05) / 0.9) * n))));
      else if (e.type === "pointerup") s = 0;
      go();
    };
    // (A finger that slides sideways is the picture's, one that goes up or down is the page's: touch-action, style.css. Until
    // it has gone a little to one side it may be either, so it picks only then, or as it's lifted from a tap.)
    let from = [0, 0];
    canvas.addEventListener("pointerdown", (e) => void (from = [e.clientX, e.clientY])), canvas.addEventListener("pointerup", finger);
    canvas.addEventListener("pointermove", (e) => {
      const aside = Math.abs(e.clientX - from[0]);
      if (e.pointerType === "mouse" || (aside > 6 && aside > Math.abs(e.clientY - from[1]))) (from = [Infinity, 0]), finger(e);
    });
    range?.addEventListener("input", () => pick(range.valueAsNumber));
    if (range) (range.valueAsNumber = at), (range.ariaValueText = says(at)), figure.append(range);
    still.after(canvas);
    new ResizeObserver(() => {
      const wide = Math.round(canvas.clientWidth * devicePixelRatio);
      if (wide && wide !== canvas.width) (canvas.width = wide), (canvas.height = Math.round(wide * tall)), show();
    }).observe(canvas);
    new IntersectionObserver((seen) => ((inView = /** @type {IntersectionObserverEntry} */ (seen.at(-1)).isIntersecting), inView && go()), { threshold: [0, 0.5] }).observe(canvas);
  }, { rootMargin: "50%" });
  near.observe(figure);
}
