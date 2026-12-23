// @ts-check
// One way of moving for the whole screen: each thing on it heads for where it should be, faster the further it is, and can be sent elsewhere at any moment.
const still = matchMedia("(prefers-reduced-motion: reduce)");
/** Gives a call that starts the motion. `step` moves things by the share of the way `part(ms)` gives, and says whether there is more to go. Asked for no motion, that share is all of it.
 * @param {(part: (ms: number) => number) => boolean} step */
export function glide(step) {
  let frame = 0,
    was = 0;
  const run = (/** @type {number} */ now) => {
    const gone = was ? Math.min(50, now - was) : 16;
    was = now;
    frame = step((ms) => (still.matches ? 1 : 1 - Math.exp(-gone / ms))) ? requestAnimationFrame(run) : 0;
    if (!frame) was = 0;
  };
  return () => void (frame ||= requestAnimationFrame(run));
}
