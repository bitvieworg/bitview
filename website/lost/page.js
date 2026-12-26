// @ts-check
// The picture is of the twenty-two cases there on December 24, 2026, for three shapes of the screen, by night and by day (the page's <picture> says which one is shown), and each made twice: in the hall as it is, and in the hall of 2011, clean and lit, which fades out as the years pass.
// Every case that left lies in a sheet as two pieces: itself, whole, and the shadow it throws. Put on the picture in their order they make any count, and
// any moment between two: a case is lifted off, its shadow goes with it, and the mark it leaves was there under it all along.
import { json } from "/assets/read.js";
import { dated, monthYear } from "/modules/bitview-charts/dates.js";
import { reduced } from "/modules/bitview-motion/reduced.js";

const DAY = 864e5, FIRST = Date.UTC(2011, 11, 24); // what last moved before this day is what the page counts
const FOLLOW = 70, LEAVE = 260, LIFT = 22; // ms the hall trails the finger, ms a case takes to go, and how far it's lifted (points)
const APART = 35, YEARS = 500; // the least ms from one case's going to the next one's, and what all fifteen years take besides
const million = (/** @type {number} */ v) => (v / 1e6).toFixed(1), whole = (/** @type {number} */ v) => Math.round(v).toLocaleString("en-US");
const find = (/** @type {string} */ s) => /** @type {any} */ (document.querySelector(s));
const say = (/** @type {Record<string, string | number>} */ words) => {
  for (const [name, text] of Object.entries(words)) for (const at of document.querySelectorAll(`[data-n="${name}"]`)) at.textContent = String(text);
};
const smooth = (/** @type {number} */ t) => t * t * (3 - 2 * t);
const clamp = (/** @type {number} */ v) => Math.min(1, Math.max(0, v));

const sources = /** @type {HTMLSourceElement[]} */ ([...document.querySelectorAll(".room source")]);
/** The shown hall's picture, at the address the page has it: the server writes a version into that, and by another one it would load a second time. */
const shownNow = () => /** @type {string} */ (sources.find((s) => matchMedia(s.media).matches)?.srcset ?? find(".today").getAttribute("src"));
let live = /** @type {number | undefined} */ (undefined); // the cases there now, once the server has said
let today = 0; // the server's day, counted from FIRST: the line ends there
let recount = () => {}; // tells the hand, once it's there

/** The hall that is shown now, with any number of cases, any of them on its way. @returns {Promise<any>} */
async function hall() {
  const today = shownNow(), beside = (/** @type {string} */ file) => import.meta.resolve(today.replace(/[^/]*$/, file)); // its pieces lie beside it
  const { size, unit, drawn, cases } = await json(beside("cases.json")); // unit: how many of the picture's own points make one of the page's; cases: in the order they'd be put on, so the last goes first; the first `drawn` of them are in the pictures already
  const load = async (/** @type {string} */ src) => {
    const picture = Object.assign(new Image(), { src });
    await picture.decode();
    return createImageBitmap(picture); // drawn from the image itself, the wide hall's first case held Safari up for a tenth of a second
  };
  const [asItIs, sheet, clean, cleanSheet] = await Promise.all([today, ...["cases.webp", "2011.webp", "2011-cases.webp"].map(beside)].map(load));
  if (today !== shownNow()) return hall(); // the screen or the theme has changed meanwhile
  const halls = [[asItIs, sheet], [clean, cleanSheet]].map(([picture, pieces], k) => {
    const canvas = document.querySelectorAll("canvas")[k], own = document.createElement("canvas");
    [own.width, own.height] = [pieces.width, Math.max(...cases.map(({ body: [, y, , h] }) => y + h))]; // the cases come first on the sheet, the shadows below them aren't needed here
    return { picture, pieces, pen: /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), own, cut: /** @type {CanvasRenderingContext2D} */ (own.getContext("2d")) };
  });
  const lifted = (/** @type {number} */ p) => (reduced() ? 0 : -LIFT * unit * smooth(1 - p)), solid = (/** @type {number} */ p) => smooth(clamp(p / 0.55));

  /** A case as it's seen: without what stands before it, wherever both are just now. */
  const trim = (/** @type {any} */ hall, /** @type {number} */ i, /** @type {number[]} */ there) => {
    const { cut, pieces } = hall, { body: [sx, sy, w, h, x, y], before } = cases[i];
    cut.save();
    cut.beginPath();
    cut.rect(sx, sy, w, h);
    cut.clip();
    cut.clearRect(sx, sy, w, h);
    cut.drawImage(pieces, sx, sy, w, h, sx, sy, w, h);
    cut.globalCompositeOperation = "destination-out";
    for (const j of before) {
      const [bx, by, bw, bh, x2, y2] = cases[j].body, p = there[j];
      cut.globalAlpha = solid(p);
      if (p) cut.drawImage(pieces, bx, by, bw, bh, sx + x2 - x, sy + y2 + lifted(p) - y - lifted(there[i]), bw, bh);
    }
    cut.restore();
  };
  const trimmed = cases.map(() => "");
  return {
    today,
    count: cases.length,
    drawn,
    /** Makes the page's canvases this hall's, which empties them: only once it's sure to be shown, as another may have been drawn while it loaded. */
    enter() {
      for (const { pen } of halls) [pen.canvas.width, pen.canvas.height] = size;
    },
    /** Takes out of the pictures themselves whatever has gone since they were made, down to n. */
    until(/** @type {number} */ n) {
      for (; this.drawn > n && cases[this.drawn - 1].under; this.drawn--)
        for (const hall of halls) {
          const [sx, sy, w, h, x, y] = cases[this.drawn - 1].under, less = new OffscreenCanvas(...size), pen = /** @type {any} */ (less.getContext("2d"));
          pen.drawImage(hall.picture, 0, 0);
          pen.drawImage(hall.pieces, sx, sy, w, h, x, y, w, h);
          hall.picture = less;
        }
    },
    /** there: of each case, 1 while it stands, 0 when it's gone. faded: how much of the hall of 2011 is gone. */
    draw(/** @type {number[]} */ there, /** @type {number} */ faded) {
      for (let i = this.drawn; i < there.length; i++) {
        const how = there[i] ? [i, ...cases[i].before].map((j) => there[j]).join() : trimmed[i]; // only what changed since is cut again
        if (how !== trimmed[i]) for (const hall of halls) trim(hall, i, there);
        trimmed[i] = how;
      }
      for (const { picture, pieces, own, pen } of halls) {
        pen.drawImage(picture, 0, 0);
        for (let i = this.drawn; i < there.length; i++) {
          const p = there[i];
          if (!p) continue;
          const { shade: [ax, ay, aw, ah, x1, y1], body: [sx, sy, w, h, x, y] } = cases[i];
          pen.globalCompositeOperation = "multiply";
          pen.globalAlpha = smooth(p);
          pen.drawImage(pieces, ax, ay, aw, ah, x1, y1, aw, ah);
          pen.globalCompositeOperation = "source-over";
          pen.globalAlpha = solid(p);
          pen.drawImage(own, sx, sy, w, h, x, y + lifted(p), w, h);
        }
        pen.globalAlpha = 1;
      }
      halls[1].pen.canvas.style.opacity = String(1 - faded);
    },
  };
}

/** The hand works once the days and the pieces are here: before, the picture couldn't follow it. Without them it isn't shown. */
async function hand() {
  let [{ left, last }, scene] = await Promise.all([json(import.meta.resolve("/lost/hall/left.json")), hall()]);
  scene.enter();
  const slide = /** @type {HTMLInputElement} */ (find(".hand input")), rail = find(".rail"), knob = find(".knob"), then = find(".then");
  // The line is time and nothing else. Of the 56 cases that left, 28 went in its first fifteenth, so the hall has a time of its own, in which any two are APART:
  // days[i] is when a case went, plays[i] the same moment in the hall's own ms. However fast the finger is, the hall plays no faster than the clock.
  let days = /** @type {number[]} */ ([]), plays = /** @type {number[]} */ ([]);
  const between = (/** @type {number[]} */ from, /** @type {number[]} */ to, /** @type {number} */ v) => {
    const i = from.findLastIndex((q) => q <= v);
    return i === from.length - 1 ? to[i] : to[i] + ((v - from[i]) / (from[i + 1] - from[i])) * (to[i + 1] - to[i]);
  };
  recount = () => {
    const were = scene.count - left.length, gone = Math.max(0, were - (live ?? were)); // since the pictures were made: when exactly isn't known, so they go at the very end
    scene.until(were - gone);
    const ends = at === end, until = Math.max(last, today); // the pictures' day, until the server has said its own
    to = to === 1 ? 1 : (to * last) / until; // a hand in the past stays on its day
    last = until;
    say({ year: new Date(FIRST + last * DAY).getUTCFullYear() });
    days = [0, ...left, ...Array(gone).fill(last), last];
    plays = days.map((d, i) => Math.min(i, days.length - 2) * APART + (d / last) * YEARS);
    end = plays[plays.length - 1];
    if (ends) at = end;
    if (to === 1 || !slide.disabled) move(to);
  };
  let to = 1, at = 0, end = 0, there = /** @type {number[]} */ ([]), frame = 0, before = 0; // where the finger is, 0 to 1, where the hall is and where its today is, in its own ms, and how far each case is
  const month = (/** @type {number} */ v) => { const d = new Date(FIRST + v * last * DAY + 1), t = v < 1 && d.getUTCDate() < 24 ? -1 : 0; return (d.getUTCFullYear() - 2011) * 12 + d.getUTCMonth() - 11 + t; }; // months since December 24, 2011; today counts for its own
  const of = (/** @type {number} */ m) => clamp((Date.UTC(2011, 11 + m, 24) - FIRST) / DAY / last); // where the hand stands for a month
  let said = "";
  const words = () => {
    const past = at < end, day = FIRST + between(plays, days, at) * DAY, n = scene.count - plays.slice(1, -1).filter((p) => p <= at + 1e-6).length;
    const text = at ? `${monthYear(day, true)}|${n}` : "start";
    if (said === text + past) return n;
    said = text + past;
    document.body.classList.toggle("past", past);
    then.innerHTML = `<b>${monthYear(day, true)}</b><strong>${n}&nbsp;cases</strong><p>${at ? `${(n / 10).toFixed(1)}&nbsp;million bitcoin still&nbsp;hadn’t&nbsp;moved.` : `${(n / 10).toFixed(1)}&nbsp;million bitcoin, nearly all there&nbsp;were.`}</p>`;
    slide.setAttribute("aria-valuetext", `${monthYear(day, true)}: ${n} cases, ${(n / 10).toFixed(1)} million bitcoin`);
    return n;
  };
  /** One frame: the hall comes after the finger, at most as fast as the clock, and each case goes on with its leaving, or its coming back. */
  const step = (/** @type {number} */ now, still = false) => {
    const past = Math.max(0, Math.min(APART, now - before)), goal = between(days, plays, to * last), way = (goal - at) * (1 - Math.exp(-past / FOLLOW)); // never more than one case a frame
    before = now;
    at = still || Math.abs(goal - at) < 0.2 ? goal : at + Math.max(-past, Math.min(past, way)); // 0.2: four days
    const n = words();
    let going = at !== goal;
    there = there.map((p, i) => {
      const stands = i < n ? 1 : 0, q = still ? stands : p + Math.min(Math.abs(stands - p), past / LEAVE) * Math.sign(stands - p);
      going ||= q !== stands;
      return q;
    });
    scene.draw(there, between(plays, days, at) / last);
    frame = going ? requestAnimationFrame(step) : 0;
  };
  /** Sends the hand somewhere; still: at once, for a key. */
  const move = (/** @type {number} */ v, still = false) => {
    to = clamp(v);
    slide.value = String(to);
    rail.style.setProperty("--at", String(to));
    if (still) cancelAnimationFrame(frame), step(performance.now(), true);
    else if (!frame) (before = performance.now()), (frame = requestAnimationFrame(step));
  };
  there = Array.from({ length: scene.count }, (_, i) => Number(i < scene.drawn));
  recount();
  const asked = new URLSearchParams(location.search).get("at"); // ?at=42 opens 42 months after December 2011
  move(asked === null ? 1 : of(Number(asked)), true);
  slide.disabled = false;
  document.body.classList.add("ready");
  let shown = scene.today;
  /** Another shape of the screen, or the theme: the plain picture has changed already, with today's words; the hand comes back in its month with the other hall's pieces. */
  const change = async (emptied = false) => {
    const at = shownNow();
    if (at === shown && !emptied) return;
    if (at !== shown) document.body.classList.remove("ready");
    shown = at;
    const other = await hall();
    if (at !== shown) return; // changed again meanwhile
    scene = other;
    scene.enter();
    recount();
    move(to, true);
    document.body.classList.add("ready");
  };
  for (const { media } of sources) matchMedia(media).addEventListener("change", () => change().catch(console.error));
  change().catch(console.error); // it may have changed since the hall came, while the days were still on their way
  // When WebKit's graphics process ends, as in a tab that waited on an iPhone, every canvas is emptied and nothing says so. One dot of ours tells it, whenever the page is looked at or touched again.
  const dot = /** @type {CanvasRenderingContext2D} */ (document.createElement("canvas").getContext("2d")), mark = () => dot.fillRect(0, 0, 9, 9);
  const look = () => {
    if (document.hidden || dot.getImageData(4, 4, 1, 1).data[3]) return;
    mark();
    change(true).catch(console.error);
  };
  mark();
  document.addEventListener("visibilitychange", look);
  for (const kind of ["pointerdown", "keydown"]) addEventListener(kind, look, { capture: true });

  slide.addEventListener("input", () => move(Number(slide.value), true)); // VoiceOver
  slide.addEventListener("keydown", (e) => {
    const m = month(to), by = { ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1, PageDown: -12, PageUp: 12, Home: -999, End: 999 }[e.key];
    if (!by || e.metaKey || e.altKey || e.ctrlKey) return;
    e.preventDefault();
    move(m + by >= month(1) ? 1 : of(Math.max(0, m + by)), true);
  });
  // The finger is followed here: under Safari's own slider a press beside the knob does nothing, and lifting a finger that had rested sent it back.
  // It can start anywhere on the line: the knob goes as far as the finger does, as when one scrubs through photos. A tap sends the knob there.
  let held = /** @type {number | undefined} */ (undefined), from = 0;
  const way = () => rail.clientWidth - knob.offsetWidth, near = () => 3 / way(); // 3 points tell a drag from a tap
  /** Where a finger sends the hand: as near an end as a tap is wide it means the end. A point short of today, today's own words didn't come back. */
  const go = (/** @type {number} */ v) => move(v < near() ? 0 : v > 1 - near() ? 1 : v);
  const where = (/** @type {PointerEvent | MouseEvent} */ e) => (e.clientX - rail.getBoundingClientRect().left - knob.offsetWidth / 2) / way();
  let dragged = false;
  const hold = (/** @type {number | undefined} */ finger) => ((held = finger), document.body.classList.toggle("held", finger !== undefined));
  rail.addEventListener("pointerdown", (/** @type {PointerEvent} */ e) => {
    if (e.button || held !== undefined) return;
    from = to - where(e);
    dragged = false;
    rail.setPointerCapture(e.pointerId);
    hold(e.pointerId);
  });
  rail.addEventListener("pointermove", (/** @type {PointerEvent} */ e) => {
    const v = where(e) + from;
    if (e.pointerId !== held || (!dragged && Math.abs(v - to) < near())) return;
    dragged = true;
    go(v);
    from += clamp(v) - v; // past an end the finger takes the knob along again as soon as it turns
  });
  rail.addEventListener("lostpointercapture", () => hold(undefined));
  rail.addEventListener("click", (/** @type {MouseEvent} */ e) => (slide.focus({ preventScroll: true }), dragged || go(where(e))));
}

/** What still lies there now, and what would with other years than fifteen. */
async function count() {
  const [now, miner, price] = await Promise.all([json("/api/utxo-set?index=day1"), json("/api/series/patoshi_supply/height/latest"), json("/api/series/price/height/latest")]);
  const before = (/** @type {number} */ year) => now.origins.supply.slice(0, (Date.UTC(year, 11, 24) - Date.UTC(2009, 0, 1)) / DAY).reduce((/** @type {number} */ a, /** @type {number} */ b) => a + b, 0); // a line for each day since 2009 began
  const inCases = (/** @type {number} */ bitcoin) => Math.round(bitcoin / 1e5), left = before(2011), cases = inCases(left), day = (Date.parse(now.date) - FIRST) / DAY, changed = cases !== live || day !== today;
  live = cases;
  today = day;
  say({ still: million(left), cases, ten: inCases(before(2016)), sixteen: inCases(before(2010)), miner: whole(miner), fifty: `$${million(50 * price)} million`, when: `, ${dated(now.date, true)}, block ${whole(now.height)}` });
  if (changed) recount();
}

/** Read again when the page is looked at after more than ten minutes, and every ten while it is. */
let read = 0;
const again = () => {
  if (document.hidden || Date.now() - read < 6e5) return;
  read = Date.now();
  count().catch((e) => ((read = 0), console.error(e))); // the words keep the last count and its day
};
// The pictures further down wait for the first screen, but not until one scrolls to them: on a slow line they came late.
hand().catch((e) => (find(".hand").remove(), console.error(e))).finally(() => { for (const picture of document.images) picture.loading = "eager"; });
again();
setInterval(again, 6e4);
document.addEventListener("visibilitychange", again);
