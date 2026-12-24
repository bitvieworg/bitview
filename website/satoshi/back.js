// @ts-check
// The way back: a desk and one block, then all of them. It's drawn in advance (brain, satoshi/top-4-next), so a phone without WebGL plays it as well:
// a still of the first moment, the film, and a still of the last for when the film doesn't come. It runs once by itself; after that it stands where the hand puts it.
import { json } from "/assets/read.js";
import { dated, monthYear } from "/modules/bitview-charts/dates.js";
/** @typedef {{ time: number, count: number }} Now  `time` in seconds, `count`: how many blocks are lit at it */

const WAIT = 900; // how long the desk stands there first, in milliseconds
const PATIENCE = 5000; // how long the film may take to come before the end is shown without it
const REWIND = 5; // how much faster it goes home than out
const calm = matchMedia("(prefers-reduced-motion: reduce)"), night = matchMedia("(prefers-color-scheme: dark)");

/** @param {HTMLElement} box @param {(now: Now) => void} tell called with every moment shown. Fails when the days can't be read: then nothing moves. */
export async function back(box, tell) {
  const film = /** @type {HTMLVideoElement} */ (box.querySelector("video")), end = /** @type {HTMLImageElement} */ (box.querySelector("img.all")), slider = /** @type {HTMLInputElement} */ (box.querySelector("input"));
  // How many blocks are lit at each tenth of a second of the film, and how many there were by the end of each day.
  /** @type {{ from: string, counts: number[], days: number[] }} */ const { from, counts, days } = await json("./film/count.json", { limit: PATIENCE });
  const last = days.length - 1, start = Date.parse(from), dayAt = (/** @type {number} */ n) => start + n * 864e5;
  const length = (counts.length - 1) / 10;
  let time = calm.matches ? length : 0, name = "", ready = false, bare = false, frame = 0;
  /** What is under way, play or home, or nothing: a hand on the slider ends it, a turn or another light doesn't. The way out is, from the start.
   * @type {(() => void) | null} */ let going = calm.matches ? null : play;

  /** Shows a moment: the stills hold its two ends, the film everything between. @param {number} to @param {boolean} [seek] false while the film itself runs
   * @param {number} [picked] the day the hand chose: on a day without a block the number is the day before's */
  function show(to, seek = true, picked = undefined) {
    time = Math.min(length, Math.max(0, to));
    const at = Math.min(counts.length - 2, Math.floor(time * 10)), part = time * 10 - at, over = time >= length - 0.02, count = Math.round(counts[at] + (counts[at + 1] - counts[at]) * part), day = picked ?? (time ? days.findIndex((d) => d >= count) : 0);
    const desk = time < 0.02 || (bare && !ready); // (neither the film nor its end to be had, as from a server without them: the desk stays)
    box.dataset.at = desk ? "first" : over || !ready ? "last" : "film";
    box.style.setProperty("--far", `${desk ? 0 : Math.min(1, Math.max(0, (time - 5) / 2.2))}`);
    slider.value = `${day}`;
    slider.style.setProperty("--at", `${day / last}`);
    slider.setAttribute("aria-valuetext", dated(dayAt(day), true));
    tell({ time, count });
    if (!ready && time) still();
    if (seek && ready && !film.seeking) film.currentTime = time; // (a phone shows one place after the other: "seeked" asks for the newest)
  }
  let had = "";
  /** The end as a still, read only while there's no film to show it. */
  async function still() {
    if (had === name) return;
    had = name;
    const answer = await fetch(`./film/${name}-last.bin`).catch(() => null);
    bare = !answer?.ok;
    if (answer?.ok) end.src = URL.createObjectURL(new Blob([await answer.arrayBuffer()], { type: "image/webp" }));
    else show(time);
  }
  /** The moment at which a day's last block is lit: the slider is a calendar, the film isn't. @param {number} day */
  function timeOf(day) {
    if (day <= 0 || day >= last) return day <= 0 ? 0 : length;
    const n = days[day], i = counts.findIndex((c) => c >= n);
    return (i - 1 + (n - counts[i - 1]) / (counts[i] - counts[i - 1])) / 10;
  }
  film.addEventListener("seeked", () => { if (film.paused && Math.abs(film.currentTime - time) > 0.02) film.currentTime = time; });

  const pause = () => { cancelAnimationFrame(frame); film.pause(); }, stop = () => { going = null; pause(); };
  film.addEventListener("ended", () => { if (going === play) { stop(); show(length); } });
  function play() {
    stop();
    if (calm.matches || !ready) return show(length);
    going = play;
    film.play().then(() => {
      const step = () => { if (film.paused) return; show(film.currentTime, false); frame = requestAnimationFrame(step); };
      step();
    }, (error) => { if (error.name !== "AbortError") { stop(); show(length); } }); // (refused, as Low Power Mode does when nobody pressed: the end stands there; AbortError is our own stop)
  }
  function home() {
    stop();
    if (calm.matches || !ready) return show(0);
    going = home;
    let was = performance.now();
    const step = (/** @type {number} */ t) => { show(time - Math.max(0, t - was) / 1000 * REWIND); was = t; if (time > 0) frame = requestAnimationFrame(step); else going = null; };
    frame = requestAnimationFrame(step);
  }

  let shown = "";
  const alone = new Promise((done) => setTimeout(done, WAIT));
  /** The film that fits the screen's shape and light, whole, so that the hand never waits for a part of it. Until it's in, the one that's there goes on. */
  function load() {
    const shape = box.clientWidth / box.clientHeight, next = `${shape < 0.68 ? "tall" : shape < 1.2 ? "square" : "wide"}-${night.matches ? "dark" : "light"}`;
    if (next === name) return;
    name = next;
    if (next !== shown) bring(next).catch((error) => { if (!ready) going?.(); throw error; }); // (without a film, play and home show their end)
  }
  async function bring(/** @type {string} */ next) {
    const answer = await fetch(`./film/${next}.bin`); // (an mp4; the server knows no such type)
    if (!answer.ok) throw new Error(`satoshi: the film ${next} answered ${answer.status}`);
    const data = new Blob([await answer.arrayBuffer()], { type: "video/mp4" });
    if (name !== next || shown === next) return; // (turned meanwhile, or there and back)
    pause(); ready = false; shown = next;
    if (film.src) URL.revokeObjectURL(film.src);
    film.src = URL.createObjectURL(data);
    await new Promise((done, failed) => { film.onloadeddata = done; film.onerror = () => failed(new Error(`satoshi: the film ${next} can't be played`)); film.load(); });
    clearTimeout(late); ready = true;
    show(time);
    await alone;
    if (ready) going?.();
  }
  slider.max = `${last}`;
  const [one, all] = /** @type {NodeListOf<HTMLButtonElement>} */ (box.querySelectorAll("[data-go]"));
  one.textContent = monthYear(start, true); all.textContent = monthYear(dayAt(last), true);
  load();
  show(time);
  // A film that is slow doesn't leave a visitor at the first block: the end is there without it.
  const late = setTimeout(() => going?.(), PATIENCE);
  // (Its width alone: the height is also a browser's bar coming and going, for which nothing here may change.)
  let width = box.clientWidth;
  new ResizeObserver(() => { if (width !== (width = box.clientWidth)) load(); }).observe(box);
  night.addEventListener("change", load);

  slider.addEventListener("input", () => { stop(); const day = Number(slider.value); show(timeOf(day), true, day); });
  one.addEventListener("click", home);
  all.addEventListener("click", () => { if (time >= length - 0.02) show(0); play(); });
  // A finger sideways on the picture does the same; up and down it moves the page, as everywhere.
  const picture = /** @type {HTMLElement} */ (box.querySelector(".picture"));
  /** @type {{ x: number, time: number } | null} */ let held = null;
  picture.addEventListener("pointerdown", (e) => { if (!e.button) held = { x: e.clientX, time }; });
  picture.addEventListener("pointermove", (e) => {
    if (!held || (!picture.hasPointerCapture(e.pointerId) && Math.abs(e.clientX - held.x) < 8)) return;
    if (!picture.hasPointerCapture(e.pointerId)) { picture.setPointerCapture(e.pointerId); stop(); held = { x: e.clientX, time }; }
    show(held.time + (e.clientX - held.x) / picture.clientWidth * length);
  });
  for (const over of ["pointerup", "pointercancel"]) picture.addEventListener(over, () => { held = null; });
}
