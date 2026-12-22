// @ts-check
// Midlines: how far the price is from the line it has stayed closest to, when it was last as far, and where every other
// line stands. The worker reads and measures; each part is drawn once what it shows is in.
import { Custom } from "../modules/bitview-charts/custom.js";
import { Line } from "../modules/bitview-charts/line.js";
import { heroChart, priceSeries, short } from "../assets/lines/chart.js";
import { missedNote } from "../assets/lines/missed.js";
import { FROM, HALVED, KNOWN, NUMBERS, SCORE, WEEK, dateOf, dated, fullName, inSentence, ranking, rival, weekOf, words } from "./study.js";
import { FONT, extremes, gapNames, gapView } from "./gap.js";
import { dayTags, gapTag, readable } from "./reading.js";
import { drawBlocks } from "./blocks.js";
import { drawSpells, spellsOf } from "./spells.js";
import { stringsIn } from "./strings.js";
import { drawLimits, drawOwn, prose, sorted, watchOwn } from "./figures.js";
import { $, SIZE, apart, dollars, make, ord, said } from "./parts.js";

/** The share card (scripts/home.mjs sets data-card): the gap alone, its scale's words read at a feed's size. */
const CARD = document.documentElement.dataset.card !== undefined;

/** The page, from what its worker says (`early`: what it said before this module was in). @param {Worker} worker @param {Event[]} early */
export function start(worker, early) {
  let close = new Float64Array(0), last = 0, board = /** @type {import("./study.js").Board | null} */ (null), placed = /** @type {import("./study.js").Placed[]} */ ([]);
  /** The closest line by day, each day's close over it, and whether it is the middle of the money paid, so said as that. @type {{ values: Float64Array, ratio: Float64Array, middle: boolean } | null} */ let line = null;
  let candles = /** @type {{ open: Float64Array, high: Float64Array, low: Float64Array } | null} */ (null);
  /** Every line by week: as the chart draws them, and by id. @type {import("../assets/lines/chart.js").Crowd | null} */ let crowd = null;
  const weekly = /** @type {Map<string, Float32Array>} */ (new Map());
  /** The gap's drawings, made once its line is in. @type {{ shape: ReturnType<typeof gapView>, gap: import("./gap.js").Gap } | null} */ let gap = null;
  let hero = /** @type {ReturnType<typeof heroChart> | null} */ (null), field = /** @type {ReturnType<typeof heroChart> | null} */ (null), strings = /** @type {ReturnType<typeof stringsIn> | null} */ (null);
  /** The day read on each chart, and the line picked, by its place in the order (0: the closest, the page's own). */
  let day = 0, fieldDay = 0, pick = 0;

  // ── What couldn't be read, said where it would stand ──

  const missed = missedNote($("checked"), worker, {
    named: "The orange line couldn't be read, so neither it nor the gap is drawn", shares: "What the money was paid at couldn't be read, so its blocks aren't drawn",
    crowd: "Some lines couldn't be read, so they aren't drawn", candles: "The price's days couldn't be read, so it stays a line when zoomed in",
  }, () => (tell(), field && speak(), lede(), blocks(), priced(), stand()));
  const retries = /** @type {Map<string, HTMLButtonElement>} */ (new Map());
  /** `what`, and the button that reads the layer again: one a layer, kept, so focus stays on it. @returns {(string | Node)[]} */
  const unread = (/** @type {string} */ layer, /** @type {string} */ what) => {
    let b = retries.get(layer);
    if (!b) (b = Object.assign(make("button", ""), { type: "button", className: "again", onclick: () => missed.again(layer) })), retries.set(layer, /** @type {HTMLButtonElement} */ (b));
    const button = /** @type {HTMLButtonElement} */ (b), trying = missed.trying(layer);
    (button.textContent = trying ? "Trying again…" : "Try again"), button.setAttribute("aria-disabled", String(trying));
    return [`${what} `, button];
  };

  /** `nodes` in `box`; a button among them that has the focus keeps it. */
  const fill = (/** @type {HTMLElement} */ box, /** @type {(string | Node)[]} */ ...nodes) => {
    const had = /** @type {HTMLElement} */ (document.activeElement);
    box.replaceChildren(...nodes);
    if (had !== document.activeElement && box.contains(had)) had.focus({ preventScroll: true });
  };

  // ── Today's gap ──

  function tell() {
    if (!close.length) return;
    const ratio = line?.ratio[day] ?? NaN, usd = make("b", dollars(line?.values[day] ?? NaN)), resting = day === last, when = resting ? "Bitcoin is" : `On ${dated(day)}, Bitcoin was`;
    $("lead").textContent = missed.has("named") ? `${when} at` : when;
    if (missed.has("named")) return void (($("big").textContent = dollars(close[day])), fill($("what"), ...unread("named", "The line to hold it against couldn't be read.")));
    if (!(ratio > 0)) return;
    const { figure, side } = apart(ratio);
    $("big").textContent = line?.middle && side === "the line" ? figure : `${figure} ${side}`;
    $("what").replaceChildren(...(line?.middle ? ["the middle price, ", usd, `. Half the money paid for coins ${resting ? "still" : "then"} in use was paid above it, half below.`] : [usd, resting ? ", the line its price has stayed closest to so far" : ", where the line stood that day"]));
  }
  function drawHero() {
    const box = $("chart"), own = /** @type {[any, any][]} */ ([]), gaps = /** @type {{ pane: any }} */ ({ pane: null });
    let view = /** @type {string | null} */ ("all"), inset = () => 0, tags = /** @type {Custom[]} */ ([]);
    /** On the side of the line the gap's words stand, the room they take and no more, whatever the height. */
    const room = () => { const { scale, height } = gaps.pane, words = Math.min(0.4, (2 * SIZE + 22) / height), under = gap?.gap.under ?? true; (scale.top = under ? 0.06 : words), (scale.bottom = under ? words : 0.06); };
    hero = heroChart(box, {
      close, shown: FROM, font: CARD ? FONT.replace(`${SIZE}px`, "32px") : FONT, look: { top: 0.06, bottom: 0.05 }, crowd: () => null, spans: $("spans"), span: (v) => ({ from: last - Number(v), to: last }), tell: (r) => (view = r.view),
      drawn({ pane, tone }) {
        for (const [p, s] of own.splice(0)) p.remove(s);
        const add = (/** @type {any} */ p, /** @type {any} */ s) => (own.push([p, s]), p.add(s));
        if (line) add(pane, new Line({ values: line.values, color: tone("line"), width: 2 }));
        add(pane, priceSeries(close, FROM, candles, tone, { tag: false }));
        tags = [dayTags(() => [[line?.values[day] ?? NaN, "line", "Middle "], [close[day], "ink", "Price "]].map(([v, colour, name]) => ({ v: Number(v), words: (line?.middle ? name : "") + short(Number(v)), colour: tone(String(colour)) })))];
        add(pane, tags[0]);
        if (!gaps.pane || !gap) return;
        const { ratio } = gap.gap;
        add(gaps.pane, gap.shape(tone));
        if (CARD) return;
        room();
        add(gaps.pane, gapNames(gap.gap, tone, () => day, () => inset())), tags.push(dayTags(() => [{ v: ratio[day], words: gapTag(ratio[day]), colour: tone("ink") }])), add(gaps.pane, tags[1]);
      },
    });
    const { chart } = hero, pane = (gaps.pane = chart.addPane({ share: 0.86, scale: { mode: "log", inside: true, top: 0.06, bottom: CARD ? 0.1 : 0.27 }, format: () => "" }));
    // (0%, and the doublings and halvings; over a short gap or on the card, none above.)
    pane.setFormat(() => "", (/** @type {number[]} */ values) => values.map((v) => (Math.abs(v - 1) < 1e-9 ? "0%" : !Number.isInteger(Math.log2(v)) || (v > 1 && (CARD || pane.height < 170)) ? "" : `${v > 1 ? "+" : "−"}${Math.round(Math.abs(v - 1) * 100)}%`)));
    if (CARD) return void ((chart.timeHeight = 0), (hero.pane.share = 0), hero.drawn());
    chart.onLayout(room);
    hero.drawn(), (inset = readable(hero, box, { last, whole: () => view === "all", told: (d) => ((day = d), tags.forEach((t) => t.changed()), tell()), label: "The day read" }));
  }

  /** The two parts about the orange line, there unless it couldn't be read (the blocks', only while the closest is the one they show). */
  function stand() {
    const gone = missed.has("named");
    ($("this-far-before").hidden = gone), ($("orange-line").hidden = gone || (placed.length > 0 && placed[0].row.id !== HALVED));
  }

  // ── What the orange line is: the money its coins cost, in twenty blocks (the closest line's alone, while it is the one they show) ──

  let shares = /** @type {number[]} */ ([]);
  function blocks() {
    if (missed.has("shares")) return void (fill($("line-lede"), ...unread("shares", "How the money is spread couldn't be read.")), ($("blocks").hidden = true));
    if (line && shares.length) ($("blocks").hidden = false), drawBlocks({ edges: shares.toSpliced(9, 0, line.values[last]), line: line.values[last], price: close[last], name: inSentence(placed[0].row) }), (shares = []);
  }

  // ── Every line: the strings, and the chart that lights the one picked ──

  /** A line on a week. */
  const at = (/** @type {number} */ k, w = weekOf(last)) => weekly.get(placed[k]?.row.id)?.[w - weekOf(FROM)] ?? NaN;
  let litUp = () => {}, fieldTags = /** @type {Custom | null} */ (null);
  function drawField() {
    const own = /** @type {[any, any][]} */ ([]);
    field = heroChart($("crowd"), {
      close, shown: FROM, font: FONT, look: { top: 0.05, bottom: 0.05 }, crowd: () => crowd, spans: document.createElement("div"), span: () => ({ from: FROM, to: last }), tell: () => {},
      drawn({ pane, tone }) {
        for (const [p, s] of own.splice(0)) p.remove(s);
        // (Lit from its weeks, so it is there as fast as a finger moves: the days between two of them run straight. It
        // widens no scale: the price sets it.)
        const daily = new Float64Array(close.length).fill(NaN), lit = Object.assign(new Line({ values: daily, color: tone("pick"), width: 3 }), { fit: () => {} });
        fieldTags = dayTags(() => [[line?.values[fieldDay] ?? NaN, "line"], [close[fieldDay], "ink"], [pick ? valueOf(pick, fieldDay) : NaN, "pick"]].map(([v, colour]) => ({ v: Number(v), words: short(Number(v)), colour: tone(String(colour)) })));
        for (const s of [...(line ? [new Line({ values: line.values, color: tone("line"), width: 2 })] : []), priceSeries(close, FROM, null, tone, { tag: false }), lit, fieldTags]) own.push([pane, s]), pane.add(s);
        litUp = () => {
          daily.fill(NaN);
          for (let w = weekOf(FROM); pick > 0 && w < weekOf(last); w++) {
            const a = at(pick, w), b = at(pick, w + 1), d0 = w * WEEK.days + WEEK.day, d1 = Math.min(last, d0 + WEEK.days);
            if (a > 0 && b > 0) for (let d = Math.max(FROM, d0); d <= d1; d++) daily[d] = a * (b / a) ** ((d - d0) / (d1 - d0));
          }
          lit.setValues(daily), fieldTags?.changed();
        };
        litUp();
      },
    });
    field.chart.fixed = true;
    readable(field, $("crowd"), { last, whole: () => true, told: (d) => ((fieldDay = d === last ? last : Math.min(last, weekOf(d) * WEEK.days + WEEK.day)), fieldTags?.changed(), speak()) });
  }
  /** A line's value on a day, the closest's its own and another's its week's. */
  const valueOf = (/** @type {number} */ k, /** @type {number} */ d) => (k > 0 ? at(k, weekOf(d)) : line?.values[d] ?? NaN);
  /** What stands for a line's price where it has none (`when`): it couldn't be read, it is on its way (the line's own room kept), or it has no value then. */
  const absent = (/** @type {number} */ k, /** @type {string} */ when) => ((k ? weekly.has(placed[k].row.id) : line) ? `No value ${when}` : missed.has(k ? "crowd" : "named") ? "Its price couldn't be read" : "\u00a0");
  function speak() {
    if (!placed.length) return;
    const k = pick, { row, rank } = placed[k], v = valueOf(k, fieldDay), when = fieldDay === last ? "today" : `on ${dated(fieldDay)}`, name = make("b", fullName(row));
    name.className = k ? "is-pick" : "is-first";
    $("said").replaceChildren(make("span", `${ord(rank)} of ${placed.length}, ${SCORE.said(row)} away on average`), name, make("span", v > 0 ? `${dollars(v)} ${when}, with Bitcoin ${said(close[fieldDay] / v)}` : absent(k, when)));
  }
  const lede = () => fill($("field-lede"), ...(placed.length ? [`${placed.length} lines hang from Bitcoin's price, each on a string as long as its average distance from it since ${NUMBERS.from}. The closest is first.`, ...(missed.has("crowd") ? [" ", ...unread("crowd", "Some of their prices couldn't be read.")] : [])] : ["\u00a0"]));

  // ── The line picked: lit, up close, and in the address ──

  /** The price against it at each week's end, and its four figures. */
  function own() {
    if (!placed.length) return;
    const k = pick, from = weekOf(FROM), end = (/** @type {number} */ w) => Math.min(last, w * WEEK.days + WEEK.day), years = /** @type {{ at: number, year: number }[]} */ ([]);
    for (let w = from + 1; w <= weekOf(last); w++) { const y = dateOf(end(w)).getUTCFullYear(); if (y !== dateOf(end(w - 1)).getUTCFullYear()) years.push({ at: w - from, year: y }); }
    drawOwn(placed[k].row, !k, Float64Array.from({ length: weekOf(last) - from + 1 }, (_, j) => close[end(from + j)] / valueOf(k, end(from + j))), years);
  }
  /** The line at `k` picked, `keep` once the finger is off: then its figures, the list and the address follow. */
  function choose(/** @type {number} */ k, keep = true) {
    if (k !== pick) (pick = k), litUp(), field?.chart.invalidate(true), strings?.light(k), speak();
    if (!keep) return;
    own();
    const url = new URL(location.href);
    k > 0 ? url.searchParams.set("line", placed[k].row.id) : url.searchParams.delete("line");
    if (url.href !== location.href) history.replaceState(history.state, "", url);
    for (const li of $("list").children) li.classList.toggle("is-pick", k > 0 && Number(/** @type {HTMLElement} */ (li).dataset.k) === k);
  }
  /** The line the address names; one that isn't in the order, from an old link, is none. */
  const asked = () => Math.max(0, placed.findIndex((p) => p.row.id === new URLSearchParams(location.search).get("line")));
  addEventListener("popstate", () => placed.length && choose(asked()));
  /** The strings and their chart, with their heading where one screen holds all of it. */
  const strung = () => { const part = $("every-line"); return part.offsetHeight <= innerHeight + 1 ? part : /** @type {HTMLElement} */ (part.querySelector(".field")); };

  // ── What the ranking says: the strings, one line's figures, what the lead leaves out, the list and the method ──

  const prices = /** @type {(() => void)[]} */ ([]), priced = () => prices.forEach((write) => write());
  function lists() {
    const b = /** @type {import("./study.js").Board} */ (board), w = words(b);
    strings = stringsIn($("strings"), { placed, known: KNOWN, choose });
    strings.light(pick), lede(), speak();
    watchOwn(), ($("own-lede").textContent = `The line laid flat, with Bitcoin's price above and below it since ${NUMBERS.from}.`), ($("own-note").textContent = `The four numbers are counted to ${dated(b.day)}. Pick another string above to see its own.`);
    drawLimits(w), prose("prose", w.method);
    sorted(placed.map(({ row, rank }, k) => {
      const li = document.createElement("li"), a = make("a", ""), rule = make("span", ""), figure = make("span", ""), name = make("span", fullName(row)), price = make("small", "\u00a0");
      (li.dataset.k = String(k)), (li.className = k ? "" : "is-first"), (rule.className = "str"), (figure.className = "at"), (name.className = "name"), name.append(price);
      prices.push(() => { const v = valueOf(k, last); price.textContent = v > 0 ? `${dollars(v)} today, Bitcoin ${said(close[last] / v)}` : absent(k, "today"); });
      if (k && rival(row)) name.append(make("small", "Too close to the first to call"));
      a.href = `/midlines/every-line/?${new URLSearchParams({ line: row.id })}`;
      // (A step in the history, so Back is the list where it was; at the link's own address and the strings' place at once,
      // which the page's block would write only as the scroll ends.)
      a.addEventListener("click", (/** @type {MouseEvent} */ e) => {
        if (e.metaKey || e.ctrlKey || e.shiftKey) return;
        const to = strung();
        e.preventDefault(), /** @type {any} */ (window).entryPlace.start(a.href, Math.round(to.getBoundingClientRect().top + scrollY)), choose(k), to.scrollIntoView();
      });
      a.append(Object.assign(make("span", String(rank)), { className: "rank" }), name, figure, rule), li.append(a);
      return { row, li, figure, rule };
    }));
    choose(pick);
  }

  // ── Taking what the worker says ──

  /** The first chart's paint: everything under it waits for it. */
  const { promise: painted, resolve: paint } = Promise.withResolvers();
  function fail(/** @type {string} */ why) {
    missed.failed(), paint(undefined);
    ($("lead").textContent = "Midlines couldn't be drawn"), ($("big").hidden = $("spans").hidden = $("chart").hidden = true), ($("what").textContent = `Its data didn't load (${why}). Reload to try again.`);
    for (const part of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll(".part:not(.next)"))) part.hidden = true;
  }
  /** What each message brings, drawn. @type {Record<string, (data: any) => void>} */
  const take = {
    price(data) {
      (close = data.close), (last = day = fieldDay = close.length - 1);
      drawHero(), requestAnimationFrame(() => setTimeout(paint)), /** @type {any} */ (window).bitviewLaunch?.ready();
      painted.then(drawField);
    },
    ranked(data) {
      (board = data), (placed = ranking(data.rows)), (pick = asked()), stand();
      painted.then(lists);
    },
    lines({ lines: [{ id, line: values }] }) {
      const ratio = close.map((v, d) => (d < FROM ? NaN : v / values[d])), today = ratio[last], under = today < 1, far = (/** @type {number} */ d) => (under ? ratio[d] <= today : ratio[d] >= today);
      const spells = spellsOf(last, far, ratio), it = { last, ratio, under, far, spells, within: extremes(ratio) };
      (line = { values, ratio, middle: id === HALVED }), (gap = { shape: gapView(it), gap: it });
      hero?.drawn(), tell();
      painted.then(() => (field?.drawn(), speak(), own(), blocks(), drawSpells({ ...it, close, line: values })));
    },
    shares: (data) => void ((shares = data.shares), painted.then(blocks)),
    crowd({ from, weeks, ids, values }) {
      (crowd ??= { from, weeks, sent: /** @type {Float32Array[]} */ ([]) }).sent.push(values);
      ids.forEach((/** @type {string} */ id, /** @type {number} */ k) => weekly.set(id, values.subarray(k * weeks, (k + 1) * weeks)));
      painted.then(() => (field?.crowded(), litUp(), speak()));
    },
    candles: (data) => void ((candles = data), hero?.drawn()),
    unstored: (data) => missed.say(`The order stored with the page couldn't be read (${data.why}), so it was made here.`),
    missed: (data) => (missed.missed(data.layer, data.why), hero?.drawn()),
    got: (data) => {
      const focused = retries.get(data.layer) === document.activeElement;
      // (The button gone, focus goes to what it read.)
      if (missed.got(data.layer) && focused) /** @type {HTMLElement | null} */ (document.querySelector({ named: "#chart .grip", shares: "#blocks", crowd: "#strings .grip" }[/** @type {"named" | "shares" | "crowd"} */ (data.layer)]))?.focus({ preventScroll: true });
      if (data.layer === "crowd") painted.then(own);
    },
    // (Drawn once every part is in or said: the place a reload or a Back puts back is one on the whole page.)
    done: () => void painted.then(() => (priced(), missed.done())),
    failed: (data) => fail(data.why),
  };
  const took = (/** @type {Event} */ event) => (event instanceof MessageEvent ? take[event.data.type](event.data) : fail(/** @type {ErrorEvent} */ (event).message || "its worker couldn't start"));
  (worker.onmessage = worker.onerror = took), early.forEach(took);

  // (Turned or folded, the page keeps what is being read under the reader's eyes, a third of the way down the window: a
  // screen of its own whole, else the row, the paragraph or the picture there, as a list in one column can stand in two.)
  // (Turned again before the reader scrolls, it is still that: the scroll a turn makes holds nothing new.)
  let width = innerWidth, put = NaN, held = /** @type {{ part: Element, share: number } | null} */ (null);
  addEventListener("scroll", () => {
    const there = innerWidth === width && scrollY !== put && document.elementFromPoint(innerWidth / 4, innerHeight / 3), part = there && (there.closest(".hero, .field") ?? there.closest("li, p, h2, figure, main > *"));
    if (!part) return;
    const r = part.getBoundingClientRect();
    held = { part, share: (innerHeight / 3 - r.top) / r.height };
  }, { passive: true });
  addEventListener("resize", () => { if (innerWidth === width) return; width = innerWidth; if (held) { const r = held.part.getBoundingClientRect(); scrollTo(0, r.top + scrollY + held.share * r.height - innerHeight / 3), (put = scrollY); } });
}
