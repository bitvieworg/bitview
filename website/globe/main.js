// @ts-check
// Globe: where Bitcoin's mining pools were founded, a pin for each hundredth of the blocks, year by year.
import { failed } from "/assets/read.js";
import { banLine, drawBan } from "./ban.js";
import { openCountry, openPool, redrawCard, setCards } from "./cards.js";
import { key, lacquerOf, paint } from "./colours.js";
import { readNames, readNow, readYears, series } from "./data.js";
import { drawDay, readDay, tellFresh } from "./day.js";
import { drawEarned, earnedWords, readEarned } from "./earned.js";
import { drawFew, ever, fewest, power } from "./few.js";
import { onInks } from "./inks.js";
import { Surface, lost } from "./light.js";
import { drawLives, livesWords } from "./lives.js";
import { planned } from "./pins.js";
import { allDrawn } from "./near.js";
import { drawPlate, plateWords } from "./plate.js";
import { CARD, globe } from "./scene.js";
import { drawShores, lead } from "./shores.js";
import { percent, settled, spelled } from "./words.js";
import { COUNTRIES } from "/assets/pools/places.js";
import { drawYears } from "./years.js";

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
/** The heading over a picture. */
const heading = (/** @type {string} */ id) => /** @type {HTMLElement} */ ($(id).closest("section")?.querySelector("h2"));
/** How often a new block is looked for (ms). */
const EVERY = 20_000;
/** What the globe shows of a year or of the past week. (Before pools signed their blocks there is little to show.) */
const sentence = (/** @type {string} */ label, /** @type {number} */ nameless, running = false) => settled(`A pool is many miners who find blocks of payments together and share what they earn. ${nameless > 0.5 ? `In ${label}, ${nameless > 0.995 ? "no block carried" : `${percent(nameless)} of the blocks didn’t carry`} a pool’s name.` : `Each pin is 1% of ${label}’s blocks${running ? " so far" : ""}, in their pool’s home country. Blocks don’t show where the machines are.`}`);

async function start() {
  // (The longest of its sentences keeps its room: with a shorter one the globe grew under the finger, seen on an iPhone, 12-24.)
  /** @type {HTMLElement} */ ($("line").parentElement).dataset.room = sentence("the past week", 0);
  $("line").textContent = "Reading the week’s blocks…";
  // (The client asks a failing server again for a minute.)
  const late = setTimeout(() => ($("line").textContent = "Still reading the week’s blocks…"), 4_000);
  const image = new Image();
  // (A WebP: Lockdown Mode opens no AVIF, and without this picture there is no page.)
  // (Its preload's own address: the server writes a version into that, and the plain one would load the picture a second time.)
  image.src = /** @type {HTMLLinkElement} */ (document.querySelector('link[href*="/globe/earth-first.webp"]')).href;
  /** @type {import("./data.js").Years} */
  let years;
  /** @type {import("./data.js").Frame} */
  let now;
  /** @type {import("./day.js").Block[]} */
  let blocks;
  /** @type {import("./earned.js").Earned[]} */
  let earned;
  try {
    const names = readNames(), day = Promise.all([readDay(), names]).then(([blocks]) => (tellFresh($("fresh"), blocks), blocks));
    [years, now, blocks, earned] = await Promise.all([names.then(readYears), readNow(), day, readEarned(), image.decode().catch((cause) => Promise.reject(new Error("The picture of the Earth didn’t arrive.", { cause }))), document.fonts.load("640 16px Archivo").catch(() => {})]);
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
    $("line").textContent = CARD ? "Each pin is 1% of the past week’s blocks" : sentence(label, nameless, at === frames.length - 2);
  }
  const world = globe($("now"), earth, { moved: (to) => ((at = to), say()), slid: (t) => scale?.slid(t), asked: openCountry });
  const plans = planned(frames);
  world.fill(plans);
  scale = drawYears($("years"), years.frames.length, world);

  // (The globe is seen before anything under it is drawn.)
  await new Promise((next) => requestAnimationFrame(() => setTimeout(next)));
  /** @type {any} */ (window).bitviewLaunch?.ready();

  // ── Below ── (each picture drawn once for its size: nothing is drawn while a finger scrolls)
  const week = () => now, day = drawDay($("day"), { line: $("day-line"), steps: $("day-steps"), told: $("day-told"), newest: $("day-newest"), tally: $("day-tally"), fresh: $("fresh") }, blocks, earth), lives = drawLives($("lives"), years, week);
  /** Those that a new block changes. */
  const few = drawFew($("few"), week, earth), pictures = [drawShores($("shores"), years, week), drawPlate($("plate"), years, week), lives, few];
  const still = [drawBan($("ban"), years, plans.stands, earth), drawEarned($("earned"), $("earned-choice"), earned, earth)];
  /** The words that a new block may change. */
  function title() {
    const { some } = fewest(now), told = { shores: lead(years, now), plate: plateWords(years, now), earned: earnedWords(earned), lives: livesWords(years, now) };
    for (const [id, { title, line }] of Object.entries(told)) [heading(id).textContent, $(`${id}-line`).textContent] = [title, settled(line)];
    $("lives-all").textContent = told.lives.all;
    $("ban-line").textContent = settled(banLine(years));
    $("few-line").textContent = settled(power(some));
    $("few-ever").textContent = settled(ever(years, now));
    heading("few").textContent = `${spelled(some).replace(/^./, (letter) => letter.toUpperCase())} ${some === 1 ? "pool finds" : "pools find"} more than half of Bitcoin’s blocks`;
  }
  title();
  lives();
  $("few-key").innerHTML = key();
  $("run").style = paint(lacquerOf(COUNTRIES.CN));
  for (const id of ["few", "plate", "lives"]) $(id).addEventListener("click", ({ target }) => {
    const { pool, country } = /** @type {HTMLElement} */ (target).closest("button")?.dataset ?? {};
    if (pool) openPool(pool);
    else if (country) openCountry(country);
  });
  const all = () => (world.redraw(), redrawCard(), day.draw(), [...pictures, ...still].forEach((draw) => draw()));
  onInks(() => (earth.relight(), all()));
  // The Earth at its sharpest, eight times the first one's bytes: asked for once the globe stands, so nothing waits for it.
  const sharp = new Image();
  sharp.src = import.meta.resolve("/globe/earth.webp");
  // (Then the pictures with an Earth in them, a moment apart, so that the page answers a finger between two. If it fails, the first one stays.)
  const sharpened = sharp.decode().then(async () => {
    (earth.image = sharp), earth.restore(), world.redraw();
    for (const draw of [day.draw, few, ...still]) await new Promise((next) => setTimeout(next)), draw();
  }).catch(console.warn);
  // Before anything answers a hand, or is seen again, the pictures must still be there.
  for (const moment of ["pageshow", "focus", "visibilitychange", "scrollend", "pointerdown", "keydown"]) addEventListener(moment, () => void (lost() && (earth.restore(), all())), { capture: true, passive: true });

  // ── A new block, looked for while the page is in sight ──
  let asking = false;
  async function look() {
    if (document.hidden) return;
    // (Before anything is asked: the time goes on with no line too.)
    day.tick();
    if (asking) return;
    asking = true;
    try {
      const [{ start }] = await series(["block_pool"], "index=height&start=-1");
      // (Against what the page shows: one whose read fails is asked for again at the next look.)
      if (start > blocks[blocks.length - 1].height) {
        [now, blocks] = await Promise.all([readNow(), readDay()]);
        frames[frames.length - 1] = now;
        world.fill(planned(frames));
        day.fill(blocks);
        title();
        pictures.forEach((draw) => draw());
      }
    } catch {
      // (The next look tells.)
    }
    asking = false;
  }
  setInterval(look, EVERY);
  document.addEventListener("visibilitychange", look);

  // (A year's own address: ?year=2014.)
  const asked = Number(new URLSearchParams(location.search).get("year")) - Number(frames[0].label);
  if (asked >= 0 && asked < frames.length) world.seek(asked);
  await new Promise(requestAnimationFrame);
  await sharpened;
  await allDrawn();
  document.documentElement.removeAttribute("data-drawing");
}
start();
