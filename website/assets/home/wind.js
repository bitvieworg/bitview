// @ts-check
// Trail's flag in the wind. The page has put a flag on the hill of the price (flag.js); the wind moves that very cloth, from the shape it stands in, and it never comes round to the same again.
/** The cloth as FLAG draws it: how long, how high at the pole (half), where its middle is; and in how many parts it bends. */
const LONG = .66, HIGH = .23, MIDDLE = -.75, PARTS = 18;
const RISES = 4; // seconds until the wind has it
const SVG = "http://www.w3.org/2000/svg";
let flags = 0;
/** @param {import("./living.js").Poster} poster */
export default function flag(poster) {
  const its = /** @type {HTMLElement | null} */ (poster.place.querySelector(".flag")), svg = its?.querySelector("svg"), cloth = svg?.querySelector("path:not(.pole)");
  if (!its || !svg || !cloth) return;
  const still = /** @type {string} */ (cloth.getAttribute("d")), [r, g, b] = (getComputedStyle(cloth).fill.match(/[\d.]+/g) ?? []).map(Number), id = `wind-${flags++}`;
  const fill = document.createElementNS(SVG, "linearGradient"), stops = Array.from({ length: PARTS + 1 }, (_, i) => { const it = document.createElementNS(SVG, "stop"); it.setAttribute("offset", String(i / PARTS)); fill.append(it); return it; });
  for (const [k, v] of Object.entries({ id, gradientUnits: "userSpaceOnUse", x1: 0, y1: MIDDLE, x2: LONG, y2: MIDDLE - .1 })) fill.setAttribute(k, String(v));
  let runs = 0, last = 0, wind = 0, blown = 0, laid = false;
  /** The cloth's colour where it leans by `lean` to the light, on the left. */
  const lit = (/** @type {number} */ lean) => { const k = Math.min(1.22, Math.max(.5, 1 + lean)), white = Math.max(0, k - 1) * 150; return `rgb(${[r, g, b].map((v) => Math.round(Math.min(255, v * k + white))).join(" ")})`; };
  function draw() {
    // How hard it blows: gusts that never fall together the same way twice.
    const gust = .62 + .2 * Math.sin(wind * .43) + .12 * Math.sin(wind * 1.07 + 1) + .06 * Math.sin(wind * 2.3 + 2), rise = Math.min(1, wind / RISES), all = rise * rise * (3 - 2 * rise), force = all * gust;
    let over = "", under = "", x = 0;
    for (let i = 0; i <= PARTS; i++) {
      const s = i / PARTS, free = s * (1.7 - .7 * s), far = 7.4 * s - blown, near = 12.1 * s - blown * 1.63 + 1.3; // (free: held at the pole; two waves run along it, the short one faster)
      const lean = Math.cos(far) + .55 * Math.cos(near), half = HIGH * (1 - s), y = MIDDLE + all * (.13 * (1 - gust) - .02) * s * s, most = force * .062 * free;
      if (i) x += LONG / PARTS * (1 - force * .08 * free * lean * lean); // (what bends towards us is seen shorter)
      const at = (/** @type {number} */ v) => `${x.toFixed(4)} ${(y + v * half + most * (Math.sin(far + .9 * v * (1 - s)) + .42 * Math.sin(near - .7 * v * (1 - s)))).toFixed(4)}`;
      over += `${i ? "L" : "M"}${at(-1)}`; if (i < PARTS) under = `L${at(1)}${under}`;
      stops[i].setAttribute("stop-color", lit(force * -.34 * Math.min(1, free * 1.6) * lean));
    }
    cloth?.setAttribute("d", `${over}${under}Z`);
  }
  /** @param {number} t */
  function step(t) {
    const went = Math.min(50, t - (last || t)) / 1000; last = t; wind += went; blown += went * (3.6 + 1.3 * Math.sin(wind * .43));
    draw(); runs = requestAnimationFrame(step);
  }
  poster.lives(.35, (now) => {
    cancelAnimationFrame(runs); last = 0;
    if (!now) return;
    if (!laid) { laid = true; svg.append(fill); svg.style.overflow = "visible"; svg.style.willChange = "transform"; draw(); /** @type {SVGElement} */ (cloth).style.fill = `url(#${id})`; } // (a layer of its own: else the picture under it is drawn again each frame; on the drawing, as page.js writes its flag's style anew each minute)
    runs = requestAnimationFrame(step);
  });
  poster.signal.addEventListener("abort", () => { fill.remove(); svg.style.willChange = ""; cloth.setAttribute("d", still); /** @type {SVGElement} */ (cloth).style.fill = ""; });
}
