// @ts-check
// A value on its way to another by a spring, a frame at a time: a new one takes over from the last, and with less motion asked for it is there at once.
import { spring } from "/modules/bitview-motion/physics.js";
import { reduced } from "/modules/bitview-motion/reduced.js";

/** One moving thing. The function it gives calls `step` with where the value is, until it's there. */
export function slider() {
  let moving = 0;
  return (/** @type {{ from: number, to: number, duration?: number, rest?: number }} */ { from, to, duration = 520, rest = 0.002 }, /** @type {(at: number) => void} */ step) => {
    cancelAnimationFrame(moving);
    if (reduced() || from === to) return step(to);
    const path = spring({ from, to, duration, rest }), start = performance.now();
    const frame = (/** @type {number} */ now) => {
      const done = path.done(now - start);
      step(done ? to : path.at(now - start));
      if (!done) moving = requestAnimationFrame(frame);
    };
    moving = requestAnimationFrame(frame);
  };
}
/** The buttons of a choice: the one pressed is marked, and its value told. */
export const chosen = (/** @type {HTMLElement} */ choice, /** @type {(value: number) => void} */ tell) => choice.addEventListener("click", ({ target }) => {
  const button = /** @type {HTMLElement} */ (target).closest("button");
  if (!button) return;
  for (const one of choice.querySelectorAll("button")) one.ariaPressed = String(one === button);
  tell(Number(button.value));
});
