// @ts-check
// The timer: an eclipse that gains a ray a minute (sun.js), its minutes in the middle.
// With hands it's an ordinary clock (the whole screen, left on): the same eclipse, its rays standing from the minute of the last block to the minute hand.
import { calm, clamp, colour, dark, TURN } from "./draw.js";
import { sun, TIP } from "./sun.js";

const SEEN = 3400, BACK = 900, GROW = 1200; // ms the middle says how long the wait was that has just ended; how long the light takes to go, or to come as the page opens; and how long a new minute's ray takes to grow
// The clock's, in half its size: how much of it the eclipse takes, where its four figures and the words round it stand, their letters, and how long and wide its hands are.
const ECLIPSE = 0.86, FIGURES = 0.845, WORDS = 0.945, LETTER = 0.078, HOUR = [0.46, 0.042], MINUTE = [ECLIPSE * TIP, 0.026];
const DISC = 0.36, AIR = 0.02; // how much of it the disc takes, or more where larger letters need it, and what stays free round them there
const WALK = 8; // px it leaves free, as page.js moves it a little from minute to minute
const NEXT = "10 more min";

const ease = (/** @type {number} */ t) => (t < 0.5 ? 4 * t ** 3 : 1 - 4 * (1 - t) ** 3), out = (/** @type {number} */ t) => 1 - (1 - t) ** 3;
/** The angle of a minute, from the top. */
const turned = (/** @type {number} */ minute) => (minute / 60) * TURN - TURN / 4;

/** @param {HTMLElement} box a canvas, and over it the words of its middle  @param {{ now?: () => number }} [set] */
export function dial(box, { now = Date.now } = {}) {
  const canvas = /** @type {HTMLCanvasElement} */ (box.querySelector("canvas")), middle = /** @type {HTMLElement} */ (box.querySelector("p"));
  const g = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  let sharp = 1, width = 0, height = 0, r = 0, begin = DISC;
  /** @type {ReturnType<typeof sun>} */ let shining;
  /** @type {number | undefined} */ let last; // when the last block came, ms
  let came = { at: -1e9, after: 0 }, over = false, end = 0; // when a block came while somebody watched, and after how many minutes; whether the middle still says so
  let unsure = false; // a newer block may have come: then the wait is at most as long as it says
  let timer = true, shown = true, dim = false; // whether it has no hands; whether any of it is on the screen; whether the clock is dimmed for the night, and so on a dark ground
  let part = 1; // how much of the light is there: it comes when the page opens
  let late = 0, counted = 0, told = ""; // how far the newest ray still has to grow, -1 to 0; the whole minutes it shows; and what its middle says
  let frame = 0, beat = 0, beats = 0;
  /** @type {Map<string, (t: number) => boolean>} */ const moves = new Map();

  const waited = () => (last === undefined ? 0 : Math.max(0, (now() - last) / 60_000));

  /** How far the words reach from the middle, of half its size. */
  const reach = () => {
    if (!timer) return 0;
    const middleAt = box.getBoundingClientRect().top + height / 2, far = [...middle.children].map((line) => { const { width: wide, top, bottom } = line.getBoundingClientRect(); return Math.hypot(wide / 2, Math.max(middleAt - top, bottom - middleAt)); });
    return Math.max(0, ...far) / r;
  };
  /** What stands still, drawn once for a size and a light. */
  function build() {
    sharp = devicePixelRatio; width = canvas.clientWidth; height = canvas.clientHeight; const room = Math.min(width, height) / 2; r = timer ? room : room - WALK;
    if (!r) return;
    canvas.width = 0; canvas.width = Math.round(width * sharp); canvas.height = Math.round(height * sharp);
    shining = sun(width, height, sharp, timer ? 1 : (ECLIPSE * r) / room, getComputedStyle(canvas).getPropertyValue("--ground"), dim || dark.matches, (begin = Math.min(0.7, Math.max(DISC, reach() + AIR)))); draw(performance.now());
  }

  // ---- what moves

  /** How far the light of a wait that has just ended is gone, and how much brighter all of it is as the block comes. */
  const ended = (/** @type {number} */ age) => ({ left: 1 - ease(clamp((age - 500) / BACK)), flare: clamp(age / 120) * (1 - ease(clamp((age - 900) / 1300))) });
  function draw(/** @type {number} */ t) {
    if (!r) return;
    g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, canvas.width, canvas.height);
    g.setTransform(sharp, 0, 0, sharp, (width / 2) * sharp, (height / 2) * sharp);
    const { left, flare } = ended(t - came.at), known = last !== undefined;
    const minutes = over ? Math.round(came.after) * left : Math.max(0, counted * part + late), light = over ? 1 : known ? part : 0; // (a wait that's over is rounded, one still running counted)
    if (timer) { tell(); return shining.draw(g, minutes, light, flare); }
    const time = new Date(now()), at = time.getMinutes() + time.getSeconds() / 60 + time.getMilliseconds() / 60_000;
    shining.draw(g, minutes, light, flare, ((at - (over ? came.after : waited())) / 60) * TURN);
    hands((((time.getHours() % 12) + at / 60) / 12) * 60, at);
  }
  /** What stands in the disc: the minutes, and what they are. */
  function tell() {
    const after = Math.round(came.after), words = last === undefined ? [] : over ? [...(after ? [] : ["<span>under</span>"]), `<b>${after || 1}</b>`, "<span>min, then</span>", "<span>it came</span>"] : [`<b>${counted}</b>`, ...(unsure ? ["<span>min at most</span>"] : ["<span>min since the</span>", "<span>last block</span>"])], text = words.join("");
    if (told !== text) middle.innerHTML = told = text;
  }
  function hands(/** @type {number} */ hour, /** @type {number} */ at) {
    const { ink, disc } = shining;
    g.fillStyle = ink; g.textAlign = "center"; g.textBaseline = "alphabetic"; g.font = `600 ${r * 0.095}px Jost`;
    for (const [text, x, y] of /** @type {[string, number, number][]} */ ([["12", 0, -1], ["3", 1, 0], ["6", 0, 1], ["9", -1, 0]])) g.fillText(text, x * r * FIGURES, y * r * FIGURES + r * 0.034);
    g.lineCap = "round";
    for (const [minute, [long, wide]] of /** @type {const} */ ([[hour, HOUR], [at, MINUTE]])) for (const [colour, more] of /** @type {const} */ ([[disc, 0.018], [ink, 0]])) { // (edged with the disc's colour: on the light, and one on the other, each stays itself)
      g.strokeStyle = colour; g.lineWidth = r * (wide + more); g.beginPath(); g.moveTo(0, 0); g.lineTo(Math.cos(turned(minute)) * r * long, Math.sin(turned(minute)) * r * long); g.stroke();
    }
    // The words round it: ten minutes on from now, always, even while the last block isn't known; and when that one came, or beside the others where they'd share one place.
    const w = waited(), text = w < 1 ? "just now" : `${Math.floor(w)} min ago`, long = half(NEXT), short = half(text), known = last !== undefined;
    g.strokeStyle = colour("--next"); g.lineWidth = r * 0.014; g.beginPath(); g.arc(0, 0, r * WORDS, turned(at + (known ? Math.max(0, short - w) : 0)), turned(at + 10 - long)); g.stroke();
    along(NEXT, at + 10); if (known) along(text, at + Math.max(60 - w, 10 + long + short));
  }
  /** Half of what words take of the round, with some air, in minutes. */
  const half = (/** @type {string} */ text) => { g.font = `600 ${r * LETTER}px Jost`; return (((g.measureText(text).width / 2 / r + 0.04) / WORDS) / TURN) * 60; };
  /** Words round the clock, upright, their middle at a minute. */
  function along(/** @type {string} */ text, /** @type {number} */ minute) {
    g.font = `600 ${r * LETTER}px Jost`; g.fillStyle = shining.ink; g.textAlign = "center";
    const wide = (/** @type {string} */ part) => g.measureText(part).width, all = wide(text), at = turned(minute), way = Math.sin(at) > 0.25 ? -1 : 1; // (below the middle they run the other way round, or they'd stand on their heads)
    for (let i = 0; i < text.length; i++) {
      const x = wide(text.slice(0, i + 1)) - wide(text[i]) / 2 - all / 2;
      g.save(); g.rotate(at + (way * x) / (r * WORDS)); g.translate(r * WORDS, 0); g.rotate((way * TURN) / 4); g.fillText(text[i], 0, r * LETTER * 0.34); g.restore();
    }
  }

  function step(/** @type {number} */ t) {
    frame = 0;
    for (const [name, move] of moves) if (move(t)) moves.delete(name);
    if (shown) draw(t);
    if (moves.size || t - came.at < 2300) run();
  }
  const run = () => { frame ||= requestAnimationFrame(step); };
  /** Moves a value to where it goes. */
  const move = (/** @type {string} */ name, /** @type {number} */ from, /** @type {number} */ to, /** @type {number} */ ms, /** @type {(t: number) => number} */ curve, /** @type {(value: number) => void} */ set) => {
    const t0 = performance.now();
    if (calm.matches) set(to); else moves.set(name, (t) => { const p = clamp((t - t0) / ms); set(from + (to - from) * curve(p)); return p === 1; });
    run();
  };
  const still = () => { moves.clear(); late = 0; clearTimeout(end); over = false; };
  /** A minute more: its ray grows, seen or not at once. Between two minutes the timer stands still and nothing is drawn; the clock's hands go on. */
  const grow = () => { const n = Math.floor(waited()); if (n === counted + 1 && shown) move("late", -1, 0, GROW, out, (v) => (late = v)); else if (n !== counted || !timer) run(); counted = n; };
  const tick = () => { clearTimeout(beat); beat = window.setTimeout(tick, 1000 - (now() % 1000)); if (document.hidden) return; if (++beats % 60 === 0) mend(); grow(); }; // (left on for days, nobody touches it: it looks for itself once a minute)

  // WebKit empties every canvas without a word when its graphics process ends (a tab that waited on a phone): one known dot tells.
  const lost = () => !(/** @type {CanvasRenderingContext2D} */ (shining.still.getContext("2d")).getImageData(shining.still.width >> 1, shining.still.height >> 1, 1, 1).data[3]);
  const mend = () => { if (r && !document.hidden && lost()) build(); };
  for (const seen of ["pointerdown", "keydown", "scrollend"]) addEventListener(seen, mend, { passive: true });
  dark.addEventListener("change", build);
  new IntersectionObserver(([entry]) => { shown = entry.isIntersecting; if (shown) run(); }, { rootMargin: "100px" }).observe(canvas);
  const sized = new ResizeObserver(() => { if (canvas.clientWidth !== width || canvas.clientHeight !== height || (r && reach() > begin)) build(); });
  sized.observe(canvas); sized.observe(middle);
  document.fonts.load("600 20px Jost").then(run); // (the clock's figures)
  document.addEventListener("visibilitychange", () => { mend(); tick(); });
  build(); tick();

  return {
    /** The last block is known, or a new one has come. While somebody watches, all of it flares up and the rays go (under reduced motion they're gone at once); as the page opens, they come. Without a `how` it is there at once. @param {number} at when it came, ms @param {"opening" | "seen"} [how] @returns {number} the minutes waited for it */
    block(at, how) {
      const t = performance.now(), after = waited();
      still(); part = 1; last = at; counted = Math.floor(waited());
      over = how === "seen"; came = { at: over && !calm.matches ? t : -1e9, after };
      if (over) end = window.setTimeout(() => { over = false; run(); }, SEEN);
      if (how === "opening") move("part", 0, 1, BACK, ease, (v) => (part = v));
      run(); return after;
    },
    /** Nothing is known of the blocks any more: it only tells the time. */
    dark() { still(); came.at = -1e9; last = undefined; counted = 0; run(); },
    /** Whether a newer block may have come than the one it counts from. @param {boolean} value */
    doubt(value) { if (unsure !== value) { unsure = value; run(); } },
    /** What it says to who can't see it. */
    name(/** @type {string} */ words) { if (canvas.ariaLabel !== words) canvas.ariaLabel = words; },
    /** The timer, or with its hands an ordinary clock. @param {boolean} on */
    hands(on) { timer = !on; dim &&= on; build(); },
    /** Dark for the night, whatever the device's own mode. @param {boolean} on */
    night(on) { if (dim !== on) { dim = on; build(); } },
    waited, time: now,
  };
}
