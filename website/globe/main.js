// @ts-check
// Globe: where Bitcoin's mining pools were founded, a pin for each hundredth of the blocks, year by year.
import { failed } from "/assets/read.js";
import { aloneWords, drawAlone, readAlone } from "./alone.js";
import { banWords, drawBan } from "./ban.js";
import { openCountry, openPool, redrawCard, setCards } from "./cards.js";
import { key } from "./colours.js";
import { codeOf, readNames, readNow, readYears, series } from "./data.js";
import { drawDay, readDay, tellFresh } from "./day.js";
import { drawFew, ever, fewest, power } from "./few.js";
import { drawOffices, officeWords } from "./offices.js";
import { onInks } from "./inks.js";
import { Surface, lost } from "./light.js";
import { planned } from "./pins.js";
import { allDrawn } from "./near.js";
import { globe } from "./scene.js";
import { drawShores, lead } from "./shores.js";
import { drawSlow, readSlow } from "./slow.js";
import { drawStorm, readStorms } from "./storm.js";
import { count, percent, settled, spelled } from "./words.js";
import { drawYears } from "./years.js";

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
/** The heading over a picture. */
const heading = (/** @type {string} */ id) => /** @type {HTMLElement} */ ($(id).closest("section")?.querySelector("h2"));
/** How often a new block is looked for (ms). */
const EVERY = 20_000;
/** What a pin is, of the year it stands on. */
const pin = (/** @type {string} */ label, /** @type {boolean} */ running) => `Each pin is 1% of ${label}’s blocks${running ? " so far" : ""}.`;

/** How many of the pools there have been are gone, and how few could be placed. */
function known(/** @type {import("./data.js").Years} */ { pool }, /** @type {import("./data.js").Frame} */ { blocks }) {
  const named = [...pool].filter(([, shares]) => shares.some(Boolean)).map(([slug]) => slug), all = named.length, gone = named.filter((slug) => !blocks.get(slug)).length;
  return `Of the ${all} pools known by name, ${gone} found no block in the past week. Only ${named.filter(codeOf).length} could be traced to a country.`;
}

async function start() {
  $("line").textContent = "Reading the week’s blocks…";
  // (The client asks a failing server again for a minute.)
  const late = setTimeout(() => ($("line").textContent = "Still reading the week’s blocks…"), 4_000);
  const image = new Image();
  image.src = "/globe/earth.webp";
  /** @type {import("./data.js").Years} */
  let years;
  /** @type {import("./data.js").Frame} */
  let now;
  /** @type {import("./day.js").Block[]} */
  let blocks;
  try {
    const names = readNames(), day = Promise.all([readDay(), names]).then(([blocks]) => (tellFresh($("fresh"), blocks), blocks));
    [years, now, blocks] = await Promise.all([names.then(readYears), readNow(), day, image.decode(), document.fonts.load("640 16px Archivo").catch(() => {})]);
  } catch (error) {
    return $("line").replaceChildren(...failed(error, start, "again"));
  } finally {
    clearTimeout(late);
  }
  const earth = new Surface(image), frames = [...years.frames, now];
  let at = -1;
  /** @type {ReturnType<typeof drawYears> | undefined} */
  let scale;
  setCards(() => ({ years, now, earth, at }));
  function say() {
    const { label, nameless } = frames[at];
    /** @type {Element} */ ($("pin").firstElementChild).textContent = pin(label, at === frames.length - 2);
    $("line").textContent = nameless > 0.5 ? `In ${label}, ${nameless > 0.995 ? "no block" : `only ${percent(1 - nameless)} of the blocks`} carried a pool’s name.` : "";
  }
  const world = globe($("now"), earth, { moved: (to) => ((at = to), say()), slid: (t) => scale?.slid(t), asked: openCountry });
  const plans = planned(frames);
  world.fill(plans);
  /** @type {HTMLElement} */ ($("line").parentElement).dataset.globe = "";
  scale = drawYears($("years"), years.frames.length, world);

  // (The globe is seen before anything under it is drawn.)
  await new Promise((next) => requestAnimationFrame(() => setTimeout(next)));

  // ── Below ── (each picture drawn once for its size: nothing is drawn while a finger scrolls)
  const week = () => now, day = drawDay($("day"), { line: $("day-line"), steps: $("day-steps"), told: $("day-told"), tally: $("day-tally"), fresh: $("fresh") }, blocks, earth);
  /** Those that a new block changes. */
  const pictures = [drawShores($("shores"), years, week), drawFew($("few"), week, earth), drawOffices($("offices"), week, earth)];
  /** Those that stay as they are, each once its own numbers are read: one that can't be read says so in its place, and the rest stand. */
  const still = [drawBan($("ban"), years, plans.stands, earth)];
  /** @template T */
  async function part(/** @type {string} */ id, /** @type {() => Promise<T>} */ read, /** @type {(got: T) => () => void} */ draw) {
    try {
      still.push(draw(await read()));
    } catch (error) {
      const fault = Object.assign(document.createElement("div"), { className: "fault" });
      fault.append(...failed(error, () => (fault.remove(), part(id, read, draw))));
      $(id).append(fault);
    }
  }
  const tell = (/** @type {Record<string, string>} */ told) => Object.entries(told).forEach(([id, text]) => ($(id).textContent = settled(text)));
  const parts = [
    part("storm", readStorms, (storms) => drawStorm($("storm"), $("storm-choice"), storms, earth)),
    part("slow", readSlow, (slow) => drawSlow($("slow"), slow, earth)),
    part("alone", readAlone, (alone) => {
      const { title, line, wait, until } = aloneWords(alone);
      heading("alone").textContent = title;
      tell({ "alone-line": line, "alone-wait": wait, "alone-until": until });
      return drawAlone($("alone"), alone, earth);
    }),
  ];
  /** The words that a new block may change. */
  function title() {
    const { some } = fewest(now), told = { shores: lead(years, now), offices: officeWords(now) };
    for (const [id, { title, line }] of Object.entries(told)) [heading(id).textContent, $(`${id}-line`).textContent] = [title, settled(line)];
    $("few-line").textContent = settled(power(some));
    $("few-ever").textContent = settled(ever(years, now));
    heading("few").textContent = `${spelled(some).replace(/^./, (letter) => letter.toUpperCase())} ${some === 1 ? "pool finds" : "pools find"} more than half of Bitcoin’s blocks`;
  }
  title();
  const ban = banWords(years);
  tell({ "ban-line": ban.line, "ban-rest": ban.rest, traced: known(years, now) });
  $("few-key").innerHTML = key();
  $("few").addEventListener("click", ({ target }) => {
    const { pool } = /** @type {HTMLElement} */ (target).closest("button")?.dataset ?? {};
    if (pool) openPool(pool);
  });
  const all = () => (world.redraw(), redrawCard(), day.draw(), [...pictures, ...still].forEach((draw) => draw()));
  onInks(() => (earth.relight(), all()));
  // Before anything answers a hand, or is seen again, the pictures must still be there.
  for (const moment of ["pageshow", "focus", "visibilitychange", "scrollend", "pointerdown", "keydown"]) addEventListener(moment, () => void (lost() && (earth.restore(), all())), { capture: true, passive: true });

  // ── A new block, looked for while the page is in sight ──
  let asking = false, cut = false;
  /** The time went on, with or without an answer. */
  const tick = (/** @type {boolean} */ unheard) => day.tick((cut = unheard));
  async function look() {
    if (document.hidden) return;
    // (Before anything is asked: the time goes on with no line too.)
    tick(cut);
    if (asking) return;
    asking = true;
    try {
      const [{ start }] = await series(["block_pool"], "index=height&start=-1");
      if (cut) tick(false);
      // (Against what the page shows: one whose read fails is asked for again at the next look.)
      const shown = blocks[blocks.length - 1].height;
      if (start > shown) {
        const [week, latest] = await Promise.all([readNow(), readDay()]);
        // (Another server may have answered, one that hasn't the block yet.)
        if (!(latest[latest.length - 1]?.height > shown)) return;
        [now, blocks] = [week, latest];
        frames[frames.length - 1] = now;
        world.fill(planned(frames));
        day.fill(blocks);
        title();
        pictures.forEach((draw) => draw());
      }
    } catch {
      tick(true);
    } finally {
      asking = false;
    }
  }
  await look();
  setInterval(look, EVERY);
  document.addEventListener("visibilitychange", look);

  // (A year's own address: ?year=2014.)
  const asked = Number(new URLSearchParams(location.search).get("year")) - Number(frames[0].label);
  if (asked >= 0 && asked < frames.length) world.seek(asked);
  await Promise.all(parts);
  await new Promise(requestAnimationFrame);
  await allDrawn();
  document.documentElement.removeAttribute("data-drawing");
}
start();
