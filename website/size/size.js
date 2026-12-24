// @ts-check
// One drawing of rings, from a satoshi to all 21 million, seen at four scales. An amount is a circle's area, so any point of it is an
// amount. The page moves past it at one scale at a time. Between two of them stands a still picture: the circle just crossed, whole,
// and under it the same circle as the next dot, joined by two lines.
import { failed } from "/assets/read.js";
import { clock, dated, local } from "/modules/bitview-charts/dates.js";
import { ALL, COIN, CROWD, PIZZAS, PIZZA_BLOCK, ask, big, byYear, coins, group, known, missing, old, others, people, sizes, three, usd } from "./chain.js";
import { look, compose, cone, dark, disc, each, fillAt, first, inkOn, showing } from "./rings.js";
import { after, cuts, near, radius as beside } from "./whole.js";
import { worth } from "./worth.js";

const $ = (/** @type {string} */ s) => /** @type {HTMLElement} */ (document.querySelector(s));

/* ---- The scales, and the words that stand on the drawing at each. ---- */
/** `y` is how far below the middle a word stands at its own scale. @typedef {{ y: number, html: string, cls: string, color: string }} Word */
/** @typedef {import("./chain.js").Size} Size */
/** `ink`: one colour for the words on its rings, however the stripes alternate. @typedef {{ id: string, unit: number, ink?: string, words: Word[], lines: number[], stops: Size[], marks: string }} Scale */
/** @type {Record<string, Scale>} */
let scales = {};
const radius = (/** @type {{ unit: number }} */ s, /** @type {number} */ v) => s.unit * Math.sqrt(v / COIN);
const amountAt = (/** @type {number} */ unit, /** @type {number} */ r) => Math.min(ALL, Math.max(1, (r / unit) ** 2 * COIN));
const EDGE = 16; // px: what a whole circle keeps free at each side
const ASIDE = 136; // px: half the width of the words the dots keep clear of
/** What words that take so many px take at the reader's own text size: larger ones also break into a line more, and those in a window narrower than any phone into two. @param {number} px */
const room = (px) => px * look.grow + (W < 300 ? 2 : look.grow > 1.05 ? 1 : 0) * look.text * 1.3;
let W = 0, T = 0, third = 0, cy = 0; // the screen, its height with a phone's bars showing; the radius of the first screen's largest ball, as the stylesheet has it; and the middle of one bitcoin
let firstEnd = 0; // where the first screen's last word ends
let spot = { y: 0, more: 0 }; // where "Try another amount" stands, from the middle of one bitcoin, and the room it takes past the edge

function speak() {
  const { price, addresses } = known, name = (/** @type {number} */ v) => price ? usd(v) : coins(v);
  const scale = (/** @type {string} */ id, /** @type {number} */ unit) => /** @type {Scale} */ ({ id, unit, words: [], lines: [], stops: [], marks: "" });
  const dollars = (third / 10) * Math.sqrt(COIN / first); // (the largest ball is a hundred of the first dots)
  const one = scale("one", dollars), g = look.grow, mid = scale("mid", 18.5 * g), all = scale("all", Math.max(0.42 * g, W / 2 / 1270)); // (the drawing grows with the words on it; 2009, a circle 1,270 of its units in radius, is as wide as the screen)
  const tiny = scale("tiny", g * Math.min(1.5 * T, Math.max(0.9 * T, 4.5 * Math.sqrt(first))) * Math.sqrt(COIN / first));
  mid.ink = look.dark; all.ink = look.light;
  scales = { one, mid, all, tiny };
  const fourth = radius(one, 1000 * first), whole = radius(one, COIN);
  // (A round amount of the first scale says how many hold it, and what an address is.)
  const every = [...sizes(), { v: addresses ? 2500 * first : 0, on: "one", name: `One address in ${Math.round((addresses?.count ?? 0) / (addresses?.over(2500 * first) || 1))} holds at least`, note: "An address is like an account:<br>anyone can have many" }].filter((o) => o.v);
  /** @param {Scale} s @param {number} y @param {string} html @param {string} cls */
  const put = (s, y, html, cls) => {
    const on = y + (s === one ? 70 : cls.endsWith("over") ? -30 : 30); // (the ring its first line stands on; inside one bitcoin, where the rings are thin, its middle)
    s.words.push({ y: Math.round(y), html, cls, color: s.ink && /stem|dot/.test(cls) ? s.ink : inkOn(fillAt((on / s.unit) ** 2 * COIN)) });
  };

  /** Every ring's words hang from it, but for the one the dots begin at: they would be in the dots, so they stand on it. No two rings with words are nearer than `apart`, so one is read at a time. @param {Scale} s @param {number} from @param {number} to px from the middle @param {number[]} taken @param {number} apart */
  const fit = (s, from, to, taken, apart) => {
    for (const o of every) {
      const r = radius(s, o.v);
      if (o.on !== s.id || r < from || r >= to || taken.some((t) => Math.abs(t - r) < apart)) continue;
      taken.push(r); s.stops.push(o); s.lines.push(o.v);
      const main = s === one && price ? usd(o.v) : o.v >= 1e6 * COIN ? `${big(o.v / COIN)} bitcoin` : coins(o.v);
      put(s, r, `${o.name}<b>${main}</b>${o.note ?? (s === one ? price ? coins(o.v) : "" : usd(o.v))}`, o.v === CROWD ? "stem over" : "stem");
    }
  };
  const last = (/** @type {Scale} */ s, /** @type {number} */ v, /** @type {string} */ html) => { s.lines.push(v); put(s, radius(s, v) + 16, html, "wide"); };

  // Inside one bitcoin: the largest ball in its middle, what a ring is over it, and where a circle looks larger than it is, why.
  // (Over the ball, or under it where the first screen's button leaves no room.)
  const below = $("#whole").offsetTop + whole - third - room(150) < firstEnd;
  one.words.push({ y: below ? third + 4 : -third - 20, html: `Each ring holds another<b>${name(each)}</b>${each === 100 * first ? "as much as the green circle" : ""}`, cls: below ? "stem" : "over", color: inkOn(fillAt(((third + 60) / one.unit) ** 2 * COIN)) });
  one.marks += `<text x="${W / 2}" y="${third * 0.76}" text-anchor="middle" font-size="${look.text}" class="year" fill="${inkOn(fillAt(50 * first))}">${price ? usd(100 * first) : coins(100 * first)}</text>`;
  // (Any other amount is asked for between the ball and the next ring; past the far edge where the ball's words hang there.)
  spot = below ? { y: whole + room(170) + 52, more: 124 } : { y: (third + fourth) / 2, more: 0 };
  if (fourth < whole - room(140) && !(below && fourth < third + room(130))) { one.lines.push(1000 * first); put(one, fourth, `This whole circle holds<b>${name(1000 * first)}</b>One bitcoin is ${+(COIN / (1000 * first)).toPrecision(2)} times that:<br>the area counts, not the width`, "stem"); }
  fit(one, Math.min(fourth, whole), whole, [fourth, whole], room(140));
  last(one, COIN, `The far edge of<b>1 bitcoin</b>${addresses ? `One address in ${Math.round(addresses.count / addresses.over(COIN))} holds at\u00a0least\u00a0this` : ""}`);

  put(mid, 28 * g, "<b>1 bitcoin</b>The same circle, smaller", "dot");
  fit(mid, room(110), radius(mid, PIZZAS), [radius(mid, PIZZAS)], room(130));
  last(mid, PIZZAS, `Paid for two pizzas in May 2010<b>10,000 bitcoin</b>${price ? `${usd(PIZZAS)} at today’s price` : ""}${addresses ? `<br>${addresses.over(PIZZAS)} addresses hold this or more` : ""}`);

  put(all, 88 * g, "<b>10,000 bitcoin</b>The same circle, smaller", "dot");
  const { now, made, days } = known, ends = made && byYear(made);
  if (ends) years(all, ends, days && byYear(days));
  if (now) along(all, (radius(all, now.circulating_supply) + radius(all, ALL)) / 2, `${three(now.unmined_supply / COIN)} still to be made, until about 2140`, look.text, inkOn(look.ground));
  last(all, ALL, `There will never be more than<b>21 million</b>${now ? `${big(now.circulating_supply / COIN)} exist today${price ? `,<br>worth ${usd(now.circulating_supply)}` : ""}` : ""}`);

  put(tiny, 16 * g, "<b>1 satoshi</b>100&nbsp;million make a bitcoin. Named after its inventor", "dot");
  fit(tiny, room(135), radius(tiny, first), [radius(tiny, first)], room(120));
  last(tiny, first, `And this is the dot you started from<b${price ? "" : ' class="long"'}>${price ? usd(first) : coins(first)}</b>${price ? `${coins(first)}<br>` : ""}One bitcoin is ${group(COIN / first)} of these`);

  if (addresses) crowd(mid, addresses.each(CROWD, PIZZAS));
  for (const s of Object.values(scales)) s.stops.sort((a, b) => a.v - b.v);
}

/** What stands before the first change of scale: how far it would be without one. */
const distance = () => { const deep = (/** @type {number} */ v) => (cy + radius(scales.one, v)) / T; return `<p>The edge of one bitcoin is ${group(deep(COIN), 1)} screens from the top of this page. At the same size, the edge of all ${big(ALL / COIN)} would be<b>${three(Math.round(deep(ALL)))}</b>screens down</p>`; };

/** Words on the curve of a ring, centred, at `r` from the middle. @param {Scale} s @param {number} r @param {string} html @param {number} px @param {string} [ink] */
function along(s, r, html, px, ink = s.ink) {
  const x = W / 2, w = Math.min(x, r * 0.9), y = Math.sqrt(r * r - w * w), id = `y${Math.round(r)}`, most = (W - 2 * EDGE) / (0.5 * html.replace(/<[^>]*>/g, "").length);
  s.marks += `<path id="${id}" d="M${x - w} ${y}A${r} ${r} 0 0 0 ${x + w} ${y}" fill="none"/><text fill="${ink}" font-size="${Math.min(px, most)}" text-anchor="middle"><textPath href="#${id}" startOffset="50%">${html}</textPath></text>`;
}
/** Says that a ring is now a year, then names each in its middle with what it made and what one cost: in lines one below the other, in one line where it is thin, and the thinnest ones together. @param {Scale} s @param {number[]} ends all there was at each year's end @param {number[] | null | undefined} prices */
function years(s, ends, prices) {
  const g = look.grow, line = look.text * 1.45, now = ends.length - 1, cost = (/** @type {number} */ i) => prices?.[i] ? `$${prices[i] < 10 ? prices[i].toFixed(2) : group(prices[i])}` : "";
  s.words.push({ y: 175 * g, html: "<b>Now each ring<br>is a year</b>As big as the bitcoin made in it", cls: "turned", color: /** @type {string} */ (s.ink) });
  const pizzas = PIZZA_BLOCK * 50 * COIN, bite = radius(s, pizzas); // (every block made 50 until 2012)
  s.lines.push(pizzas);
  along(s, bite + 24 * g, "May 22, 2010: the two pizzas", look.text);
  let from = 290 * g; // (below those words)
  for (let i = 0; i <= now; i++) {
    const first = i, before = ends[i - 1] ?? 0;
    // (Rings too thin for a line of their own are named together.)
    if (radius(s, ends[i]) - from < 20 * g) while (i < now && radius(s, ends[i]) - from < 44 * g) i++;
    const to = radius(s, ends[i]), made = (ends[i] - before) / COIN, amount = `${big(made) ?? three(made)}\u00a0bitcoin`, name = first === i ? `${2009 + i}` : `${2009 + first} to ${i === now ? "now" : 2009 + i}`;
    if (from < bite && bite < to) from = bite + 30 * g; // (below the pizzas)
    const wide = to - from, year = `<tspan class="year">${name}</tspan>`, short = cost(i) && `, one ${i === now ? `is ${usd(COIN) || cost(i)}` : `cost ${cost(i)}`}`;
    if (wide < 44 * g) along(s, (from + to) / 2 + Math.min(look.text, wide * 0.93) * 0.35, `${year} ${amount}${short}`, Math.min(look.text, wide * 0.93));
    else {
      const roomy = wide > 120 * g, lines = !roomy ? [amount + short] : [`${amount}${i ? "" : " made"}`, ...prices ? [cost(i) ? `One cost ${cost(i)} at its end` : "No market traded it yet"] : []];
      const size = Math.max(look.text, Math.min(W * 0.14, 64 * g, (wide - lines.length * line - 16 * g) / 0.7)), foot = (from + to) / 2 + (size * 0.7 + lines.length * line) / 2;
      along(s, foot - lines.length * line, year, size);
      lines.forEach((l, k) => along(s, foot - (lines.length - 1 - k) * line, l, look.text));
    }
    from = to;
  }
}
/** A dot for each address, as far from the middle as what it holds. Where words stand the dots of that ring move aside, as water does round a stone. @param {Scale} s @param {number[]} held */
function crowd(s, held) {
  const stones = s.words.filter((w) => w.cls === "stem").map((w) => ({ top: w.y, tall: room(/<br>/.test(w.html) ? 142 : 120) }));
  for (const [k, v] of held.entries()) {
    const r = radius(s, v), wide = Math.min(W / 2, r);
    let x = r * Math.sin((((k * 0.618034) % 1) * 2 - 1) * Math.asin(wide / r));
    for (const { top, tall } of stones) {
      const t = ((r - top) / tall) * 2 - 1, aside = Math.abs(t) < 1 ? Math.min(ASIDE * look.grow, wide * 0.88) * (1 - t ** 6) ** 0.5 : 0;
      x = Math.sign(x) * (aside + Math.abs(x) * (1 - aside / wide));
    }
    s.marks += `<circle cx="${(W / 2 + x).toFixed(1)}" cy="${Math.sqrt(r * r - x * x).toFixed(1)}" r="2.2" fill="${s.ink}"/>`;
  }
}

/* ---- The page: the walks, and the turns from one scale to the next. ---- */
/** @typedef {{ el: HTMLElement, s: Scale, top: number, end: number }} Walk from and to, below the middle */
/** @type {Walk[]} */
let walks = [];
const wordAt = (/** @type {Word} */ w) => { const e = document.createElement("div"); e.className = `word ${w.cls}`; e.innerHTML = w.html; e.style.color = w.color; return e; };
/** How a turn is laid out: the whole circle's radius, its middle's height over the dot, and the room over it. */
const TURN = () => { const r = Math.min(W * 0.4, T * 0.22, 190), up = r + 205 * look.grow; return { r, up, tall: up + r + 175 * look.grow }; };
const lineInk = (/** @type {Scale} */ s, /** @type {number} */ v) => s.stops.some((o) => o.v === v) && s.ink || inkOn(fillAt(v));


/** Lays a stretch of the drawing out as it stands at one scale. @param {string} id @param {Scale} s @param {number} top @param {number} end @param {number} last the last ring: past it one plain colour, up to the next scale @param {{ turn?: number, before?: string, say?: string }} [more] `before`: the colour the page comes from; `say`: the words on it; `turn`: the amount whose circle was just crossed and is the dot here */
function walk(id, s, top, end, last, { turn, before = "", say } = {}) {
  const el = $("#" + id), x = W / 2, y = -top, tall = Math.max(0, Math.round(end - top));
  for (const e of el.querySelectorAll(":scope > :not(.head, #here, #first, #answer, section)")) e.remove();
  el.style.minHeight = `${tall}px`; // (never less than its pictures take: a font that comes late makes them taller)
  const near = Math.max(0, top), far = Math.hypot(x, Math.max(Math.abs(top), Math.abs(end))), inner = showing(s.unit, near, far);
  const line = (/** @type {number} */ v) => {
    const r = radius(s, v), open = s === scales.one && (cy - r < firstEnd || r < third + room(130)), pen = `fill="none" stroke="${lineInk(s, v)}" stroke-width="2"`, from = s === scales.one ? r * 0.6 : before && r > Math.min(x, y - 122 * look.grow) ? 0 : -r, w = Math.sqrt(r * r - from * from);
    // (Inside one bitcoin a line that would cross the first screen's words, or those over the ball in its middle, is only the arc over its own. Elsewhere it starts below the words a scale opens with, but only where its ends are off the screen.)
    if (w < x && !open) return `<circle cx="${x}" cy="${y}" r="${r}" ${pen}/>`;
    // (An arc whose ends are in sight fades out towards them.)
    const ends = w < x ? `<linearGradient id="fade${v}" gradientUnits="userSpaceOnUse" x1="${x - w}" x2="${x + w}">${[0, 1, 1, 0].map((o, i) => `<stop offset="${[0, 0.3, 0.7, 1][i]}" stop-color="${lineInk(s, v)}" stop-opacity="${o}"/>`).join("")}</linearGradient>` : "";
    return `${ends}<path d="M${x - w} ${y + from}A${r} ${r} 0 0 0 ${x + w} ${y + from}" ${ends ? pen.replace(/stroke="[^"]*"/, `stroke="url(#fade${v})"`) : pen}/>`;
  };
  // (The colour of the scale before ends in a curve like any other ring, so no scale starts with a straight edge. Where the years begin it's 2009's own, down to its middle, where it is wider than the screen; without the years' numbers the first ring can be narrower, and it begins as the others do.)
  const round = 3 * Math.max(W, T);
  let over = !before ? "" : s === scales.all && known.made ? `<rect width="100%" height="${y}" fill="${before}"/>` : `<circle cx="${x}" cy="${122 * look.grow - round}" r="${round}" fill="${before}"/>`;
  if (turn) {
    const { r, up } = TURN(), ink = s.ink ?? inkOn(fillAt((up / s.unit) ** 2 * COIN));
    over += `${cone(x, y - up, r, y, radius(s, turn), ink, fillAt(turn * 0.99))}${disc(turn, x, y - up, r)}<circle cx="${x}" cy="${y - up}" r="${r}" fill="none" stroke="${ink}" stroke-width="2"/>${disc(turn, x, y, radius(s, turn))}<circle cx="${x}" cy="${y}" r="${radius(s, turn)}" fill="none" stroke="${ink}" stroke-width="2"/>`;
  }
  // (One bitcoin has plain sky round it and stands in the next one's ground, whose curve starts behind it.)
  const R = s.unit, sky = s === scales.one && y > 0 ? `<mask id="round"><rect width="100%" height="100%" fill="#fff"/><circle cx="${x}" cy="${y + R * 0.75 + round}" r="${round}"/><circle cx="${x}" cy="${y}" r="${R}"/></mask><rect width="100%" height="100%" fill="${look.green[3]}" mask="url(#round)"/>` : "";
  el.insertAdjacentHTML("afterbegin", `<svg${s === scales.all ? "" : ' aria-hidden="true"'}><rect width="100%" height="100%" fill="${fillAt(last)}"/>${inner.filter((c) => c.r <= radius(s, last) + 0.01).map((c) => `<circle cx="${x}" cy="${y}" r="${c.r}" fill="${c.fill}"/>`).join("")}${s.lines.map(line).join("")}${s.marks && `<g transform="translate(0 ${y})">${s.marks}</g>`}${sky}<circle class="mine" cx="${x}" cy="${y}" r="0" fill="none" stroke-width="2"/>${over}</svg>`);
  if (say) {
    const e = wordAt({ y: 0, html: say, cls: "say", color: inkOn(before) });
    Object.assign(e.style, { left: `${x}px`, top: "50px" });
    el.append(e);
  }
  for (const w of s.words) {
    const e = wordAt(w);
    Object.assign(e.style, { left: `${x}px`, top: `${w.y - top}px` });
    if (w.y > top - 160 && w.y < end) el.append(e);
  }
  // (Its last words always fit, however large the browser is set to show the smallest text.)
  end = Math.max(end, ...[...el.querySelectorAll(":scope > .wide")].map((e) => top + /** @type {HTMLElement} */ (e).offsetTop + /** @type {HTMLElement} */ (e).offsetHeight + 16));
  el.style.minHeight = `${Math.max(0, Math.round(end - top))}px`;
  walks.push({ el, s, top, end });
  return end;
}

/* ---- The amounts on no walk: a circle each, at the scale of the last one, so they grow into all 21 million. ---- */
/** @param {number} R the last circle's radius */
function list(R) {
  const all = others(), part = $("#more-amounts");
  part.hidden = !all.length;
  part.style.setProperty("--beside", `${2 * beside(W, T)}px`);
  $("#sizes").innerHTML = all.map(({ v, name, note }) => `<div style="--size:${(2 * R * Math.sqrt(v / ALL)).toFixed(2)}px"><dt>${name}</dt><dd><b>${v >= 1e6 * COIN ? `${big(v / COIN)} bitcoin` : coins(v)}</b>${[usd(v), note].filter(Boolean).join(". ")}</dd></div>`).join("");
}

/* ---- The end: all of it, whole, under the title, as wide as the screen and the two lower corners let it be. ---- */
/** Gives the circle's radius. */
function end() {
  const box = $("#all-21-million").getBoundingClientRect(), rim = Math.min(EDGE, T * 0.05), over = $("#all-21-million .head").getBoundingClientRect().bottom - box.top + rim;
  const R = Math.min(W / 2 - EDGE, (T - rim - over) / 2), x = W / 2, y = (over + T - rim) / 2;
  let from = 0, names = ""; // (its rings are the years: named while there is room)
  for (const [i, v] of (known.made ? byYear(known.made) : []).entries()) {
    const to = R * Math.sqrt(v / ALL), px = Math.min(look.small, (to - from) * 0.8);
    if (px >= 12) names += `<text y="${(from + to) / 2 + px * 0.35}" font-size="${px}" fill="${look.light}" text-anchor="middle">${2009 + i}</text>`;
    from = to;
  }
  $("#all-21-million > svg").innerHTML = disc(ALL, x, y, R) + `<g transform="translate(${x} ${y})"><circle r="${R}" fill="none" stroke="${look.light}" stroke-width="2"/>${names}</g>`;
  return R;
}

/* ---- A touch puts a ring through the finger, with its amount; a touch on it, or Escape, takes it away. ---- */
/** @type {{ v: number, chip: HTMLElement } | null} */
let mine = null;
/** @param {{ v: number } | null} now @param {Element} [on] @param {number} [x] @param {number} [y] */
function hold(now, on, x = 0, y = 0) {
  mine?.chip.remove();
  mine = null;
  if (now && on) {
    const chip = document.createElement("div"), a = coins(now.v), b = usd(now.v), dollars = now.v < COIN && b;
    chip.className = "chip";
    chip.innerHTML = `<b>${dollars ? b : a}</b>${dollars ? a : b}<br>${people(now.v).replace(" hold", "<br>hold")}`;
    const under = on.getBoundingClientRect().top + y < 170;
    Object.assign(chip.style, { left: `${Math.min(W - 226, Math.max(8, x - 109))}px`, top: `${under ? y + 26 : y - 30}px`, translate: under ? "" : "0 -100%" });
    on.append(chip);
    mine = { ...now, chip };
  }
  for (const w of walks) {
    const c = /** @type {SVGCircleElement} */ (w.el.querySelector(".mine"));
    c.setAttribute("r", mine ? String(radius(w.s, mine.v)) : "0");
    if (mine) c.setAttribute("stroke", inkOn(fillAt(mine.v)));
  }
}
$("main").addEventListener("click", (e) => {
  const w = walks.find((w) => w.el === /** @type {Element} */ (e.target).closest(".walk"));
  if (!w || /** @type {Element} */ (e.target).closest("button, a, .whole > svg")) return; // (a button does its own thing, and a picture is no scale)
  const box = w.el.getBoundingClientRect(), x = e.clientX - box.left, y = e.clientY - box.top, below = y + w.top, r = Math.hypot(x - W / 2, below);
  if (w.s === scales.one && below < 0 && r > w.s.unit) return; // (the sky over one bitcoin)
  if (below < -200 && w.s !== scales.one) return; // (over a turn, no point is an amount)
  hold(mine && Math.abs(radius(w.s, mine.v) - r) < 14 ? null : { v: amountAt(w.s.unit, r) }, w.el, x, y);
});

/* ---- Laying it out: when an answer arrives, and when the width, the screen's height or the theme changes; the reader stays where they were. ---- */
const now = $("#now"), said = $(".price").firstChild;
let drawn = "", /** @type {{ y: number, name: string }[]} */ targets = [];
const eye = () => T * 0.42; // where on the screen the reader looks (never from innerHeight, which grows as Safari's bar goes)
const sections = () => /** @type {HTMLElement[]} */ ([...document.querySelectorAll("main section")]).filter((e) => !e.hidden && e.offsetHeight);
const top = (/** @type {Element} */ e) => e.getBoundingClientRect().top + scrollY;
/** Where the reader is, as something that survives a new layout. */
function place() {
  if (scrollY < 24) return () => 0;
  const line = scrollY + eye(), el = sections().findLast((e) => top(e) <= line), y = line - (el ? top(el) : 0), w = walks.find((w) => w.el === el), id = el?.id ?? "one", share = y / (el?.offsetHeight || 1);
  const v = w && y + w.top > 0 ? ((y + w.top) / w.s.unit) ** 2 : 0;
  return () => {
    const now = walks.find((w) => w.el.id === id), e = $("#" + id);
    if (!e) return scrollY;
    return top(e) + (now && v ? now.s.unit * Math.sqrt(v) - now.top : share * e.offsetHeight) - eye();
  };
}
/** Where the reader last came to rest: a turned screen moves everything before anyone can ask. @type {(() => number) | null} */
let resting = null;
function layout(news = false) {
  const short = $("#short"), key = `${innerWidth} ${short.offsetHeight} ${short.offsetWidth} ${dark.matches}`;
  if ((key === drawn && !news) || known.price === undefined || innerWidth < 200) return;
  const back = !drawn ? () => scrollY : key !== drawn && resting || place();
  drawn = key; W = $("main").clientWidth; T = short.offsetHeight;
  hold(null);
  third = /** @type {HTMLElement} */ ($("#first").lastElementChild).offsetWidth / 2;
  compose();
  firstEnd = top($("#next")) + $("#next").offsetHeight + 8;
  speak();
  cy = $("#whole").offsetTop + scales.one.unit;
  document.documentElement.style.setProperty("--grow", String(look.grow));
  document.documentElement.style.setProperty("--many", String(scales.one.unit / third));
  walks = [];
  const { one, mid, all, tiny } = scales, above = -Math.round(TURN().tall), past = (/** @type {Scale} */ s, /** @type {number} */ v, /** @type {number} */ room) => Math.round(radius(s, v) + room);
  $("#answer").style.top = `${cy + spot.y}px`;
  const from = walk("one", one, -cy, past(one, COIN, room(170) + spot.more), ALL);
  // (Past one bitcoin the rings go on, one for each bitcoin more, under the pictures.)
  const pictures = $("#near");
  pictures.hidden = false; near(W, T); $("#far").innerHTML = distance(); pictures.style.minHeight = "";
  const to = from + pictures.offsetHeight, out = walk("near", one, from, to, amountAt(one.unit, to)); // (it ends in one colour, the one the next walk opens with)
  walk("mid", mid, above, past(mid, PIZZAS, room(190)), PIZZAS, { turn: COIN, before: fillAt(amountAt(one.unit, out)), say: "This is 1\u00a0bitcoin.<br>Below, it’s drawn smaller" });
  walk("all", all, above, past(all, ALL, room(190)), ALL, { turn: PIZZAS, before: fillAt(PIZZAS), say: "This is 10,000\u00a0bitcoin.<br>Below, it’s drawn smaller" });
  cuts(W, T); after(W, T); $("#after").style.setProperty("--over", fillAt(first));
  walk("tiny", tiny, -Math.round(230 * look.grow), past(tiny, first, room(190)), first, { before: look.ground, say: `From the smallest amount<br>out to ${known.price ? usd(first) : "the first dot"}` });
  for (const e of document.querySelectorAll("main > :not(#more-amounts)")) /** @type {HTMLElement} */ (e).hidden = false;
  now.textContent = known.price ? usd(COIN) : "Reading…";
  const why = !known.price && missing.get("the price"); // (one read earlier stays, and the foot says of when)
  $(".price").replaceChildren(...(why ? failed(why, start, "pill") : [/** @type {Node} */ (said), now]));
  [...$("#first").querySelectorAll("b")].forEach((b, i) => { const v = first * 10 ** i; b.innerHTML = known.price ? usd(v) : `1/${group(COIN / v)}${i > 1 ? "<br>of a bitcoin" : ""}`; });
  sources(); list(end()); aim(); worth();
  const y = back();
  if (Math.abs(y - scrollY) > 1) scrollTo({ top: y, behavior: "instant" }); // (a scroll under way goes on when nothing above it changed)
}
/** Where the button and the arrow keys stop. */
function aim() {
  targets = [{ y: 0, name: "the start" }, { y: cy - eye(), name: "the middle" }];
  const TURNS = /** @type {Record<string, string>} */ ({ mid: "one bitcoin as a dot", all: "10,000 bitcoin as a dot", tiny: "one satoshi" });
  const ENDS = /** @type {Record<string, [number, string]>} */ ({ one: [COIN, "one bitcoin"], mid: [PIZZAS, "10,000 bitcoin"], all: [ALL, "all 21 million"], tiny: [first, "the first dot"] });
  for (const e of sections()) {
    const w = walks.find((w) => w.el === e); if (w && w.s !== scales.one) targets.push({ y: top(e) + (w.s === scales.tiny ? 0 : 80), name: TURNS[e.id] });
    if (w) for (const [v, name] of [...w.s.stops.map((s) => /** @type {[number, string]} */ ([s.v, s.name])), ...(ENDS[e.id] ? [ENDS[e.id]] : [])]) targets.push({ y: top(e) + radius(w.s, v) - w.top - eye(), name });
    else targets.push({ y: top(e), name: e.querySelector("h2")?.textContent ?? "" });
  }
  for (const t of targets) t.y = Math.round(t.y);
  targets.sort((a, b) => a.y - b.y);
}
/** What the page was read from, and what is missing. */
function sources() {
  const { height, price } = known, at = local(known.at ?? new Date());
  $("#read").textContent = `All of it is counted from the chain${height ? `, at block ${group(height)}` : ""}${price ? `, with the price of ${dated(at, true)}, at ${clock(at)} by your clock` : ""}, except how many people are alive.`;
  const [why] = missing.values();
  $("#lost").replaceChildren(...(why ? failed(new Error(`Not read this time: ${[...missing.keys()].join(", ")}. ${why.message}`), start, "pill") : []));
}

let goal = /** @type {number | null} */ (null); // a press while the page still moves goes on from where it is heading
addEventListener("scrollend", () => { goal = null; if (drawn) resting = place(); });
/** To the next stop that way, or to the one so named. @param {number} way @param {string} [name] */
function go(way, name) {
  const still = matchMedia("(prefers-reduced-motion: reduce)"), from = goal ?? scrollY, t = name ? targets.find((t) => t.name === name) : way > 0 ? targets.find((t) => t.y > from + 12) : targets.findLast((t) => t.y < from - 12);
  if (!t) return false;
  goal = Math.min(t.y, document.documentElement.scrollHeight - innerHeight);
  scrollTo({ top: t.y, behavior: still.matches ? "instant" : "smooth" });
  return true;
}
$("#next").onclick = () => {
  if (!drawn) { known.price ??= null; layout(); } // (no price yet: the way there is drawn without it)
  go(1, "the middle");
};
addEventListener("keydown", (e) => {
  if ($("#part").matches("[open]")) return;
  if (e.key === "Escape") return hold(null);
  const way = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; // (up, down and space scroll, as anywhere)
  if (way && !e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey && ((e.repeat && goal !== null) || go(way))) e.preventDefault();
});

new ResizeObserver(() => layout()).observe($("#short"));
addEventListener("resize", () => layout());
dark.addEventListener("change", () => layout());

/* ---- The price draws the page, the rest joins below the first screen. ---- */
const still = async () => { while (goal !== null) await new Promise(requestAnimationFrame); }; // a move under way ends first
async function read() {
  const { price, rest } = ask(), late = new Promise((done) => setTimeout(done, 3000));
  if (drawn) layout(true); // (asked again: the words of the failure go)
  // A price that takes long isn't waited for: until it comes the drawing speaks in satoshis. (The client asks a failing server again for a minute.)
  await Promise.race([price, late]);
  await still();
  Object.assign(known, { price: known.price ?? null }, await Promise.race([price, {}]));
  layout(true);
  const was = known.price, found = await price;
  await still();
  Object.assign(known, found);
  if (known.price !== was || missing.has("the price")) layout(true);
  const more = await rest;
  await still();
  Object.assign(known, more);
  layout(true);
  if (!missing.size) document.documentElement.removeAttribute("data-drawing");
}
let reading = /** @type {Promise<void> | null} */ (null); // one at a time: whoever asks meanwhile gets the one under way
const start = () => reading ??= read().finally(() => { reading = null; });
// While it is looked at nothing changes by itself; whoever comes back to it later finds the numbers of now, at the same place.
document.addEventListener("visibilitychange", async () => { await reading; if (!document.hidden && old()) start(); });
compose(); worth(); // (a reload can find the sheet open: its circle is there before the numbers)
start();
