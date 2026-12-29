// @ts-check
// The blog's pages, as scripts/blog.mjs writes them: the post is in the HTML; this draws its charts and keeps its
// "since written" lines true. A figure.chart is a live chart of served series; a <data value-of> after it (or before
// every chart, as a lead's figure and summary over its chart: the first) is a served value as written (checked by
// blog.mjs), tied to that chart when it draws its series: its dot and its value there only while it is pointed at or held
// (a chart at rest shows no dot).
import { createChart, Marks } from "/modules/bitview-charts/index.js";
import { Annotations } from "/modules/bitview-charts/annotations.js";
import { monthDay } from "/modules/bitview-charts/dates.js";
import { json } from "/assets/read.js";
import { LINES, format, lessOf, minus, parseValueOf, sinceNow, written } from "/blog/format.js";

// (Chart text in the body face, Literata at its text size.)
const FONT = `500 12px Literata, Georgia, serif`;
/** A face a chart draws with: one that fails is reported, and Georgia stands in. @param {string} face */
const face = (face) => document.fonts.load(face).catch(reportError);
const cache = new Map();
/**
 * A served series by day from a day on (a date, or 0 for the chain's start), once each.
 * @param {string} id @param {string | number} from @returns {Promise<{ start: number, end: number, data: any[] }>}
 */
export const served = (id, from) => lessOf(id, (one) => {
  const path = `/api/series/${one}/day1?start=${from}`;
  return cache.get(path) ?? cache.set(path, json(path)).get(path);
});

/**
 * Series by day on one timeline from the calendar's first day, asked for from `from` on, NaN where a series has no
 * value, each point's day beside it. A series starts on its first point not zero: the days before it held nothing
 * because what it counts didn't exist yet (SegWit before activation), and a line at 0 there would draw a fact that isn't
 * one. So a series that opens on zero is asked for whole: only its history says whether that zero is such a day.
 * `closed`: up to yesterday, for a sum by calendar day, whose last day is still running.
 * @param {string[]} ids @param {string | number} [from] @param {boolean} [closed]
 */
async function days(ids, from = 0, closed = false) {
  const got = await Promise.all(ids.map((id) => served(id, from).then((s) => (s.data[0] ? s : served(id, 0)))));
  const n = Math.min(Math.max(...got.map((s) => s.end)), closed ? Math.floor((Date.now() - Date.UTC(2009, 0, 1)) / 864e5) : Infinity), cols = /** @type {Record<string, Float64Array>} */ ({});
  ids.forEach((id, k) => {
    const col = (cols[id] = Float64Array.from({ length: n }, (_, i) => got[k].data[i - got[k].start] ?? NaN));
    for (let i = 0; i < n && !col[i]; i++) col[i] = NaN;
  });
  const on = Array.from({ length: n }, (_, i) => new Date(Date.UTC(2009, 0, 1 + i))); // (day1's first day)
  return { dates: on.map((d) => d.toISOString().slice(0, 10)), times: Float64Array.from(on, (d) => d.getTime() / 1000), cols };
}

/** A page colour as a canvas needs it. @param {string} name @param {Element} [el] */
function color(name, el = document.body) {
  const probe = el.appendChild(document.createElement("i"));
  probe.style.color = `var(${name})`;
  const c = getComputedStyle(probe).color;
  probe.remove();
  return c;
}

/** An axis label: 3B, 3M, 2.5M, 62.5k, 35%, −5%, 1.25. @param {number} v @param {string} fmt */
const axis = (v, fmt) => minus(fmt === "pct" ? `${+v.toFixed(1)}%` : fmt === "ratio" ? `${+v.toFixed(2)}` : Math.abs(v) >= 1e9 ? `${+(v / 1e9).toFixed(2)}B` : Math.abs(v) >= 1e6 ? `${+(v / 1e6).toFixed(2)}M` : Math.abs(v) >= 1e3 ? `${+(v / 1e3).toFixed(2)}k` : `${+v.toPrecision(4)}`);
/** The air over a chart's highest point, so its caption sits on its plot. */
const HEAD = 12;
const redraws = /** @type {(() => void)[]} */ ([]);
matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => redraws.forEach((d) => d()));
let wide = innerWidth;
addEventListener("resize", () => innerWidth !== wide && ((wide = innerWidth), redraws.forEach((d) => d())));

/**
 * A chart's look. `scale`: the value scale's own look. `until`: the last day drawn, its values as the post writes them
 * where it writes one (a dated panel shows the post as written, its end tag the same as its title).
 * @typedef {{ until?: string, scale?: import("/modules/bitview-charts/scale.js").Look }} Look
 */

/**
 * Every figure.chart in `root` drawn, every <data> after it (up to the next) of its series tied to it; those before
 * every chart, to the first.
 * @param {Element} root @param {Look} look
 */
async function charts(root, look) {
  const figures = /** @type {HTMLElement[]} */ ([...root.querySelectorAll("figure.chart")]);
  // (A number belongs to the chart before it in the text, when that chart draws its series; a lead's figure, over its
  // chart, to the first.)
  const numbers = new Map(figures.map((f) => [f, /** @type {HTMLElement[]} */ ([])]));
  let current = figures[0] ?? null;
  for (const el of /** @type {NodeListOf<HTMLElement>} */ (root.querySelectorAll("figure.chart, data[value-of]"))) {
    if (el.matches("figure.chart")) current = el;
    else if (current && !current.contains(el)) {
      // (A median isn't a point on its line.)
      const { id, span } = parseValueOf(el.getAttribute("value-of") ?? "");
      if (!span && current.dataset.series?.split(" ").includes(id)) numbers.get(current)?.push(el);
    }
  }
  // (A chart that fails says why in its own plot; the others draw.)
  await Promise.all(figures.map((f) => draw(f, numbers.get(f) ?? [], look).catch((/** @type {Error} */ error) => {
    const plot = /** @type {HTMLElement} */ (f.querySelector(".plot"));
    (plot.textContent = `This chart didn't load (${error.message}).`), plot.classList.add("failed");
    throw error;
  })));
  return figures;
}

/**
 * A page's drawing, said on its root (data-drawing, from its markup): cleared once all of it is drawn, else the reason
 * it failed, and thrown on.
 * @param {Promise<unknown>} work
 */
async function drawing(work) {
  const root = document.documentElement;
  try {
    await work;
    delete root.dataset.drawing;
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    root.dataset.drawing = `failed: ${reason}`;
    throw error;
  }
}

/** @param {HTMLElement} figure @param {HTMLElement[]} numbers @param {Look} look */
async function draw(figure, numbers, look) {
  const ids = (figure.dataset.series ?? "").split(" "), box = /** @type {HTMLElement} */ (figure.querySelector(".plot"));
  // (Canvas words and a note's room are measured as they're drawn, so their faces come first: the italic only for a note.)
  const [{ dates, times, cols }] = await Promise.all([days(ids, figure.dataset.from, "closed" in figure.dataset), face(FONT), figure.dataset.note && face(`italic ${FONT}`)]);
  const from = Date.parse(figure.dataset.from ?? "") / 1000, first = Math.max(0, times.findIndex((t) => t >= from)), fmtName = figure.dataset.format ?? "", fmt = format(fmtName);
  const end = look.until ? dates.indexOf(look.until) + 1 : times.length, n = end - first;
  if (!end) throw new Error(`${figure.dataset.series}: no day ${look.until} to end on`);
  const series = ids.map((id) => {
    const v = cols[id].slice(first, end), as = look.until && [...figure.querySelectorAll("data[value-of]"), ...numbers].find((el) => el.getAttribute("value-of") === `${id}@${look.until}`);
    if (as) v[n - 1] = written(as.textContent ?? "");
    return v;
  });
  // (Each number: its series' line and its day, or both days of a change, of the days this chart draws.)
  const points = numbers.map((el) => {
    const { id, from, to } = parseValueOf(el.getAttribute("value-of") ?? "");
    return { el, k: ids.indexOf(id), at: [from, to].flatMap((d) => (d === null || !dates.includes(d) ? [] : [dates.indexOf(d) - first])).filter((at) => at >= 0 && at < n) };
  }).filter((p) => p.at.length);
  const names = (figure.dataset.names ?? "").split("|").filter(Boolean);
  // (The number on the chart: the one a mouse is over or the keyboard is on, else the one a click or tap holds.)
  let aimed = -1, held = -1, shown = -1;
  // (The day a finger or a mouse reads on the chart itself, -1 none: each line says its value there.)
  let read = -1;
  /** Each line's colour, of the theme it was last drawn in. @type {string[]} */
  let tints = [];
  /** @type {ReturnType<typeof createChart> | undefined} */
  let c;
  /** @type {Marks[]} */
  let marks = [];
  /** @type {any[]} */
  let lines = [];
  /** A day this chart draws, as its point; thrown on, one it doesn't. @param {string} attribute @param {string} day */
  const drawn = (attribute, day) => {
    const i = dates.indexOf(day) - first;
    if (!(i >= 0 && i < n)) throw new Error(`${figure.dataset.series}: ${attribute} ${day} isn't a day this chart draws`);
    return i;
  };
  const noted = figure.dataset.note ? drawn("data-note-day", figure.dataset.noteDay ?? "") : -1;
  // (Each line's last value is its tag on the axis, off the line, unit dropped as the axis drops it. The chart rests on
  // no dot; a number in the text lights its dot with its value only while it is shown.)
  const place = () => marks.forEach((m, k) => {
    const [days, says] = read >= 0 ? [Number.isFinite(series[k][read]) ? [read] : [], fmt(series[k][read])] : shown >= 0 && points[shown].k === k ? [points[shown].at, points[shown].el.textContent ?? ""] : [[], ""];
    // (Two lines read on one day: the higher one's value stands over its point, the other's under, so neither covers the other.)
    const other = series[1 - k]?.[read], over = read >= 0 && (series[k][read] > other || (series[k][read] === other && !k));
    m.set(days.map((at) => ({ at, position: over ? "above" : "on", color: tints[k], size: 1.3, text: says, priority: 2 })));
  });
  const show = () => {
    shown = aimed >= 0 ? aimed : held;
    // (Marks set ask for no frame, and holding may move no crosshair.)
    place(), c?.holdCrosshair(shown >= 0 ? points[shown].at.at(-1) : NaN), c?.invalidate();
    points.forEach((p, j) => (p.el.classList.toggle("on", j === shown), (p.el.ariaPressed = String(j === held))));
  };
  /** A click, tap, Enter or Space on a number: holds it, or lets it go when it is the one held. The
   * press ends the aim, so letting go shows at once, not only when the mouse leaves. @param {number} j */
  const press = (j) => ((aimed = -1), (held = held === j ? -1 : j), show());
  const release = () => ((held = -1), show());
  const redraw = () => {
    // (Drawn anew for a scheme or a width, on the days it showed.)
    const view = c?.time.bound;
    c?.destroy(), box.replaceChildren();
    const text = color("--soft", box), ink = color("--ink", box);
    c = createChart(box, {
      theme: { background: color("--ground", box), text, grid: color("--rule", box), font: FONT, crosshair: text, across: text, cased: true, badge: ink, separator: "transparent", active: ink },
      embedded: true, ahead: false,
    });
    c.setTimes(times.subarray(first, end));
    // (About four gridlines whatever the plot's height: the chart desks' light grid.)
    const pane = c.addPane({ scale: { mode: "linear", top: 0, head: HEAD, bottom: 0.08, inside: true, every: Math.max(28, box.clientHeight / 7), ...look.scale }, format: (v) => axis(v, fmtName) });
    lines = [], tints = ids.map((_, k) => color(LINES[k].line, box));
    marks = ids.map((id, k) => {
      const line = pane.addLine({ values: series[k], color: tints[k], width: 2, tag: true, format: (v) => fmt(v).replace(/\s?BTC$/, "") });
      lines.push(line);
      // (No room asked for: a chart held or pointed at keeps its scale.)
      const m = new Marks({ series: line, room: false });
      pane.add(m);
      return m;
    });
    c.setRange(view?.from ?? 0, view?.to ?? n - 1);
    show();
    // (Its note ends at its day, its leader marking where the change starts; each line named at its end in its colour,
    // so no colour needs a key.)
    const from = figure.dataset.noteFrom ? drawn("data-note-from", figure.dataset.noteFrom) : undefined;
    const notes = noted < 0 ? [] : [{ series: lines[0], text: figure.dataset.note ?? "", color: "var(--ink)", at: noted, ...(from !== undefined && { from }), className: "chart-note" }];
    const words = [...notes, ...names.map((text, k) => ({ series: lines[k], text, color: `var(${LINES[k].name})` }))];
    if (words.length) new Annotations(pane).set(words);
    // (A press on the chart lets go of the number held.)
    c.onClick(release);
    c.onCrosshair((index, _pane, _y, input) => {
      const at = input && index >= 0 ? Math.min(index, n - 1) : -1;
      if (at !== read) (read = at), place(), c?.invalidate();
    });
  };
  redraws.push(redraw), redraw();
  points.forEach((p, j) => {
    const el = p.el;
    el.classList.add("n"), el.style.setProperty("--c", `var(${LINES[p.k].line})`);
    el.tabIndex = 0, el.setAttribute("role", "button"), el.setAttribute("aria-label", `${el.textContent}: show on the chart`);
    // (A mouse shows it while over the number, the keyboard while focused; a click or tap holds it till the same number, another or the chart is pressed.)
    el.addEventListener("pointerenter", (e) => e.pointerType === "mouse" && ((aimed = j), show()));
    el.addEventListener("pointerleave", (e) => e.pointerType === "mouse" && aimed === j && ((aimed = points.findIndex((q) => q.el.matches(":focus-visible"))), show()));
    el.addEventListener("focus", () => el.matches(":focus-visible") && ((aimed = j), show()));
    el.addEventListener("blur", () => aimed === j && ((aimed = -1), show()));
    el.addEventListener("click", () => press(j));
    el.addEventListener("keydown", (e) => {
      if ((e.key !== "Enter" && e.key !== " ") || e.repeat || e.shiftKey || e.ctrlKey || e.metaKey || e.altKey) return;
      e.preventDefault(), press(j);
    });
  });
}

/**
 * Since the post was written, for an element whose data-id and data-format name its series and format, and data-then
 * its value as the post wrote it: its live words (format.js's sinceNow), from its latest value, with its day when
 * that isn't the running day: not the series' last, or over for a full day (a stalled server's; one day's grace, as
 * a new day has no value before its first block), or a sum by calendar day's last whole one. Nothing while the post's day
 * is that one. `chart`: its lead chart's data, so the two ask once and end on one day.
 * @param {HTMLElement} el @param {DOMStringMap} [chart]
 */
async function since(el, chart = {}) {
  const { id = "", format: fmt = "", then = "" } = el.dataset;
  const { dates, cols } = await days([id], chart.from, "closed" in chart), v = cols[id], last = v.findLastIndex(Number.isFinite);
  if (last < 0) throw new Error(`${id}: no value to say since written`);
  if ("closed" in chart && dates[last] <= parseValueOf(el.querySelector("data")?.getAttribute("value-of") ?? "").from) return "";
  const running = !("closed" in chart) && last === dates.length - 1 && Date.now() - Date.parse(dates[last]) < 2 * 864e5;
  return sinceNow(fmt, Number(then), v[last], running ? "" : monthDay(dates[last]));
}

/**
 * A post's lead and whatever follows it in ROOT (its page's #post, or its entry on the index): its charts drawn, and its
 * since line (.since, its figure's name, value and day as written) told to today, in the room its markup holds for it
 * (span.now).
 * @param {Element} root
 */
async function live(root) {
  const line = /** @type {HTMLElement | null} */ (root.querySelector(".since")), now = line?.querySelector(".now");
  const lead = /** @type {HTMLElement | null} */ (root.querySelector("figure.chart"));
  await Promise.all([charts(root, {}), line && since(line, lead?.dataset).then((html) => void (/** @type {Element} */ (now).innerHTML = html))]);
}

/** A post: its lead, then its body. */
export const article = () => drawing(live(/** @type {Element} */ (document.getElementById("post"))));

/**
 * The index: first the leads in view or less than a screen away, which `drawing` waits for; the others right after, so
 * that a slow line brings the first one sooner and none is still empty when it's scrolled to.
 */
export async function index() {
  const leads = [...document.querySelectorAll(".stream li.lead")];
  const near = /** @type {Element[]} */ (await new Promise((found) => {
    const view = new IntersectionObserver((seen) => (view.disconnect(), found(seen.filter((s) => s.isIntersecting).map((s) => s.target))), { rootMargin: "100%" });
    leads.forEach((lead) => view.observe(lead));
  }));
  try {
    await drawing(Promise.all(near.map(live)));
  } finally {
    await Promise.all(leads.filter((lead) => !near.includes(lead)).map(live));
  }
}

/** An X panel: the post's lead chart as written on its day, ending there at the written values. */
export async function panel() {
  const x = /** @type {HTMLElement} */ (document.querySelector(".x"));
  await drawing(charts(x, { scale: { every: 80 }, until: x.dataset.date }));
}
