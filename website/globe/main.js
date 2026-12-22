// @ts-check
// Globe: a pin for each block found, at the head office its pool names, on one globe; the same pins where the pools began
// on another; the pins with nowhere to stand in heaps; the latest blocks, live; every country's share month by month.
import { failed, json } from "/assets/read.js";
import { COUNTRIES, PLACES, POOLS } from "/assets/pools/places.js";
import { axis, bearing, land, seen, settle, sum, unit, view } from "./earth.js";
import { drawHeaps, noise } from "./heaps.js";
import { onInks } from "./inks.js";
import { drawMonths, readMonths } from "./months.js";
import { listPools } from "./pools.js";
import { held, keepPlace } from "./reading.js";
import { ARROW, globe } from "./scene.js";
import { count, escaped, percent } from "./words.js";

/** @typedef {import("./scene.js").Plan} Plan */
/** @typedef {import("./scene.js").Pinned} Pinned */
/**
 * The blocks of a period: how many, how many one pin stands for, the network's hashes a second (a day's and a week's:
 * past that it changed too much on the way for one number), its pools, most blocks first, and what each pin is.
 * @typedef {{ key: string, total: number, per: number, hashrate?: number, slugs: string[], blocksOf: (slug: string) => number, nameOf: (slug: string) => string, pinned: Pinned[] }} Period
 */
/** @typedef {{ height: number, slug: string, time: number }} Block */

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));

// ── What one pin stands for: many machines, one pool, its pin ──

/** Drawn for the room it has: a wider one holds more machines, not larger ones. */
function drawOne(/** @type {ResizeObserverEntry[]} */ [{ contentRect: { width, height } }]) {
  if (!height) return; // Its section isn't laid out yet: it is told again when it is.
  const one = $("one"), wide = Math.round((290 * width) / height), middle = wide / 2, columns = Math.round(wide / 29.3), step = wide / columns;
  const machines = Array.from({ length: columns * 4 }, (_, i) => {
    const x = step * ((i % columns) + 0.5) + noise(i) * 10 - 5, y = 36 + Math.floor(i / columns) * 24 + noise(i + 50) * 8;
    return `<path class="wire" d="M${x} ${y + 5}Q${x} 146 ${middle} 172"/><rect class="machine" x="${x - 5}" y="${y - 5}" width="10" height="10" rx="1.5"/>`;
  }).join("");
  one.setAttribute("viewBox", `0 0 ${wide} 290`);
  one.innerHTML = `<text x="${middle}" y="14" text-anchor="middle">machines, anywhere</text>${machines}<rect class="office" x="${middle - 70}" y="160" width="140" height="34" rx="3"/><text class="on" x="${middle}" y="182" text-anchor="middle">one pool</text><path class="link" d="M${middle} 194V206"/><path class="stem" d="M${middle} 226V284"/><circle cx="${middle}" cy="220" r="12"/><text x="${middle + 21}" y="226">the pool’s pin</text>`;
}
new ResizeObserver(drawOne).observe($("one"));

// ── A period's blocks, and where their pins stand ──

/** The periods, as the sentence over the globe says them. */
const PERIODS = /** @type {Record<string, string>} */ ({ "24h": "this past day", "1w": "this past week", "1m": "this past month", "1y": "this past year", all: "since 2009" });
/** More pins than this no longer tell apart: past it, a pin stands for 5 blocks, 10, 20, 50 … of one pool's. */
const MOST = 1100;
/** A country with at least this share has a label. */
const LABELLED = 0.05;

/** @returns {Promise<Period>} */
async function readPeriod(/** @type {string} */ key) {
  const { blockCount: total, pools, ...rates } = await json(`/api/v1/mining/pools/${key}`), bySlug = new Map(pools.map((/** @type {any} */ pool) => [pool.slug, pool]));
  const nameOf = (/** @type {string} */ slug) => (slug === "unknown" ? "No pool’s name on it" : (bySlug.get(slug)?.name ?? slug)), blocksOf = (/** @type {string} */ slug) => bySlug.get(slug)?.blockCount ?? 0;
  const slugs = [...bySlug.keys()].filter(blocksOf).sort((a, b) => blocksOf(b) - blocksOf(a) || a.localeCompare(b));
  let per = 1;
  for (let i = 0; total / per > MOST; i++) per = [1, 2, 5][i % 3] * 10 ** Math.floor(i / 3);
  /** @type {Pinned[]} */
  let pinned;
  if (per === 1) {
    const { start, data } = await json(`/api/series/block_pool/height?start=-${total}`);
    pinned = data.map((/** @type {string} */ slug, /** @type {number} */ i) => ({ slug, name: nameOf(slug), height: start + i }));
  } else pinned = slugs.flatMap((slug) => Array.from({ length: Math.round(blocksOf(slug) / per) }, () => ({ slug, name: nameOf(slug) })));
  return { key, total, per, hashrate: { "24h": rates.lastEstimatedHashrate, "1w": rates.lastEstimatedHashrate1w }[key], slugs, blocksOf, nameOf, pinned };
}

/** Where a pool's office is, or where it began. */
const placeOf = (/** @type {string} */ slug, /** @type {"office" | "began"} */ which) => POOLS[slug]?.[which]?.place;
/** Where every pin stands, by its pool's office or by where it began. @returns {Plan} */
function plan(/** @type {Period} */ { pinned, slugs, blocksOf, total }, /** @type {"office" | "began"} */ which) {
  const rank = new Map(slugs.map((slug, i) => [slug, i])), order = (/** @type {number} */ i) => rank.get(pinned[i].slug) ?? 0;
  // (A pool's pins stand together, the largest pool's in the middle of its place.)
  const placed = [...pinned.keys()].filter((i) => placeOf(pinned[i].slug, which)).sort((a, b) => order(a) - order(b) || a - b);
  const places = placed.map((i) => /** @type {keyof typeof PLACES} */ (placeOf(pinned[i].slug, which))), sites = settle(places.map((key) => ({ key, at: unit(...PLACES[key].at) })));
  const pins = /** @type {import("./scene.js").Placed[]} */ (pinned.map(() => ({})));
  placed.forEach((i, k) => (pins[i] = { at: sites[k], country: COUNTRIES[PLACES[places[k]].country], city: PLACES[places[k]].city.split(",")[0] }));

  const shares = /** @type {Record<string, number>} */ ({});
  let left = 0;
  for (const slug of slugs) {
    const place = placeOf(slug, which), share = blocksOf(slug) / total;
    if (place) shares[COUNTRIES[PLACES[place].country]] = (shares[COUNTRIES[PLACES[place].country]] ?? 0) + share;
    else left += share;
  }
  const at = pins.flatMap((pin) => (pin.at ? [pin.at] : [])), middleOf = (/** @type {string} */ name) => sum(pins.flatMap((pin) => (pin.at && pin.country === name ? [pin.at] : [])));
  const large = Object.keys(shares).filter((name) => shares[name] >= LABELLED).sort((a, b) => shares[b] - shares[a]), turns = axis(...large.slice(0, 2).map(middleOf));
  const countries = large.map((name) => ({ name, share: shares[name], at: bearing(turns, middleOf(name)) }));
  // It opens on the country from which most pins are in sight, or a little past it where that brings more of them well into view.
  const inSight = (/** @type {number} */ turn, deep = 0) => at.filter((v) => seen(view(turns, turn), v)[2] > deep).length, PAST = 0.42;
  const front = countries.toSorted((a, b) => inSight(b.at) - inSight(a.at))[0];
  // (Turning back to it is turning back to the view the page opened on.)
  if (front && inSight(front.at + PAST, 0.3) > inSight(front.at, 0.3)) front.at += PAST;
  const open = front?.at ?? 0, round = (/** @type {{ at: number }} */ country) => (country.at - open + 4.5 * Math.PI) % (2 * Math.PI);
  return { pins, axis: turns, open, countries: countries.sort((a, b) => round(a) - round(b)), left, shares };
}

/** The pools with no head office known, a heap each; those with under one block in a hundred share the last. */
function heapsOf(/** @type {Period} */ { slugs, blocksOf, nameOf, total, per }) {
  const none = slugs.filter((slug) => !placeOf(slug, "office")), [large = [], few = []] = [true, false].map((big) => none.filter((slug) => blocksOf(slug) >= total / 100 === big));
  const heaps = large.map((slug) => ({ name: nameOf(slug), blocks: blocksOf(slug) }));
  if (few.length) heaps.push({ name: few.length === 1 ? nameOf(few[0]) : `${few.length} others`, blocks: few.reduce((all, slug) => all + blocksOf(slug), 0) });
  return heaps.map((heap) => ({ ...heap, pins: Math.max(1, Math.round(heap.blocks / per)) }));
}

// ── What the page shows ──

/** What the page still waits for: once all three are drawn, so is the page. */
const waits = new Set(["period", "latest", "months"]);
const drew = (/** @type {string} */ part) => waits.delete(part) && !waits.size && document.documentElement.removeAttribute("data-drawing");

const period = /** @type {HTMLSelectElement} */ ($("period"));
/** @type {{ office: ReturnType<typeof globe>, began: ReturnType<typeof globe> }} */
let globes;
let shown = /** @type {Period | undefined} */ (undefined), asked = 0;
const redrawHeaps = () => shown && drawHeaps($("heaps"), heapsOf(shown), globes.office.radius());

/** Draws all that follows the period. After `was`, the same period a moment ago, the blocks found since rise. */
function show(/** @type {Period} */ now, /** @type {Period | undefined} */ was = undefined) {
  shown = now;
  const office = plan(now, "office"), began = plan(now, "began"), top = was?.pinned.at(-1)?.height ?? Infinity;
  const late = [...now.pinned.keys()].filter((i) => (now.pinned[i].height ?? 0) > top).reverse(), newest = now.pinned[late[0]], words = PERIODS[now.key];
  const found = (/** @type {Plan} */ { pins }, /** @type {string} */ note) => (newest ? { pins: new Set(late.filter((i) => pins[i].at)), note } : undefined);
  const lead = now.key === "all" ? "Every block since 2009, where its pool began" : `${words[0].toUpperCase()}${words.slice(1)}’s blocks, where their pools began`, pin = now.per === 1 ? "a block" : `${count(now.per)} blocks`;
  globes.office.fill(office, now.pinned, `Each pin is ${pin} found`, `<a class="label" data-side="down" href="/globe/no-head-office/"><b>${percent(office.left)}</b><span>not known${ARROW}</span></a>`, { keep: Boolean(was), found: newest && found(office, `Just found: ${newest.name}, block ${count(/** @type {number} */ (newest.height))}`) });
  globes.began.fill(began, now.pinned, lead, `<p class="label"><b>${percent(began.left)}</b><span>not known</span></p>`, { keep: Boolean(was), found: found(began, lead) });
  /** @type {Element} */ ($("no-head-office").querySelector("h2")).textContent = `No head office is known for ${percent(office.left)} of blocks`;
  redrawHeaps();
  $("pools-lead").textContent = `Each dot is ${pin} found ${words}.${now.hashrate ? " EH/s is computing power: 1 EH/s is a billion billion tries a second at finding a block." : ""}`;
  $("pools").innerHTML = listPools(now);
}

period.innerHTML = Object.entries(PERIODS).map(([key, words]) => `<option value="${key}">${words}</option>`).join("");
period.value = "1w";
period.addEventListener("change", async () => {
  const turn = ++asked;
  try {
    const now = await readPeriod(period.value);
    if (turn === asked) show(now);
  } catch {
    if (turn !== asked) return;
    period.value = shown?.key ?? "1w";
    globes.office.tell("That period can’t be read just now.");
  }
});

// ── The latest blocks: asked for every 20 seconds while the page is in sight, the period read again when there is one more ──

const ROWS = 5, EVERY = 20_000, QUIET = 3600;
let latest = /** @type {Block[]} */ ([]), asking = false;
const ago = (/** @type {number} */ time) => {
  const minutes = Math.max(0, Math.floor((Date.now() / 1000 - time) / 60)), hours = Math.floor(minutes / 60);
  return minutes < 1 ? "just now" : hours < 1 ? `${minutes} min ago` : `${hours} h${minutes % 60 ? ` ${minutes % 60} min` : ""} ago`;
};
const keyOf = (/** @type {Block} */ { height, slug, time }) => [height, slug, time].join();

async function look() {
  if (document.hidden || asking) return;
  asking = true;
  try {
    // (One more than the rows shown: the last stays out of sight until the one above it leaves.)
    const [pools, times] = await json(`/api/series/bulk?series=block_pool,timestamp&index=height&start=-${ROWS + 1}`);
    const now = /** @type {Block[]} */ (pools.data.map((/** @type {string} */ slug, /** @type {number} */ i) => ({ height: pools.start + i, slug, time: times.data[i] })).reverse());
    // (Where a pin is one block, the last pin says whether the globe has the newest; else the list does.)
    const last = shown?.pinned.at(-1)?.height;
    if (shown && (last ? last < now[0].height : latest.length && keyOf(now[0]) !== keyOf(latest[0]))) {
      const was = shown, next = await readPeriod(was.key);
      // (Not over another period, drawn while this one was read.)
      if (shown === was) held(() => show(next, was));
    }
    latest = now;
    $("behind").textContent = Date.now() / 1000 - latest[0].time > QUIET ? "No block for over an hour: it happens every few days." : "";
    drew("latest");
  } catch {
    $("behind").textContent = "New blocks can’t be read just now.";
  } finally {
    asking = false;
  }
  listLatest();
}
/** The rows are kept, so only a block that wasn't there comes in, once: a row put back in the page would come in again. */
function listLatest() {
  const list = $("latest"), had = new Map([...list.children].map((row) => [/** @type {HTMLElement} */ (row).dataset.key, row]));
  if (latest.map(keyOf).join() !== [...had.keys()].join()) list.replaceChildren(...latest.map((block) => {
    let row = had.get(keyOf(block));
    if (row) row.classList.remove("new");
    else {
      const place = placeOf(block.slug, "office"), known = block.slug !== "unknown";
      row = document.createElement("li");
      /** @type {HTMLElement} */ (row).dataset.key = keyOf(block);
      row.classList.toggle("new", had.size > 0);
      row.innerHTML = `<b>${escaped(shown?.nameOf(block.slug) ?? block.slug)}</b><b>${count(block.height)}</b><span>${place ? PLACES[place].city : known ? "No head office known" : ""}</span><span></span>`;
    }
    return row;
  }));
  latest.forEach(({ time }, i) => (/** @type {Element} */ (list.children[i].lastElementChild).textContent = ago(time)));
}

// ── The start ──

/** Says in `host` that a read failed, with a Try again. */
const say = (/** @type {HTMLElement} */ host, /** @type {unknown} */ error, /** @type {() => void} */ again) =>
  host.replaceChildren(...failed(error, () => {
    host.textContent = "Loading…";
    again();
  }, "again"));

async function months() {
  let read;
  try {
    read = await readMonths();
  } catch (error) {
    return say($("months-failed"), error, months);
  }
  $("months-failed").replaceChildren();
  drawMonths($("months"), read);
  drew("months");
}
async function start() {
  let topology, now;
  try {
    // (The names on the globe are drawn in the page's face; refused, in the next one.)
    [topology, now] = await Promise.all([json("/modules/world-atlas/2.0.2/countries-110m.json"), readPeriod("1w"), document.fonts.load("640 20px Archivo").catch(() => {})]);
  } catch (error) {
    $("said").textContent = "";
    document.body.classList.add("failed");
    return say($("failure"), error, start);
  }
  document.body.classList.remove("failed");
  $("failure").replaceChildren();
  const world = land(topology);
  globes = { office: globe($("now"), world), began: globe($("where-they-began"), world) };
  show(now);
  drew("period");
  onInks(redrawHeaps);
  new ResizeObserver(redrawHeaps).observe($("now"));
  // (After the globes and the heaps: it measures the page once they have their new sizes.)
  keepPlace($("now"));
  look();
  setInterval(look, EVERY);
  document.addEventListener("visibilitychange", look);
}
start();
months();
