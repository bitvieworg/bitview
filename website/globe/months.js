// @ts-check
// The monthly chart: a line for each country pools are known to have begun in, all on one scale, and one pin in each at
// the month being read.
import { json } from "/assets/read.js";
import { COUNTRIES, PLACES, POOLS } from "/assets/pools/places.js";
import { ARROW } from "./scene.js";
import { percent } from "./words.js";

/** A share of every block is this high (px), so a row is as tall as its country ever was. */
const WHOLE = 104;
const monthName = new Intl.DateTimeFormat("en-US", { month: "long", year: "numeric", timeZone: "UTC" });
const FIRST_YEAR = 2009;

/** Each country's share of every month's blocks since 2009, the largest it ever was first, and the share of pools whose beginning isn't known. */
export async function readMonths() {
  const slugs = Object.keys(POOLS).filter((slug) => POOLS[slug].began?.place);
  const [all, ...pools] = await json(`/api/series/bulk?series=${["block_count", ...slugs.map((slug) => `pool_${slug}_block_count`)].join(",")}&index=month1&start=0`);
  const byCountry = Object.groupBy(slugs.map((slug, i) => ({ country: PLACES[/** @type {keyof typeof PLACES} */ (POOLS[slug].began?.place)].country, blocks: pools[i].data })), ({ country }) => country);
  const known = Object.entries(byCountry).map(([code, l]) => ({ name: COUNTRIES[/** @type {keyof typeof COUNTRIES} */ (code)], shares: all.data.map((/** @type {number} */ total, /** @type {number} */ month) => l.reduce((found, { blocks }) => found + (blocks[month] ?? 0), 0) / total) }));
  known.sort((a, b) => Math.max(...b.shares) - Math.max(...a.shares));
  return [...known, { name: "", shares: all.data.map((/** @type {number} */ _, /** @type {number} */ month) => 1 - known.reduce((found, { shares }) => found + shares[month], 0)) }];
}

/** Draws the chart into its section. @param {HTMLElement} section @param {Awaited<ReturnType<typeof readMonths>>} rows */
export function drawMonths(section, rows) {
  const find = (/** @type {string} */ selector) => /** @type {HTMLElement} */ (section.querySelector(selector));
  const count = rows[0].shares.length, across = (/** @type {number} */ month) => `${((month + 0.5) / count) * 100}%`, years = /** @type {{ year: number, x: string }[]} */ ([]);
  for (let year = FIRST_YEAR + 1; (year - FIRST_YEAR) * 12 + 6 < count; year += 4) years.push({ year, x: across((year - FIRST_YEAR) * 12 + 6) });
  const drawn = rows.map(({ name, shares }) => {
    const height = Math.max(16, Math.max(...shares) * WHOLE), base = height + 8, line = shares.map((/** @type {number} */ share, /** @type {number} */ month) => `${month + 0.5} ${(height - share * WHOLE).toFixed(1)}`).join("L");
    const guides = years.map(({ x }) => `<line class="guide" x1="${x}" x2="${x}" y2="${base}"/>`).join("") + [0.25, 0.5, 0.75].filter((share) => share * WHOLE < height - 6).map((share) => `<line class="guide" x2="100%" y1="${base - share * WHOLE}" y2="${base - share * WHOLE}"/><text class="scale" x="2" y="${base - 4 - share * WHOLE}">${share * 100}%</text>`).join("");
    const row = document.createElement("div");
    row.className = "row";
    row.innerHTML = `<h3>${name ? `<span>Began in</span> ${name === COUNTRIES.US ? `the ${name}` : name}` : "Not known"}</h3><b></b><svg height="${base}"><svg y="8" height="${height}" viewBox="0 0 ${count} ${height}" preserveAspectRatio="none"><path class="area" d="M0.5 ${height}L${line}V${height}Z"/><path class="line" d="M${line}"/></svg>${guides}<line class="ground" x2="100%" y1="${base}" y2="${base}"/><line class="stem" y1="${base}"/><circle r="6.5"/></svg>`;
    const part = (/** @type {string} */ selector) => /** @type {Element} */ (row.querySelector(selector));
    return { row, shares, base, name: name || "Not known", figure: part("b"), plot: part("svg"), stem: part(".stem"), head: /** @type {SVGElement} */ (part("circle")) };
  });
  const chart = find(".months"), [before, after] = section.querySelectorAll("button"), output = find("output");
  chart.replaceChildren(...drawn.map(({ row }) => row));
  find(".years").innerHTML = `<svg height="22">${years.map(({ year, x }) => `<text x="${x}" y="15">${year}</text>`).join("")}</svg>`;
  before.innerHTML = after.innerHTML = ARROW;

  let month = 0;
  const show = (/** @type {number} */ to) => {
    month = Math.min(count - 1, Math.max(0, to));
    const words = monthName.format(Date.UTC(FIRST_YEAR, month)) + (month === count - 1 ? " so far" : ""), x = across(month);
    output.textContent = words;
    before.disabled = month === 0;
    after.disabled = month === count - 1;
    for (const { shares, base, figure, stem, head } of drawn) {
      const y = String(base - shares[month] * WHOLE);
      figure.textContent = percent(shares[month], 0.1);
      for (const [name, value] of [["x1", x], ["x2", x], ["y2", y]]) stem.setAttribute(name, value);
      head.setAttribute("cx", x);
      head.setAttribute("cy", y);
      head.style.display = shares[month] > 0 ? "" : "none";
    }
    chart.ariaValueNow = String(month);
    chart.ariaValueText = `${words}: ${drawn.filter(({ shares }) => shares[month] > 0).map(({ name, shares }) => `${name} ${percent(shares[month], 0.1)}`).join(", ")}`;
  };
  chart.ariaValueMin = "0";
  chart.ariaValueMax = String(count - 1);
  const point = (/** @type {PointerEvent} */ event) => {
    const { left, width } = drawn[0].plot.getBoundingClientRect();
    show(Math.floor(((event.clientX - left) / width) * count));
  };
  chart.addEventListener("pointerdown", (event) => {
    if (!event.isPrimary) return;
    chart.setPointerCapture(event.pointerId);
    point(event);
  });
  chart.addEventListener("pointermove", (event) => chart.hasPointerCapture(event.pointerId) && point(event));
  chart.addEventListener("keydown", (event) => {
    const to = { ArrowLeft: month - 1, ArrowDown: month - 1, ArrowRight: month + 1, ArrowUp: month + 1, PageDown: month - 12, PageUp: month + 12, Home: 0, End: count - 1 }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    show(to);
  });
  before.addEventListener("click", () => show(month - 1));
  after.addEventListener("click", () => show(month + 1));
  // (The last whole month: the one under way has few blocks yet.)
  show(count - 2);
}
