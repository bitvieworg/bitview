// @ts-check
// Both numbers of the glass, for any height of the sand: where they stand, how large, and dark or light, always a whole number in one colour.
// 2009's wide pour falls through the middle, where the number of what exists stands later. Until the pile is there to carry it, that number stands right of the pour; as the pile rises over its place, it sinks into the pile first and then moves to the middle, so that it never crosses the falling sand. Its words go with it all the way.
// Everything follows the sand's height alone: a film that stops or goes back carries the numbers with it.
const el = (/** @type {string} */ id) => /** @type {SVGGraphicsElement} */ (/** @type {unknown} */ (document.getElementById(id)));
const still = matchMedia("(prefers-reduced-motion: reduce)");
const ease = (/** @type {number} */ p) => ((p = Math.min(1, Math.max(0, p))), p * p * (3 - 2 * p)), mix = (/** @type {number} */ a, /** @type {number} */ b, /** @type {number} */ p) => a + (b - a) * p;
const BESIDE = { x: 78, y: 600, scale: 98 / 195 }, PILE = { y: 950, scale: 1 }; // (the figure's units, ten a millimetre; 195 is the number's size in the pile)
const ink = (/** @type {boolean} */ sand) => (sand ? "#1d0800" : ""); // (white reads on sand and on glass, dark only on sand: a number, and the words under it, are dark while there is sand behind all of them. At once, as no shade between can be read on sand)

/** @param {string} left bitcoin still to come @param {string} exist bitcoin that exist @param {number} high the upper sand's top, mm above the neck @param {number} low the pile's edge, mm below the neck @param {number} [year] none: today */
export function place(left, exist, high, low, year) {
  const [number, first, second] = ["exist", "of", "then"].map((id) => /** @type {SVGTextElement} */ (el(id)));
  el("left").textContent = left, number.textContent = exist, second.textContent = year ? `in ${year}` : "exist today";
  el("left").style.fill = ink(high > 58), el("to-come").style.fill = ink(high > 48), el("lower").style.fill = ink(low < 79.5);
  const way = (98 - low) / 36, p = still.matches ? Math.round(ease(way)) : way, down = ease(p / 0.8), across = ease((p - 0.2) / 0.8), size = mix(BESIDE.scale, PILE.scale, ease((p - 0.45) / 0.55)), half = (number.getComputedTextLength() / 2) * size;
  el("lower").setAttribute("transform", `translate(${mix(BESIDE.x + half, 0, across)} ${mix(BESIDE.y, PILE.y, down)})`), el("lower").style.opacity = String(still.matches ? Math.min(1, Math.abs(way - 0.5) * 8) : 1);
  number.setAttribute("transform", `scale(${size})`);
  // (Its words, in one size all the way: "bitcoin" and its year on two lines from the number's left end, on one under its middle as soon as they are no wider than it.)
  const next = first.getComputedTextLength() + 20, wide = next + second.getComputedTextLength(), one = wide <= 2 * half, x = one ? -wide / 2 : -half, y = 70 + 32 * size;
  first.setAttribute("transform", `translate(${x} ${y})`), second.setAttribute("transform", one ? `translate(${x + next} ${y})` : `translate(${x} ${y + 82})`);
}
