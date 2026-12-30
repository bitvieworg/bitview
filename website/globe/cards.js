// @ts-check
// A country's card, or a pool's: its share, its pools, its years, and what its place rests on.
import { dated } from "/modules/bitview-charts/dates.js";
import { kindOf, lacquerOf, paint } from "./colours.js";
import { FIRST, inside, nameOf, offGlobe, shareOf, unknownIn } from "./data.js";
import { countryOf, POOLS } from "/assets/pools/places.js";
import { drawLand, drawSea, sized } from "./relief.js";
import { OTHERS, count, escaped, percent } from "./words.js";

const card = /** @type {HTMLDialogElement} */ (document.getElementById("card")), body = /** @type {HTMLElement} */ (card.querySelector(".in"));
/** @type {() => { years: import("./data.js").Years, now: import("./data.js").Frame, earth: import("./light.js").Surface, at: number }} */
let known;
export const setCards = (/** @type {typeof known} */ from) => void (known = from);
/** How many pools a card names before the rest are counted. */
const NAMED = 14;

const site = (/** @type {string} */ url) => new URL(url.replace(/^https?:\/\/web\.archive\.org\/web\/[^/]+\//, "")).hostname.replace(/^www\./, "");
const told = (/** @type {{ says: string, source: string, date: string } | undefined} */ fact, /** @type {string} */ none) => (fact ? `${fact.says}<small>Source: <a href="${escaped(fact.source)}" rel="noopener">${escaped(site(fact.source))}</a>, read ${dated(fact.date, true)}.</small>` : none);

/** The years in the card's picture. */
let charted = /** @type {number[]} */ ([]);
/** The open card's picture, drawn again. */
export const redrawCard = () => card.open && chart(charted);
/** Its years as land in the sea, the past week last, with the year being looked at marked. */
function chart(/** @type {number[]} */ shares) {
  charted = shares;
  const canvas = body.querySelector("canvas"), { years, earth, at } = known();
  if (!canvas) return;
  const { pen, width, height } = sized(canvas), tall = height - 22, highest = Math.max(...shares), most = highest < 0.05 ? Math.max(0.01, Math.ceil(highest * 100 + 0.2) / 100) : Math.min(1, Math.ceil(highest * 10 + 0.4) / 10);
  pen.save();
  pen.beginPath();
  pen.roundRect(0, 0, width, tall, 6);
  pen.clip();
  drawSea(pen, [width, tall], earth.look);
  const across = (/** @type {number} */ m) => (m / (shares.length - 1)) * width, land = new Path2D();
  // (Down to under the picture where there is nothing, so that there's no coast along its foot.)
  shares.forEach((share, m) => land.lineTo(across(m), share > 0.002 ? tall * (1 - share / most) : tall + 9));
  land.lineTo(width + 40, tall * (1 - shares[shares.length - 1] / most));
  land.lineTo(width + 40, tall + 40);
  land.lineTo(0, tall + 40);
  land.closePath();
  drawLand(pen, land);
  // (The year being looked at, when it isn't now.)
  const year = years.frames[at]?.label, x = across(at * 12 + 6);
  pen.fillStyle = "#fff6dc";
  if (year) pen.fillRect(x - 0.75, 0, 1.5, tall);
  Object.assign(pen, { font: "500 13px Archivo, sans-serif", fillStyle: "#f1f5ee", shadowColor: "#02121c", shadowBlur: 4 * devicePixelRatio });
  pen.fillText(percent(most), 8, 17);
  if (year) (pen.textAlign = x > width / 2 ? "right" : "left"), pen.fillText(year, x + (x > width / 2 ? -7 : 7), x < 60 ? 34 : 17);
  pen.restore();
  Object.assign(pen, { font: "500 13px Archivo, sans-serif", fillStyle: getComputedStyle(canvas).color, textAlign: "center" });
  for (let y = 3; y * 12 + 6 < shares.length; y += 4) pen.fillText(String(FIRST + y), across(y * 12 + 6), height - 5);
}
const row = (/** @type {string} */ slug, /** @type {number} */ share, /** @type {string} */ name) => `<li><button type="button" data-pool="${slug}"><i style="--d:${(7 + Math.sqrt(share) * 34).toFixed(1)}px;${paint(kindOf(slug).lacquer)}"></i><span>${escaped(name)}</span><b>${percent(share, 1)}</b></button></li>`;
const countryRow = (/** @type {string} */ name, /** @type {number} */ share) => `<li><button type="button" data-country="${name}"><i style="--d:${(7 + Math.sqrt(share) * 34).toFixed(1)}px;${paint(lacquerOf(name))}"></i><span>${name}</span><b>${percent(share, 1)}</b></button></li>`;
const list = (/** @type {[string, number][]} */ pools, /** @type {number} */ total) => {
  const some = pools.filter(([, n]) => n).sort((a, b) => b[1] - a[1]), rest = some.slice(NAMED);
  return `<ul>${some.slice(0, NAMED).map(([slug, n]) => row(slug, n / total, nameOf(slug))).join("")}</ul>${rest.length ? `<p class="soft">And ${rest.length} more, with ${count(rest.reduce((all, [, n]) => all + n, 0))} blocks between them.</p>` : ""}`;
};

const goBack = (/** @type {string} */ back) => (back ? `<button type="button" class="back" data-back="${back}">${escaped(back.split("|").at(-1) ?? "")}</button>` : "");

/** The frame on the globe, and its time in words. */
function period() {
  const { years, now, at } = known(), frame = years.frames[at];
  return frame ? { frame, words: `in ${frame.label}` } : { frame: now, words: "this past week" };
}
function show(/** @type {string} */ html) {
  body.innerHTML = html;
  body.scrollTop = 0;
  if (card.open) return;
  card.showModal();
  body.focus();
  /** @type {any} */ (window).entryPlace.start(location.href, scrollY, { state: { card: true } });
}
/** Closed by its cross, a press beside it, Escape or the browser's Back, all the same way: the page's address has one step more while it is open. */
const shut = () => history.state?.card ? history.back() : card.close();
addEventListener("popstate", () => card.close());
export function openCountry(/** @type {string} */ name, back = "") {
  const { years, now: week } = known(), { frame, words } = period(), { blocks, total } = frame, all = [...blocks];
  if (!name) {
    const { hundredths, pools, shown } = offGlobe(frame), of = (/** @type {boolean} */ placed) => pools.filter(([slug]) => !!countryOf(slug, "began") === placed), none = of(false), small = [...new Set(of(true).map(([slug]) => countryOf(slug, "began") ?? ""))].map((country) => /** @type {const} */ ([country, shareOf(frame, country)])).sort((a, b) => b[1] - a[1]);
    show(`<h2>${OTHERS}</h2><p class="big"><b>${hundredths}%</b> of the blocks found ${words}</p>${small.length ? `<h3>Other countries</h3><ul>${small.map(([country, share]) => countryRow(country, share)).join("")}</ul>` : ""}<h3>Country not known, ${percent(unknownIn(frame), 1)}</h3><p>No source found says where the pool was founded, or the block carries no pool’s name.</p>${none.length ? list(none, total) : ""}<h3>Their share since ${FIRST}</h3><canvas class="chart" aria-hidden="true"></canvas>`);
    const held = [...shown].map((country) => [...years.countries[country], shareOf(week, country)]), months = Object.values(years.countries)[0].length + 1;
    return chart(Array.from({ length: months }, (_, m) => Math.max(0, 1 - held.reduce((sum, shares) => sum + shares[m], 0))));
  }
  const began = all.filter(([slug]) => countryOf(slug, "began") === name), based = [...week.blocks].filter(([slug]) => countryOf(slug, "office") === name), sum = (/** @type {[string, number][]} */ l) => l.reduce((all, [, n]) => all + n, 0), shares = years.countries[name], first = shares?.findIndex((share) => share > 0) ?? -1;
  show(`${goBack(back)}<h2>${name}</h2>${shares ? `<p class="big"><b>${percent(sum(began) / total, 1)}</b> of the blocks found ${words} came from pools founded here</p><canvas class="chart" aria-hidden="true"></canvas><p>Their first block is from ${FIRST + Math.floor(first / 12)}. In their highest month they found ${percent(Math.max(...shares))} of all blocks. Where a pool was founded doesn’t say where it is now, or where its machines are.</p>${sum(began) ? `<h3>Pools founded here</h3>${list(began, total)}` : ""}` : `<p>No pool listed here is known to have been founded in ${inside(name)}.</p>`}<h3>Pools that say they are here now</h3>${based.length ? `${list(based, week.total)}<p class="soft">Shares of this past week’s blocks.</p>` : `<p>None of the pools listed names a head office in ${inside(name)}.</p>`}`);
  if (shares) chart([...shares, shareOf(week, name)]);
}
export function openPool(/** @type {string} */ slug, back = "") {
  const { years, now: week } = known(), place = POOLS[slug], found = week.blocks.get(slug) ?? 0, share = found / week.total;
  const shares = years.pool.get(slug) ?? [], first = shares.findIndex((n) => n > 0), last = shares.findLastIndex((n) => n > 0), most = Math.max(...shares), yearOf = (/** @type {number} */ month) => FIRST + Math.floor(month / 12), highest = yearOf(shares.indexOf(most));
  // (One that found none this week is told by its best month.)
  const [big, since] = found || first < 0 ? [`<b>${percent(share, 1)}</b> of the blocks found this past week, ${count(found)} of ${count(week.total)}`, first < 0 ? "" : `First block in ${yearOf(first)}. Its highest month had ${percent(most, 0.1)} of all blocks, in ${highest}.`] : [`<b>${percent(most, 0.1)}</b> of all blocks in its highest month, in ${highest}`, `First block in ${yearOf(first)}, last in ${yearOf(last)}. None this past week.`];
  show(`${goBack(back)}<h2>${escaped(nameOf(slug))}</h2><p class="big">${big}</p><canvas class="chart" aria-hidden="true"></canvas><p class="since">${since}</p><h3>Where it was founded</h3><p>${told(place?.began, "No source found.")}</p><h3>Where it says it is</h3><p>${told(place?.office, "No head office found.")}</p><p class="soft">Its machines can stand anywhere: blocks don’t show where.</p>`);
  chart([...shares, share]);
}

body.addEventListener("click", (event) => {
  const button = /** @type {HTMLElement} */ (event.target).closest("button");
  if (!button) return;
  // (`back`: the cards before this one, the last of them the one it goes back to.)
  const { pool, country, back } = button.dataset, before = body.querySelector(".back")?.getAttribute("data-back"), from = `${before ? `${before}|` : ""}${body.querySelector("h2")?.textContent}`;
  if (pool) openPool(pool, from);
  else if (country) openCountry(country, from);
  else if (back) {
    const names = back.split("|"), last = names.pop() ?? "";
    openCountry(last === OTHERS ? "" : last, names.join("|"));
  }
});
// (Pressed beside it, not only let go there: a selection may end outside.)
let beside = false;
card.addEventListener("pointerdown", ({ target }) => (beside = target === card));
card.addEventListener("click", ({ target }) => beside && target === card && shut());
card.addEventListener("cancel", (event) => (event.preventDefault(), shut()));
/** @type {HTMLElement} */ (card.querySelector(".close")).addEventListener("click", shut);
