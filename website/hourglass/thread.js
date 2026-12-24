// @ts-check
// The sand between the neck and the heap: a strip of thirty pictures that the browser moves by itself, so no script runs
// while it falls. Lengths are hundredths of the glass's picture, as the page's --u.

const thread = /** @type {HTMLElement} */ (document.getElementById("fall"));

/** The stream while the glass runs again from 2009. @param {number} down how far under the neck the heap's top is @param {number} share of the fullest stream: the neck lets sand through by its area @param {boolean} [held] time stands, and the sand with it */
export function run(down, share, held = false) {
  thread.hidden = !share, thread.classList.toggle("held", held);
  if (!held) thread.style.height = `calc(var(--u) * ${down.toFixed(2)})`, thread.style.scale = `${Math.sqrt(Math.min(1, share)).toFixed(3)} 1`;
}
/** Today's, while the glass stands; the page opens on it. @param {number} [down] where the heap's top isn't the still picture's */
export const stand = (down = 10.7) => run(down, 0.25);
