// @ts-check
// One day, opened: a room in its own colour, its neighbours, its blocks, its price against the record, its date in every year.
import { poolNames } from "/assets/pools/names.js";
import { failed } from "/assets/read.js";
import { bareOn, css, heat, inkOn } from "./colour.js";
import { AT, BORN, PLACE, YEAR, gridOf, weave } from "./cloth.js";
import { MEASURES, count, isoOf, loadBlocks, longDate, many, monthName, once, shortDate, usd, weekday } from "./days.js";
import { face } from "./pools.js";
import { keep, safe, yours } from "./yours.js";

/** @typedef {Awaited<ReturnType<typeof import("./days.js").loadDays>>} Days */
const $ = (/** @type {string} */ q) => /** @type {HTMLElement} */ (document.querySelector("#day " + q));
/** The page's own address: the one in the bar changes as a section is read (`/days/`), so no link is built from it. */
export const HOME = new URL(".", import.meta.url).pathname;
export const link = (/** @type {number} */ i) => `${HOME}?date=${isoOf(i)}`;
const clock = (/** @type {number} */ s) => `${String(Math.floor(s / 3600)).padStart(2, "0")}:${String(Math.floor((s % 3600) / 60)).padStart(2, "0")}`;
const lasted = (/** @type {number} */ s) => (s < 5400 ? many(Math.round(s / 60), "minute") : `${(s / 3600).toFixed(1)} hours`);
const host = (/** @type {string} */ url) => new URL(url).hostname.replace(/^www\./, "");

/** A chart is drawn at its box's size, again when that changes: a turn, a fold, a window. */
const drawn = new Map(),
  watch = new ResizeObserver((all) => {
    for (const e of all) {
      const b = /** @type {HTMLElement} */ (e.target),
        d = drawn.get(b),
        s = `${b.clientWidth} ${b.clientHeight}`;
      if (d && b.clientWidth && d.size !== s) ((d.size = s), d.draw());
    }
  });
function chart(/** @type {HTMLElement} */ box, /** @type {() => void} */ draw) {
  drawn.set(box, { size: `${box.clientWidth} ${box.clientHeight}`, draw });
  watch.observe(box);
  draw();
}

/** Calls back once, when a part comes near the screen. */
export const near = (/** @type {HTMLElement} */ part, /** @type {() => void} */ then) =>
  new IntersectionObserver((e, me) => e[0].isIntersecting && (me.disconnect(), then()), { rootMargin: "600px" }).observe(part);

/** What stands out on a day, landmarks first. Every day has a true sentence, once `days.whole` has read what it takes. */
function saying(/** @type {Days} */ days, /** @type {number} */ i) {
  return (
    days.landmarks.find((l) => l.i === i)?.text ??
    (i === days.today ? "Today, not over yet." : (days.told(i) ?? (days.day.block_count[i] ? "An ordinary day." : "No block was found this day.")))
  );
}
/** What stands out where the price's own standing is already told: on a new highest close, something else. */
const besides = (/** @type {Days} */ days, /** @type {number} */ i) =>
  days.height(i) !== 1 || days.landmarks.some((l) => l.i === i)
    ? saying(days, i)
    : (days.told(i, "price_close") ?? `One of ${count(days.peakDay.filter((j, k) => j === k).length)} days that closed higher than ever.`);
/** Where a day's price stood against its highest close so far, in words. */
export function standing(/** @type {Days} */ days, /** @type {number} */ i) {
  const h = days.height(i);
  if (h === null) return "Before bitcoin had a price";
  const p = Math.round((1 - h) * 100);
  return h >= 1
    ? "A new highest close"
    : days.day.price_close[i] === days.peak[i]
      ? "Level with its highest close"
      : p < 1
        ? "Less than 1% under its highest close"
        : `${p}% under its highest close`;
}
/** One date in every year, newest first. */
export function everyYear(/** @type {Days} */ days, /** @type {number} */ i) {
  const all = days.sameDate(i);
  return `<ol class="threads" style="--rows:${Math.ceil(all.length / 2)}">${all
    .map((j) => {
      const h = days.height(j),
        p = days.day.price_close[j];
      return `<li><a href="${link(j)}"${j === i ? ' aria-current="date"' : ""}><i style="background:${h === null ? "var(--bare)" : css(heat(h))}"></i><span><b>${2009 + YEAR[j]}</b><em>${p > 0 ? usd(p) : "No price yet"}</em><span>${saying(days, j)}</span></span></a></li>`;
    })
    .join("")}</ol>`;
}

let turn = 0;
/** Shows a day in the day's own view, done when all of it is there. `i` can be before Bitcoin: a birthday often is. */
export async function show(/** @type {Days} */ days, /** @type {number} */ i) {
  const mine = ++turn;
  for (const b of drawn.keys()) watch.unobserve(b);
  drawn.clear();
  const iso = isoOf(i),
    P = days.day.price_close,
    h = days.height(i),
    born = i >= BORN,
    isToday = i === days.today,
    tone = h === null ? null : heat(h),
    own = yours()[iso];
  const date = `${+iso.slice(8)} ${monthName(i)}`,
    marks = days.landmarks.filter((l) => l.i === i);
  document.title = `${longDate(i)} · Calendar · Bitview`;
  const shown = (/** @type {number} */ j) => {
    const v = days.height(j),
      t = v === null ? null : heat(v);
    return t ? `background:${css(t)};color:${css(inkOn(t))}` : "";
  };
  // The week around the day; near either end of history it stops there.
  const first = Math.max(BORN, Math.min(i - 3, days.last - 6)),
    week = Array.from({ length: born ? 7 : 0 }, (_, k) => first + k)
      .map(
        (j) =>
          `<li><a href="${link(j)}" aria-label="${longDate(j)}"${j === i ? ' aria-current="date"' : ""} style="${shown(j)}"><small>${weekday(j).slice(0, 3)}</small>${+isoOf(j).slice(8)}</a></li>`,
      )
      .join("");
  const arrow = (/** @type {number} */ j, /** @type {string} */ name, /** @type {string} */ d) =>
    `<a class="step" id="${name}" ${j >= BORN && j <= days.last ? `href="${link(j)}"` : 'aria-disabled="true"'} aria-label="${name === "prev" ? "The day before" : "The day after"}"><svg viewBox="0 0 24 24"><path d="${d}"/></svg></a>`;

  /** @type {HTMLElement} */ (document.getElementById("day")).innerHTML = `
    <section class="room"${tone ? ` style="--tone:${css(tone)};--on:${css(inkOn(tone))}"` : ""}>
      <div class="panel"><i class="fill"></i>
        <div><p class="week">${weekday(i)}${own ? `, ${safe(own)}` : ""}</p><h1 tabindex="-1"><span>${date}</span> <span>${iso.slice(0, 4)}</span></h1>
        <p class="cost">${h === null ? (born ? "Before bitcoin had a price." : "Bitcoin didn’t exist yet.") : `<b>${usd(P[i])}</b> ${standing(days, i)}${h < 1 ? `, ${usd(days.peak[i])}` : ""}`}</p></div>
        <ol class="said"></ol>
      </div>
      <div class="near">${arrow(i - 1, "prev", "M15 4 7 12l8 8")}<ol>${week}</ol>${arrow(i + 1, "next", "m9 4 8 8-8 8")}</div>
      <figure class="hours"><h2 id="found">${born ? "Its blocks" : ""}</h2><figcaption class="line-text" id="block">${born ? "Reading…" : ""}</figcaption><div class="view" id="view"></div></figure>
    </section>
    <section class="notes" id="notes"></section><section id="found-by"></section><section id="record"></section><section id="month"></section><section id="every"></section><section id="compare"></section><section id="around"></section><section id="keep"></section>`;

  const found = days.day.block_count[i] || 0,
    line = i >= days.priced && found > 1;
  $("#notes").textContent = !found
    ? ""
    : `A block is a page of payments. The thicker its bar, the longer it took to come.${line ? " The line is the price, lower to the left and higher to the right." : ""}${line && days.day.first_height[i] >= ORACLE && iso <= ROUGH ? " It is estimated from the chain; some hours are off by a few percent." : ""}`;
  if (born) month(days, i, shown);
  else for (const q of ["#month", "#found-by"]) $(q).remove();
  record(days, i);
  around(days, i);
  mine_(days, i, iso);
  const all = days.sameDate(i),
    leap = iso.slice(5) === "02-29";
  /** What takes every measure to say. */
  const tell = () => {
    const past = isToday ? days.remembered(i) : undefined;
    const said = !born
      ? [`${many(BORN - i, "day")} before the first block.`]
      : marks.length
        ? marks.map((l) => `${l.outside ? `<small>Outside the chain, by <a class="inline" href="${l.link}">${host(l.link)}</a></small>` : ""}${l.here ?? l.text}`)
        : past !== undefined
          ? [`<small>Today isn’t over. On this day in ${2009 + YEAR[past]}:</small><a class="inline" href="${link(past)}">${saying(days, past)}</a>`]
          : [besides(days, i)];
    $(".said").innerHTML = said.map((s) => `<li>${s}</li>`).join("");
    compare(days, i);
    $("#every").innerHTML =
      `<h2>Every ${date}</h2><p class="under">${leap ? "Only leap years have one. " : ""}The same date in each of Bitcoin’s years, newest first, in the picture’s colours.</p>${all.length ? everyYear(days, i) : ""}`;
  };
  if (!born)
    $("#block").innerHTML = all.length ? `Bitcoin’s first ${date} came on <a class="inline" href="${link(all[all.length - 1])}">${longDate(all[all.length - 1])}</a>.` : "";
  try {
    // At once when every measure is read, so the page has its full height for the place to be put back in.
    const told = days.ready() ? tell() : days.whole().then(() => mine === turn && tell());
    if (!born) return void (await told);
    const [blocks, named] = await Promise.all([loadBlocks(days, i), poolNames(), told]);
    if (mine !== turn) return;
    // As the pools were called on that day.
    const name = (/** @type {string} */ slug) => named(slug, blocks.at(-1)?.height);
    hours(days, i, blocks, name);
    foundBy(days, i, blocks, name);
  } catch (e) {
    if (mine !== turn || !$("#block")) return; // Closed before its blocks came.
    $("#block").replaceChildren(...failed(e, () => show(days, i), "act"));
    if (born) $("#found-by").remove();
  }
}

// ---- The blocks, hour by hour ---------------------------------------------------------------------------------------
/** The price is the chain's own estimate from this block on, and rough until the end of 2018 (bitview_oracle/README.md, the blocks more than 5% off, by year). */
const ORACLE = 340_000,
  ROUGH = "2018-12-31";
function hours(/** @type {Days} */ days, /** @type {number} */ i, /** @type {Awaited<ReturnType<typeof loadBlocks>>} */ blocks, /** @type {(slug: string) => string} */ name) {
  const box = $("#view"),
    line = $("#block"),
    isToday = i === days.today,
    LEFT = 30,
    TOP = 24;
  let chosen = -1,
    /** Where each block's price stands on the drawing. */
    dots = /** @type {number[][]} */ ([]);
  const longest = blocks.reduce((a, b) => (b.wait > a.wait ? b : a), blocks[0]),
    prices = blocks.map((b) => b.price),
    low = Math.min(...prices),
    high = Math.max(...prices),
    priced = low > 0 && blocks.length > 1;
  $("#found").textContent = blocks.length ? `${many(blocks.length, "block")}${isToday ? " so far" : ""}` : isToday ? "No block yet today" : "No block was found";
  const rest = `${longest?.wait ? `The longest wait was ${lasted(longest.wait)}, until ${clock(longest.at)}.` : "The very first."}<br>Each bar is a block. Longer: more payments.`;
  const tell = () => {
    const b = blocks[chosen];
    line.innerHTML = b
      ? `<b>${clock(b.at)}</b> <a class="inline" href="/explorer/block/${b.height}">Block ${count(b.height)}</a>${b.pool === "unknown" ? "" : `, by ${name(b.pool)}`}<br>${many(b.tx, "transaction")}${b.wait ? ` after ${lasted(b.wait)}` : ""}${b.price ? `, at ${usd(b.price)}` : ""}`
      : rest;
    box.setAttribute("aria-valuenow", String(chosen + 1));
    box.setAttribute("aria-valuetext", line.innerText.replace("\n", ", "));
  };
  // Marked in place: a finger's moves go on to the element it landed on, so nothing is replaced under it.
  const mark = () => {
    const bars = box.querySelector(".blocks")?.children,
      dot = box.querySelector("circle");
    box.querySelector("rect.on")?.classList.remove("on");
    if (chosen < 0 || !bars) return;
    bars[chosen].classList.add("on");
    if (!dot) return;
    dot.setAttribute("cx", String(dots[chosen][0]));
    dot.setAttribute("cy", String(dots[chosen][1]));
    dot.removeAttribute("visibility");
  };
  const draw = () => {
    const W = box.clientWidth,
      H = box.clientHeight - TOP - 4,
      y = (/** @type {number} */ s) => TOP + (Math.max(0, Math.min(86400, s)) / 86400) * H,
      lane = Math.round((W - LEFT) * (priced ? 0.7 : 0.97)),
      from = LEFT + lane + 16,
      wide = W - from - 5,
      most = Math.max(5, ...blocks.map((b) => b.tx)),
      every = H < 200 ? 6 : 3;
    if (blocks.length === 0) return void (box.innerHTML = "");
    let out = "";
    for (let q = 0; q <= 24; q += every) out += `<text x="0" y="${y(q * 3600) + (q ? (q === 24 ? 1 : 4) : 8)}">${String(q).padStart(2, "0")}</text>`;
    out += `<g class="blocks">${blocks
      .map((b) => {
        const top = y(b.at - b.wait),
          tall = Math.max(b.wait ? 0.8 : 4, y(b.at) - top - 0.7);
        return `<rect x="${LEFT}" y="${top.toFixed(2)}" width="${Math.max(2, (b.tx / most) * lane).toFixed(1)}" height="${tall.toFixed(2)}"/>`;
      })
      .join("")}</g>`;
    if (priced) {
      out += `<text x="${W}" y="12" text-anchor="end" style="fill:var(--up)">Price, ${usd(low)} to ${usd(high)}</text>`;
      const x = (/** @type {number} */ p) => from + (high > low ? (p - low) / (high - low) : 0.5) * wide;
      dots = blocks.map((b) => [x(b.price), y(b.at)]);
      out += `<path class="price" d="M${dots.map(([X, Y]) => `${X.toFixed(1)} ${Y.toFixed(1)}`).join("L")}"/><circle r="4.5" fill="var(--ink)" visibility="hidden"/>`;
    }
    if (isToday && blocks.length) {
      const Y = y(blocks[blocks.length - 1].at) + 20;
      if (Y < H + TOP - 16) out += `<text x="${LEFT}" y="${Y}">The rest of today is still to come</text>`;
    }
    box.innerHTML = `<svg width="${W}" height="${box.clientHeight}" aria-hidden="true">${out}</svg>`;
    mark();
  };
  const choose = (/** @type {number} */ n) => {
    if (n !== chosen) ((chosen = n), mark(), tell());
  };
  const pick = (/** @type {number} */ Y) => {
    const r = box.getBoundingClientRect(),
      s = ((Y - r.top - TOP) / (r.height - TOP - 4)) * 86400,
      k = blocks.findIndex((b) => b.at >= s);
    choose(k < 0 ? blocks.length - 1 : k);
  };
  let held = false,
    timer = 0,
    sy = 0;
  chart(box, draw);
  if (!blocks.length) return void (line.textContent = "");
  // The keys that run along the bars; left and right are the days'.
  box.tabIndex = 0;
  box.role = "slider";
  for (const [k, v] of Object.entries({ label: "The day’s blocks", orientation: "vertical", valuemin: 0, valuemax: blocks.length })) box.setAttribute(`aria-${k}`, String(v));
  box.addEventListener("keydown", (e) => {
    const step = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (step && !e.metaKey && !e.ctrlKey && !e.altKey) (e.preventDefault(), choose(Math.max(0, Math.min(blocks.length - 1, chosen + step))));
  });
  box.addEventListener("pointermove", (e) => e.pointerType === "mouse" && pick(e.clientY));
  box.addEventListener("click", (e) => pick(e.clientY));
  box.addEventListener(
    "touchstart",
    (e) => {
      sy = e.touches[0].clientY;
      timer = window.setTimeout(() => ((held = true), pick(sy)), 220);
    },
    { passive: true },
  );
  box.addEventListener(
    "touchmove",
    (e) => {
      if (held) (e.preventDefault(), pick(e.touches[0].clientY));
      else if (Math.abs(e.touches[0].clientY - sy) > 7) clearTimeout(timer);
    },
    { passive: false },
  );
  for (const end of ["touchend", "touchcancel"]) box.addEventListener(end, () => (clearTimeout(timer), (held = false)));
  box.addEventListener("contextmenu", (e) => e.preventDefault());
  tell();
}

// ---- Who found them, and the month it was in --------------------------------------------------------------------------
function foundBy(/** @type {Days} */ days, /** @type {number} */ i, /** @type {Awaited<ReturnType<typeof loadBlocks>>} */ blocks, /** @type {(slug: string) => string} */ name) {
  const box = $("#found-by");
  if (!blocks.length) return void box.remove();
  const n = /** @type {Record<string, number>} */ ({});
  for (const b of blocks) n[b.pool] = (n[b.pool] ?? 0) + 1;
  const pools = Object.keys(n)
      .filter((s) => s !== "unknown")
      .sort((a, b) => n[b] - n[a] || (name(a) < name(b) ? -1 : 1)),
    most = n[pools[0]],
    tied = pools.filter((s) => n[s] === most),
    so = i === days.today ? " so far" : "";
  if (!pools.length)
    return void (box.innerHTML = `<h2>No pool is named in its blocks</h2><p class="under">Bitcoin’s first miners worked alone, and their blocks don’t say who found them.</p>`);
  const rest = blocks.length - pools.slice(0, 5).reduce((s, p) => s + n[p], 0),
    top = Math.max(most, 1);
  const title =
    tied.length === 1
      ? `${name(tied[0])} found the most blocks${so}`
      : tied.length === 2
        ? `${name(tied[0])} and ${name(tied[1])} found the most blocks${so}`
        : `${many(tied.length, "pool")} found the most blocks${so}`;
  box.innerHTML = `<h2>${title}</h2><p class="under">${most} of the day’s ${many(blocks.length, "block")}${tied.length > 1 ? " each" : ""}, ${Math.round((most / blocks.length) * 100)}%.</p>
    <ol class="shares">${pools
      .slice(0, 5)
      .map((s) => `<li>${face(s)}<span>${name(s)}</span><b>${n[s]}</b><div><i style="width:${(n[s] / top) * 100}%"></i></div></li>`)
      .join("")}</ol>${rest ? `<p>${many(rest, "block")} by others.</p>` : ""}`;
}
/** The day in its month, weeks across. */
function month(/** @type {Days} */ days, /** @type {number} */ i, /** @type {(j: number) => string} */ shown) {
  const iso = isoOf(i),
    first = i - +iso.slice(8) + 1,
    size = new Date(Date.UTC(+iso.slice(0, 4), +iso.slice(5, 7), 0)).getUTCDate(),
    lead = (new Date(`${isoOf(first)}T00:00:00Z`).getUTCDay() + 6) % 7,
    P = days.day.price_close;
  const cells = Array.from({ length: size }, (_, k) => first + k)
    .map((j, k) => {
      const at = k ? "" : ` style="grid-column:${lead + 1}"`;
      return j < BORN || j > days.last
        ? `<li${at}><span>${k + 1}</span></li>`
        : `<li${at}><a href="${link(j)}" aria-label="${longDate(j)}"${j === i ? ' aria-current="date"' : ""} style="${shown(j)}">${k + 1}${P[j] > 0 ? `<small>${usd(P[j])}</small>` : ""}</a></li>`;
    })
    .join("");
  const before = first - 1,
    after = first + size,
    to = (/** @type {number} */ j) => (j >= BORN && j <= days.last ? `<a class="inline" href="${link(j)}">${monthName(j)}</a>` : "<span></span>");
  $("#month").innerHTML =
    `<h2>${monthName(i)} ${iso.slice(0, 4)}</h2><p class="under">Its month, in the picture’s colours.</p><div class="month"><ol class="days"><li>Mon</li><li>Tue</li><li>Wed</li><li>Thu</li><li>Fri</li><li>Sat</li><li>Sun</li></ol><ol>${cells}</ol><p>${to(before)}${to(after)}</p></div>`;
}

// ---- The price against the record -----------------------------------------------------------------------------------
function record(/** @type {Days} */ days, /** @type {number} */ i) {
  const box = $("#record"),
    P = days.day.price_close,
    n = days.n,
    a0 = days.priced;
  if (i < a0)
    return void (box.innerHTML = `<h2>Bitcoin had no price yet</h2><p class="under">The first one here is ${usd(P[a0])}, on <a class="inline" href="${link(a0)}">${longDate(a0)}</a>, ${many(a0 - i, "day")} later.</p>`);
  const p = P[i],
    top = days.peak[i],
    topDay = days.peakDay[i],
    isTop = topDay === i;
  let over = -1;
  for (let j = i + 1; j < n; j++)
    if (P[j] > top) {
      over = j;
      break;
    }
  let lower = 0;
  const closed = Math.min(n, days.today), // Today hasn't.
    later = closed - 1 - i;
  for (let j = i + 1; j < closed; j++) if (P[j] < p) lower++;
  const before = isTop && i > a0 ? `The one before was ${usd(days.peak[i - 1])}, on ${longDate(days.peakDay[i - 1])}. ` : "";
  const until =
    over > 0
      ? `The price closed above it on <a class="inline" href="${link(over)}">${longDate(over)}</a>, ${many(over - i, "day")} later.`
      : isTop
        ? "No day has closed higher since."
        : `No day has closed above it since.`;
  const after = later < 1
    ? ""
    : ` ${lower ? `It closed lower than ${usd(p)} on ${count(lower)} of the ${many(later, "day")} since.` : `It has not closed lower than ${usd(p)} since.`}`;
  box.innerHTML = `<h2>${isTop ? "A new highest close" : standing(days, i)}</h2><p class="under">${isTop ? before : `The highest close until then was ${usd(top)}, on <a class="inline" href="${link(topDay)}">${longDate(topDay)}</a>. `}${until}${after}</p><div class="chart"></div><p class="reading">The line is each day’s close, the step above it the highest so far.</p>`;
  const view = /** @type {HTMLElement} */ (box.querySelector(".chart")),
    read = /** @type {HTMLElement} */ (box.querySelector(".reading"));
  let W = 1,
    picked = -1;
  const x = (/** @type {number} */ j) => ((j - a0) / (n - 1 - a0)) * W;
  chart(view, () => {
    W = view.clientWidth;
    const H = view.clientHeight - 22,
      lo = Math.log(P[a0] * 0.7),
      hi = Math.log(days.peak[n - 1] * 1.35),
      y = (/** @type {number} */ v) => H - ((Math.log(v) - lo) / (hi - lo)) * H,
      every = Math.max(1, Math.floor((n - a0) / W));
    let line = "",
      step = `M0 ${y(days.peak[a0]).toFixed(1)}`,
      was = days.peak[a0];
    for (let j = a0; j < n; j += every) line += `${line ? "L" : "M"}${x(j).toFixed(1)} ${y(P[j]).toFixed(1)}`;
    for (let j = a0; j < n; j++) if (days.peak[j] !== was) ((was = days.peak[j]), (step += `H${x(j).toFixed(1)}V${y(was).toFixed(1)}`));
    step += `H${W}`;
    const X = x(i),
      ys = (W > 600 ? [2011, 2013, 2015, 2017, 2019, 2021, 2023, 2025] : [2012, 2016, 2020, 2024])
        .map((q) => `<text x="${x(AT[q - 2009][0])}" y="${H + 18}" text-anchor="middle">${q}</text>`)
        .join("");
    const prices = [1, 100, 10000]
      .map((v) => `<path d="M0 ${y(v)}H${W}" stroke="var(--ink)" opacity=".13"/><text x="0" y="${y(v) - 5}">${usd(v).replace(".00", "")}</text>`)
      .join("");
    view.innerHTML = `<svg width="${W}" height="${H + 22}" aria-hidden="true">${prices}<path d="${step}V${H}H0Z" fill="var(--bare)" opacity=".7"/><path d="${step}" fill="none" stroke="#f7931a" stroke-width="1.75"/><path d="${line}" fill="none" stroke="var(--ink)" stroke-width="1.5" stroke-linejoin="round"/>
      ${p < top ? `<path d="M${X} ${y(p)}V${y(top)}" stroke="#f7931a" stroke-width="2.5"/>` : ""}<circle cx="${X}" cy="${y(p)}" r="7" fill="${css(heat(p / top))}" stroke="var(--ink)" stroke-width="2"/>${ys}<path class="at" stroke="var(--ink)"${picked < 0 ? "" : ` d="M${x(picked)} 0V${H}"`}/></svg>`;
  });
  const slide = (/** @type {PointerEvent} */ e) => {
    const r = view.getBoundingClientRect(),
      X = Math.max(0, Math.min(r.width, e.clientX - r.left)),
      j = Math.min(n - 1, a0 + Math.round((X / r.width) * (n - 1 - a0)));
    picked = j;
    view.querySelector(".at")?.setAttribute("d", `M${x(j)} 0V${view.clientHeight - 22}`);
    read.innerHTML = `<a class="inline" href="${link(j)}">${longDate(j)}</a>, ${usd(P[j])}. ${standing(days, j)}.`;
  };
  view.addEventListener("pointerdown", slide);
  view.addEventListener("pointermove", slide);
}

// ---- How it compares, what was near ----------------------------------------------------------------------------------
function compare(/** @type {Days} */ days, /** @type {number} */ i) {
  const box = $("#compare");
  if (i < 8 || i >= days.today) return void box.remove();
  const rows = [],
    from = Math.max(8, i - 182),
    to = Math.min(days.today, i + 183);
  for (const m of MEASURES) {
    const v = days.day[m.id],
      x = v[i],
      start = m.id === "price_close" ? days.priced : m.id === "move" ? days.priced + 1 : 0;
    if (i < start || !Number.isFinite(x)) continue;
    const near = v.slice(Math.max(from, start), to),
      under = near.filter((q) => q < x).length,
      same = near.filter((q) => q === x).length;
    rows.push(`<li><span>${m.name}</span><b>${m.unit(x)}</b><div class="scale"><i style="left:${(((under + same / 2) / near.length) * 100).toFixed(1)}%"></i></div></li>`);
  }
  box.innerHTML = `<h2>The day among its neighbours</h2><p class="under">Each mark shows where this day ranks in the year around it: lowest at the left, highest at the right. A day with every mark near the middle was ordinary.</p><ol class="measures">${rows.join("")}</ol>`;
}
function around(/** @type {Days} */ days, /** @type {number} */ i) {
  const L = days.landmarks,
    later = L.filter((l) => l.i > i).slice(-3),
    earlier = L.filter((l) => l.i < i).slice(0, 6 - later.length);
  $("#around").innerHTML =
    `<h2>The landmarks before and after</h2><p class="under">Newest first. An underlined one happened outside the chain and opens its source.</p><ol class="list full">${[...later, ...earlier].map((l) => landmarkRow(days, l, `${many(Math.abs(l.i - i), "day")} ${l.i > i ? "later" : "earlier"}`)).join("")}</ol>`;
}
/** A day in a list: its colour, its date, what it is known for. The date opens the day; so does the text, unless it happened outside the chain: then it opens its source. */
export function row(/** @type {Days} */ days, /** @type {number} */ i, /** @type {string} */ text, more = "", source = "", date = shortDate) {
  const h = days.height(i);
  return `<li><i style="background:${h === null ? "var(--bare)" : css(heat(h))}"></i><a class="on" href="${link(i)}" aria-label="${longDate(i)}">${date(i)}</a><p><a${source ? ` class="src" href="${source}" title="${host(source)}"` : ` href="${link(i)}"`}>${text}</a>${more ? ` <small>${more}</small>` : ""}</p></li>`;
}
const landmarkRow = (/** @type {Days} */ days, /** @type {Days["landmarks"][number]} */ l, more = "") =>
  row(days, l.i, l.text, more, l.outside ? l.link : "");

// ---- Make it yours, pass it on ----------------------------------------------------------------------------------------
function mine_(/** @type {Days} */ days, /** @type {number} */ i, /** @type {string} */ iso) {
  const box = $("#keep"),
    name = yours()[iso] ?? "";
  box.innerHTML = `<div class="keep"><div><h2>Name this day</h2><p class="under">A first purchase, a birthday: its name stands over the date whenever you open it here.</p>
      <div><form><input name="name" maxlength="40" autocomplete="off" enterkeyhint="done" placeholder="First purchase" aria-label="A name for this day" value="${safe(name)}"/><button class="act">Save</button></form>
      <p class="note" id="kept">${name ? "Saved." : ""} Kept in this browser only. A link you share never carries it.</p></div></div>
    <div><h2>Send this day</h2><p class="under">A picture and a link that opens here.</p><div><canvas class="card" width="1200" height="630" role="img" aria-label="A card of ${longDate(i)}"></canvas>
      <button class="act" id="share">Copy the link</button> <button class="act plain" id="save">Save the picture</button><p class="note" id="sent"></p></div></div></div>`;
  const form = /** @type {HTMLFormElement} */ (box.querySelector("form")),
    input = /** @type {HTMLInputElement} */ (form.elements.namedItem("name"));
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const v = input.value.trim(),
      ok = keep(iso, v);
    $("#kept").textContent = !ok
      ? "This browser keeps nothing for this site, so the name wasn’t saved."
      : `${v ? "Saved." : "Removed."} Kept in this browser only. A link you share never carries it.`;
    input.blur();
  });
  const canvas = /** @type {HTMLCanvasElement} */ (box.querySelector(".card")),
    drawn = once(() => days.whole().then(() => card(days, i, canvas)));
  near(box, () => drawn().catch(() => {})); // Tried again, and said, by Save.
  const url = new URL(link(i), location.origin).href,
    title = `${longDate(i)} in Bitcoin`,
    sent = $("#sent"),
    share = $("#share");
  if (typeof navigator.share === "function") share.textContent = "Share the link";
  share.onclick = async () => {
    try {
      if (typeof navigator.share === "function") await navigator.share({ title, url });
      else (await navigator.clipboard.writeText(url), (sent.textContent = "Copied."));
    } catch (e) {
      if (!(e instanceof DOMException && e.name === "AbortError")) sent.textContent = url;
    }
  };
  $("#save").onclick = async () => {
    try {
      await drawn();
    } catch (e) {
      return void (sent.textContent = `The picture could not be made. ${e instanceof Error ? e.message : e}`);
    }
    canvas.toBlob((blob) => {
      if (!blob) return;
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = `bitcoin-${iso}.png`;
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1000);
    });
  };
}
/** The card: a band in the day's colour, its words and Bitview's mark as on every card of the site, over the whole picture with this day lit. */
async function card(/** @type {Days} */ days, /** @type {number} */ i, /** @type {HTMLCanvasElement} */ canvas) {
  const { CARD, drawMark } = await import("/assets/card.js");
  const c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")),
    S = getComputedStyle(document.body),
    h = days.height(i),
    tone = h === null ? null : heat(h),
    { WIDTH: W, HEIGHT: H, TEXT } = CARD,
    X = CARD.EDGE[0],
    TOP = 270,
    f = "system-ui, sans-serif",
    born = i >= BORN;
  c.fillStyle = S.backgroundColor;
  c.fillRect(0, 0, W, H);
  c.fillStyle = tone ? css(tone) : bareOn(canvas);
  c.fillRect(0, 0, W, TOP);
  const g = gridOf({ width: W, height: H, x0: 0, y0: TOP });
  weave(c, g, days.n, (j) => {
    const v = days.height(j);
    return v === null ? null : heat(v);
  });
  if (born) {
    const x = PLACE[i] * g.day,
      y = g.y0 + YEAR[i] * g.year;
    c.fillStyle = S.color;
    c.fillRect(x + g.day / 2 - 1, TOP, 2, H - TOP);
    c.fillRect(x - 9, y - 7, g.day + 18, g.year + 11);
    c.fillStyle = tone ? css(tone) : S.backgroundColor;
    c.fillRect(x - 5, y - 3, g.day + 10, g.year + 3);
  }
  c.fillStyle = tone ? css(inkOn(tone)) : S.color;
  c.textBaseline = "alphabetic";
  c.font = `600 76px ${f}`;
  c.fillText(longDate(i), X - 2, 110);
  c.font = `600 ${TEXT + 2}px ${f}`;
  c.fillText(h === null ? (born ? "Before bitcoin had a price" : "Before the first block") : `${usd(days.day.price_close[i])}. ${standing(days, i)}`, X, 164);
  c.font = `500 ${TEXT}px ${f}`;
  const words = (born ? besides(days, i) : "").split(" "),
    lines = [""];
  for (const w of words) {
    const t = `${lines[lines.length - 1]} ${w}`.trim();
    if (c.measureText(t).width > W - 2 * X) lines.push(w);
    else lines[lines.length - 1] = t;
  }
  lines.slice(0, 2).forEach((t, k) => c.fillText(k === 1 && lines.length > 2 ? t + "…" : t, X, 210 + k * 40));
  await drawMark(c, 1);
}
