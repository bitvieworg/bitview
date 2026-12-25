// @ts-check
// The first screen: how many bitcoins of an age move within a day, and a line of all ages under the thumb. Gold means moves, in the words and in the picture: nine of ten that have just arrived, then one in a field that grows with their age, and none in the last.
import * as coins from "./coins.js";
import { AGES, DAYS, LAST, YOUNG } from "./data.js";
import { $, canvas, clamp, fit, HIDDEN, horizon, strong, whole } from "./drawing.js";

/** @typedef {import("./drawing.js").Drawing} Drawing */
/** @typedef {[number, number]} Odds so many move, of so many */

/** "9 in 10" where most move, "1 in 7" where few do; none at all in a field as wide as the widest. The youngest are drawn as ten coins, so they are always told in tenths. @param {number} chance @param {number} i its age @returns {Odds} */
const odds = (chance, i) => (!chance ? [0, 50_000] : i >= YOUNG && chance < 0.5 ? [1, 1 / chance] : [Math.min(9, Math.round(chance * 10)), 10]);
/** What stands before the numbers come: near them at the oldest age, where the page opens. */
const GUESS = DAYS.map((days, i) => /** @type {Odds} */ (i < YOUNG ? [9, 10] : i < LAST ? [1, days ** 1.2] : [0, 50_000]));
/** Three figures are all an average can say. @param {number} n */
const about = (n) => whole.format(n < 1000 ? n : Number(n.toPrecision(3)));
/** An age as it stands over the coin. @param {number} i */
const nameOf = (i) => AGES[i][1] || "under an hour";
/** What is said of an age: before, in gold, after. @param {Odds} odds @param {number} i @returns {[string, string, string]} */
function words([n, of], i) {
  const day = i >= YOUNG ? " on a typical\u00a0day." : " within a\u00a0day.", age = i ? `untouched for ${AGES[i][1].replace(" ", "\u00a0")}` : "that just moved";
  if (!n) return [`Of the bitcoin ${age}, `, "not one moves", day];
  return [`Of every ${about(of)} bitcoin ${age}, `, `${n}\u00a0move${n > 1 ? "" : "s"}${i ? "" : " again"}`, day];
}

/** Ten coins that touch, in rows of three, four and three: how far each lies from the middle one, along and down. The first of them move, the last stay. */
const TEN = [[0, 0], [1, -1], [-1, 1], [-1, 0], [0, -1], [1, 1], [2, 0], [-1, -1], [0, 1], [1, 0]];
/** The light around a gold coin too small to be seen by itself. @param {CanvasRenderingContext2D} g @param {number} x @param {number} y @param {number} r */
function shine(g, x, y, r) {
  const glow = g.createRadialGradient(x, y, 0, x, y, r);
  glow.addColorStop(0, "#ffe08a"), glow.addColorStop(0.35, "#ffcf5a88"), glow.addColorStop(1, "#ffc83a00"), g.fillStyle = glow, g.fillRect(x - r, y - r, 2 * r, 2 * r);
}
/** The age in days, the size of the coins in front and how far the view leans back, at a place in AGES, between two of them too. @param {Drawing} on @param {Odds[]} all @param {number} at */
function lookOf({ width, height }, all, at) {
  const low = Math.min(LAST - 1, Math.floor(at)), f = at - low, mix = (/** @type {number} */ a, /** @type {number} */ b) => Math.exp(Math.log(a) * (1 - f) + Math.log(b) * f);
  // The rarer, the further the view leans back, so that the coins in front can still be seen as coins.
  const many = mix(all[low][1], all[low + 1][1]), far = 1 + 15 * clamp(Math.log(many / 40) / Math.log(1250), 0, 1);
  const ten = Math.min(width / 4.2, height / (1 + 2 * coins.ROW) / 1.08), size = (/** @type {number} */ i) => (i < YOUNG ? ten : coins.sizeOf(all[i][1], far, width, height));
  return { days: mix(DAYS[low], DAYS[low + 1]), size: mix(size(low), size(low + 1)), far };
}
/** @param {Drawing} on @param {Odds[]} all @param {number} at a place in AGES */
function drawField(on, all, at) {
  const { g, width, height, dots } = on, { days, size: front, far } = lookOf(on, all, at);
  // (No room yet, as in a tab opened behind another: it is drawn when it gets some.)
  if (!front) return;
  // Under a day old there are ten coins and no others; the field comes up around them.
  const full = clamp(at - 1, 0, 1), y = height * (0.5 + (far - 1) * 0.013), near = coins.nearness(y, far, height), size = front * near, x = (width - size * (1 - full)) / 2;
  // How many are gold, and how strong the gold is: it goes out towards the last age.
  const n = all[Math.round(Math.min(1, at))][0], low = Math.min(LAST - 1, Math.floor(at)), gold = clamp(all[low][0] + (all[low + 1][0] - all[low][0]) * (at - low), 0, 1);
  g.clearRect(0, 0, width, height);
  const haze = clamp((far - 1) / 13, 0, 1);
  if (full) g.globalAlpha = full, g.fillStyle = "#0005", g.fillRect(0, 0, width, height), coins.field(g, days, front, x, y, far, haze === 1 ? height * HIDDEN : 0), g.globalAlpha = 1;
  if (haze) horizon(on, haze);
  TEN.forEach(([i, j], k) => {
    if (k && full === 1) return;
    const cx = x + (i + (j & 1 ? 0.5 : 0)) * size, cy = y + j * coins.ROW * size, own = size * 0.985, there = k ? 1 - full : 1;
    if (full < 1) g.globalAlpha = there, coins.coin(g, days, own, cx, cy, (i + 2 * j) & 3);
    if (k < n) {
      // Too small to be seen by itself it shines; large it needs no help.
      const faint = k ? 0 : clamp((56 * dots - size) / (30 * dots), 0, 1);
      if (faint) g.globalAlpha = faint * gold, shine(g, cx, cy, Math.max(size, 15 * dots));
      g.globalAlpha = there * gold, g.save(), g.translate(cx, cy), g.scale(1, near), coins.coin(g, "gold", Math.max(own, 5 * dots), 0, 0, 0, 0), g.restore();
    }
    g.globalAlpha = 1;
  });
}

/** The line's measures at rest, in px on a line HIGH high: its coin and its own thickness. */
const HIGH = 88, COIN = 56, THICK = 6;
/** The line with its one coin, whose middle is at x, in the screen's px. @param {Drawing} on @param {number} pad where the first age is @param {number} x @param {number} days @param {number} risen 0 at rest, 1 held */
function drawLine({ g, width, height, dots, ink }, pad, x, days, risen) {
  const one = height / HIGH, y = height * 0.5, left = pad * dots - (COIN / 2) * one, thick = THICK * one;
  g.clearRect(0, 0, width, height), g.fillStyle = ink;
  for (const [to, there] of [[width - left, 0.25], [x * dots, 0.75]]) g.globalAlpha = there, g.beginPath(), g.roundRect(left, y - thick / 2, to - left, thick, thick / 2), g.fill();
  g.globalAlpha = 1, coins.coin(g, days, (COIN + 24 * risen) * one, x * dots, y, 0, 0.04);
}

/** A finger or a held mouse going sideways over `el`; up and down stays the page's. `down` hears the touch, `move` each place after it has gone 4 px, `up` its end: "tap", "drag", or "cancel" when the page scrolled instead.
 * @param {HTMLElement} el @param {{ down: (e: PointerEvent) => void, move: (x: number) => void, up: (how: "tap" | "drag" | "cancel") => void }} hear */
function sideways(el, { down, move, up }) {
  /** The one finger that counts, and where it came down. @type {{ id: number, x: number } | null} */ let one = null;
  const end = (/** @type {PointerEvent} */ e, /** @type {"tap" | "drag" | "cancel"} */ how) => { if (e.pointerId === one?.id) one = null, up(how); };
  el.onpointerdown = (e) => { if (e.button || one) return; one = { id: e.pointerId, x: e.clientX }, down(e); };
  el.onpointermove = (e) => {
    if (e.pointerId !== one?.id) return;
    // (A mouse let go outside before it was held here.)
    if (!e.buttons) return end(e, "cancel");
    if (!el.hasPointerCapture(e.pointerId)) { if (Math.abs(e.clientX - one.x) < 4) return; el.setPointerCapture(e.pointerId); }
    move(e.clientX);
  };
  el.onpointerup = (e) => end(e, el.hasPointerCapture(e.pointerId) ? "drag" : "tap");
  el.onpointercancel = (e) => end(e, "cancel");
}

/** Sets the first screen going, on a guess until `tell` brings the numbers. */
export function life() {
  const section = $(".life"), sentence = $(".life h1"), age = $(".age"), picture = canvas(".life .picture canvas"), line = canvas(".ages canvas"), input = /** @type {HTMLInputElement} */ ($(".ages input"));
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  // An address can name an age, so that it survives a reload and can be sent. Without one it opens on the oldest that has a gold coin; one step on, it goes out.
  const named = AGES.findIndex(([id]) => id === new URLSearchParams(location.search).get("age"));
  /** What moves of each age. Nothing is said of it before it is told. */ let all = GUESS, told = false;
  // Both of these go one way only, to their goal: the age, and how far the chosen coin has risen (0 at rest, 1 held).
  let at = named < 0 ? LAST - 1 : named, goal = at, risen = 0, held = false;
  /** The age the address names, and the one last said. */ let kept = at, said = -1;
  // Once, when the words have been read, the chosen coin leans towards the next age (at the last, the one before) and back: it can be moved. A hand ends that.
  let lean = 0, leaning = 0, hint = 0, may = true;
  let frame = 0, before = 0;
  /** @type {Drawing} */ let field;
  /** @type {Drawing} */ let row;
  /** On the line, in px: where the first age is, how far apart they are, how much its coin takes at each side; and how wide the age over it is. */ let pad = 0, apart = 0, half = 0, wide = 0;

  /** The coin grows in the hand, and its age stands over it. */
  function drawChosen() {
    const x = pad + (at + lean) * apart, edge = pad - half;
    drawLine(row, pad, x, lookOf(field, all, at + lean).days, risen);
    age.style.transform = `translate(${clamp(x - wide / 2, edge, line.clientWidth - edge - wide)}px, ${8 * (1 - risen)}px)`;
  }
  const put = (/** @type {number} */ i) => { const [a, gold, b] = words(all[i], i); sentence.replaceChildren(a, strong(gold), b); };
  function say() {
    const i = Math.round(at);
    if (i === said) return;
    said = i, age.textContent = nameOf(i), wide = age.offsetWidth;
    if (told) put(i);
  }
  /** The line for the keyboard and for who hears it: where it goes to, never a place it passes. */
  function name() { const i = Math.round(goal); input.value = String(i), input.setAttribute("aria-valuetext", told ? words(all[i], i).join("") : nameOf(i)); }

  function step(/** @type {number} */ now) {
    // (A frame's own time can lie before the touch that asked for it.)
    const part = calm.matches ? 1 : 1 - Math.exp(-Math.max(0, now - before) / 70), to = (/** @type {number} */ from, /** @type {number} */ end) => (Math.abs(end - from) < 0.004 ? end : from + (end - from) * part);
    const was = at;
    before = now, at = to(at, goal), risen = to(risen, held ? 1 : 0);
    if (leaning) { const t = clamp((now - leaning) / 1300, 0, 1); lean = (goal === LAST ? -0.9 : 0.9) * Math.sin(Math.PI * t) ** 2; if (t === 1) leaning = 0; }
    say(), drawChosen();
    // (The coin on the line can rise or lean while the field stands still.)
    if (at !== was) drawField(field, all, at);
    frame = at === goal && risen === (held ? 1 : 0) && !leaning ? 0 : requestAnimationFrame(step);
  }
  const wake = () => { if (!frame) before = performance.now(), frame = requestAnimationFrame(step); };
  const go = (/** @type {number} */ to) => { goal = clamp(to, 0, LAST), name(), wake(); };
  /** Writes the age into the address. */
  function settle() {
    if (goal === kept) return;
    kept = goal;
    const url = new URL(location.href);
    url.searchParams.set("age", AGES[goal][0]), history.replaceState(history.state, "", url);
  }

  const still = () => { clearTimeout(hint), leaning = 0, may = false; };
  // The coin goes where the finger is, once it taps or goes sideways; a drag on the field moves on from where it was. A scroll that begins here changes nothing.
  let from = 0, start = 0, onLine = false;
  const place = (/** @type {number} */ x) => (x - line.getBoundingClientRect().left - pad) / apart;
  sideways(section, {
    down(e) { still(), held = true, at += lean, lean = 0, section.classList.add("held"), from = e.clientX, start = at, onLine = Boolean(/** @type {Element} */ (e.target).closest(".ages")), wake(); },
    move: (x) => go(onLine ? place(x) : start + (x - from) / apart),
    up(how) { held = false, section.classList.remove("held"), go(how === "cancel" ? kept : Math.round(how === "tap" && onLine ? place(from) : goal)), settle(); },
  });
  input.max = String(LAST);
  input.oninput = () => { still(), lean = 0, go(Number(input.value)), settle(); };

  /** The sentence keeps the height of its longest, so that nothing moves under the thumb. */
  function hold() {
    sentence.style.minHeight = "";
    const tallest = Math.max(...AGES.map((_, i) => (put(i), sentence.offsetHeight)));
    sentence.style.minHeight = `${tallest}px`;
  }
  function draw() {
    if (told) hold();
    field = fit(picture), row = fit(line);
    half = ((COIN / 2) * line.clientHeight) / HIGH, pad = parseFloat(getComputedStyle($(".life .said")).paddingLeft) + half, apart = (line.clientWidth - 2 * pad) / LAST;
    said = -1, say(), name(), drawField(field, all, at), drawChosen();
  }
  draw();
  return {
    picture, draw,
    /** The age it opens on, in days. */ opens: DAYS[at],
    /** Every size a drag will pass, cut before it comes, one at a time: the first drag is as smooth as the second. It is drawn where the drag will draw it, so that it already lies on the graphics card, and drawn over before anyone sees it. */
    async ready() {
      for (let i = 0; i <= LAST; i += 0.5) {
        await new Promise((r) => setTimeout(r, 40));
        const { days, size, far } = lookOf(field, all, i);
        if (size) coins.field(field.g, days, size, field.width / 2, field.height / 2, far, 0), drawField(field, all, at);
      }
    },
    /** @param {number[]} usual the chance at each age */ tell(usual) {
      all = usual.map(odds), told = true;
      if (may && !calm.matches) may = false, hint = setTimeout(() => { leaning = performance.now(), wake(); }, 3400);
      draw();
    },
  };
}
