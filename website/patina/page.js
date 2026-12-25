// @ts-check
// Patina: at every age, how likely it is to move that day; then what moved, who stays, and what is left in the end.
// Here: when the numbers are read, what a failed read says, and when a picture is drawn anew.
import { failed } from "/assets/read.js";
import * as coins from "./coins.js";
import { read } from "./data.js";
import { $, canvas, dark, fits, make } from "./drawing.js";
import { life } from "./life.js";
import { afterYears, atRest, born, firstMove, moving, nameplate, untouched, weekends } from "./parts.js";

// ── The pictures ──

/** What draws each picture. @type {Map<Element, () => void>} */ const drawn = new Map();
const redraw = () => { for (const draw of drawn.values()) draw(); };
// Drawn anew when its own size changes, by a turn, a window or the words beside it; Safari's bar changes none.
const sizes = new ResizeObserver((seen) => { for (const { target } of seen) if (!fits(/** @type {HTMLCanvasElement} */ (target))) drawn.get(target)?.(); });
const show = (/** @type {HTMLCanvasElement} */ c, /** @type {() => void} */ draw) => { drawn.set(c, draw), sizes.observe(c); };
const put = (/** @type {string} */ id, /** @type {() => void} */ draw) => { draw(), show(canvas(`#${id} canvas`), draw); };

const first = life();
show(first.picture, first.draw);
put("first-move", firstMove()), put("moving", moving()), put("name", nameplate());

dark.onchange = redraw;
// (Only where Optima is missing does a font come later than the page.)
document.fonts.onloadingdone = redraw;
const struck = coins.bring(first.opens);
struck.soon.then(redraw), struck.all.then(redraw);
// Before anything on the page answers a hand, or is seen again, the coins must still be there, and as fine as the screen it's on now.
for (const moment of ["pageshow", "focus", "visibilitychange", "scrollend", "pointerdown", "keydown"]) addEventListener(moment, () => { if (coins.lost() || !fits(first.picture)) redraw(); }, { capture: true, passive: true });

// ── The numbers ──

/** The day in UTC, as the server counts: a new one brings new numbers. */
const today = () => new Date().toISOString().slice(0, 10);
/** The day the numbers on the page were read, once they all were. */ let day = "";
/** Whether they're being read, and whether somebody has asked for them once more meanwhile. */ let busy = false, again = false;
/** The parts that have had theirs. */ const known = new Set();

/** An empty heading says that the page is reading. @param {Element} part */
const waits = (part) => { part.querySelector("h1, h2")?.replaceChildren(), part.querySelector(".failed")?.remove(); };
/** A part whose numbers never came says so in its own place; without the first screen's there is no page. @param {string} id @param {unknown} error */
function fail(id, error) {
  console.error(id, error);
  if (known.has(id)) return; // (it keeps those it has)
  const part = id === "life" ? document.body : $(`#${id}`), heading = /** @type {Element} */ (part.querySelector("h1, h2"));
  // Asked again while other parts still wait, it reads as soon as they're done.
  const retry = () => { if (busy) again = true, waits(part); else fill(); };
  part.classList.add("unread"), heading.textContent = "No numbers yet", heading.after(make("div", { className: "failed", role: "alert" }, ...failed(error, retry)));
}
/** Reads the numbers and puts them in their places, on opening and again later. */
async function fill() {
  if (busy) return;
  busy = true;
  for (const part of document.querySelectorAll(".unread")) part.classList.remove("unread"), waits(part);
  const now = today(), { usual, all, born: block, week, turned, worth } = read();
  const came = await Promise.all(Object.entries({
    life: usual.then(first.tell),
    born: block.then((b) => put("born", born(b))),
    weekends: week.then((w) => put("weekends", weekends(w))),
    "at-rest": all.then((a) => put("at-rest", atRest(a))),
    "after-15-years": Promise.all([turned, worth]).then((v) => put("after-15-years", afterYears(...v))),
    untouched: Promise.all([all, turned, worth]).then((v) => put("untouched", untouched(...v))),
  }).map(([id, part]) => part.then(() => Boolean(known.add(id)), (error) => (fail(id, error), false))));
  if (came.every(Boolean)) day = now;
  busy = false;
  if (again) again = false, fill();
}
// Seen again on another day, or with the line back, it reads anew. While somebody looks at it nothing changes by itself.
for (const moment of ["pageshow", "focus", "visibilitychange", "online"]) addEventListener(moment, () => { if (!document.hidden && day !== today()) fill(); });

await Promise.all([fill(), struck.all]);
delete document.documentElement.dataset.drawing;
first.ready();
