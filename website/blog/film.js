// @ts-check
// A post's film, drawn on its page by its own code (website/blog/<slug>/film.js): no video. It plays once when half of it is in view, waits
// while none is, and stands on its last picture. A press stops it, plays it on, or plays it again. For somebody who
// asked for less motion it stands on its last picture until pressed.
import { served } from "/blog/blog.js";

/**
 * @param {HTMLElement} figure the canvas and the button over it
 * @param {() => Promise<{ film: (c: CanvasRenderingContext2D, read: (id: string) => Promise<number[]>) => Promise<{ seconds: number, draw: (t: number) => void }> }>} load
 */
export function film(figure, load) {
  const canvas = /** @type {HTMLCanvasElement} */ (figure.querySelector("canvas")), button = /** @type {HTMLButtonElement} */ (figure.querySelector("button"));
  const near = new IntersectionObserver(async (seen) => {
    if (!seen.some((s) => s.isIntersecting)) return;
    near.disconnect();
    // (Its series are the chart's, read once for both.)
    // (A film whose numbers can't be read, or no longer hold, leaves no empty box.)
    const { seconds, draw } = await load().then((m) => m.film(/** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d", { alpha: false })), async (id) => (await served(id, 0)).data)).catch((error) => {
      figure.closest(".pictured")?.classList.remove("pictured"), figure.remove();
      throw error;
    });
    let plays = !matchMedia("(prefers-reduced-motion: reduce)").matches, t = plays ? 0 : seconds, inView = false, last = 0, frame = 0;
    const show = () => {
      draw(t), figure.toggleAttribute("data-plays", plays && inView), button.setAttribute("aria-label", plays && inView ? "Stop the film" : "Play the film");
    };
    const step = (/** @type {number} */ now) => {
      // (A page that was asleep goes on where it was.)
      (t = Math.min(seconds, t + Math.min(now - last, 100) / 1000)), (last = now), (plays &&= t < seconds), show(), next();
    };
    const next = () => (frame = plays && inView ? requestAnimationFrame(step) : 0);
    const go = () => { if (!frame) (last = performance.now()), next(); };
    new ResizeObserver(() => {
      const wide = Math.round(canvas.clientWidth * devicePixelRatio);
      if (wide && wide !== canvas.width) (canvas.width = wide), (canvas.height = Math.round(wide * 1.25)), show();
    }).observe(canvas);
    new IntersectionObserver((seen) => {
      const at = /** @type {IntersectionObserverEntry} */ (seen.at(-1));
      (inView = at.intersectionRatio >= 0.5 || (inView && at.isIntersecting)), show(), go();
    }, { threshold: [0, 0.5] }).observe(canvas);
    button.addEventListener("click", () => ((plays = !(plays && inView)), (inView = true), plays && t === seconds && (t = 0), show(), go()));
    show(), (button.hidden = false);
  }, { rootMargin: "50% 0px" });
  near.observe(figure);
}
