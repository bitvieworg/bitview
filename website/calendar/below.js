// @ts-check
// Below the picture: the waits for a higher close, the years, the days that stand out, and one's own days.
import { BORN, YEAR, css, inkOn, inks, mean, openHow, openYear, paint, reading, reads, SHARES, send, shade, threads, write } from "./draw.js";
import { AT } from "./cloth.js";
import { bareOn, dark } from "./colour.js";
import { dayMonth, indexOf, isoOf, many, shortDate, usd } from "./days.js";
import { hill } from "./last.js";
import { keepSince, mine, since, standOut, waits, waitsBefore, waitsNow, waitsSay, years, yearsSay } from "./told.js";

/** @typedef {import("./told.js").Days} Days */
/** @typedef {CanvasRenderingContext2D} Pen */
const q = (/** @type {string} */ s) => /** @type {HTMLElement} */ (document.querySelector(s));
let /** @type {Days} */ days, /** @type {(i: number) => void} */ go;
const year = (/** @type {number} */ i) => 2009 + YEAR[i];
const EDGE = 18;
/** Words on a canvas with their middle at `x`, kept `EDGE` inside 0 to `w`: where they begin and how long they are. */
const placed = (/** @type {Pen} */ c, /** @type {string} */ text, /** @type {number} */ x, /** @type {number} */ w) => {
  const long = c.measureText(text).width;
  return [Math.max(EDGE, Math.min(w - EDGE - long, x - long / 2)), long];
};

/** A wait is as long as it took; what the price lost is cut out of it from above. `long` is the days the whole width stands for. */
function wait(/** @type {HTMLElement} */ strip, /** @type {ReturnType<typeof waits>[number]} */ w, /** @type {number} */ long, words = "") {
  const share = w.days / long,
    n = w.end - w.from + 1;
  paint(/** @type {HTMLCanvasElement} */ (strip.querySelector("canvas")), (c, W, H) => {
    const px = c.getTransform().a,
      cols = Math.max(1, Math.round(share * W * px)),
      tops = new Float64Array(cols),
      low = ((w.low - w.from + 0.5) / n) * (cols / px);
    for (let p = 0; p < cols; p++) {
      const from = w.from + Math.floor((p / cols) * n),
        to = Math.max(from + 1, w.from + Math.floor(((p + 1) / cols) * n));
      let sum = 0;
      for (let i = from; i < to; i++) sum += days.height(i) ?? 0;
      tops[p] = H * (1 - sum / (to - from));
      c.fillStyle = mean(days, from, to) ?? "transparent";
      c.fillRect(p / px, tops[p], 1.02 / px, H - tops[p]);
    }
    if (!words) return;
    c.fillStyle = inks().ink;
    c.font = "560 16px system-ui, sans-serif";
    const [x, wide] = placed(c, words, low, W);
    // Its words stand in the cut, over the lowest day, as low as they fit.
    let top = H;
    for (let p = Math.max(0, Math.floor((x - 4) * px)); p < (x + wide + 4) * px && p < cols; p++) top = Math.min(top, tops[p]);
    const y = Math.max(13, top - 8);
    c.fillText(words, x, y);
    c.fillRect(low - 0.75, y + 6, 1.5, Math.max(0, tops[Math.min(cols - 1, Math.floor(low * px))] - y - 6));
  });
  const wide = () => share * strip.clientWidth,
    day = (/** @type {number} */ x) => Math.min(w.end, w.from + Math.floor((x / wide()) * n));
  reads(strip, { at: (x) => (x <= wide() ? reading(days, day(x)) : ""), press: (x) => x <= wide() && go(day(x)) });
}
const canvas = '<canvas aria-hidden="true"></canvas>';
/** This wait tall, the ones before it low, all as wide as they are long. */
function falls() {
  const all = waits(days),
    now = all.find((w) => w.to === null),
    past = all.filter((w) => w.to !== null),
    long = Math.max(...all.map((w) => w.days)),
    strip = q("#falls > .strip"),
    fresh = /** @type {HTMLElement} */ (strip.cloneNode());
  q("#falls h2").textContent = waitsSay(days);
  q("#falls .hint").textContent = `The ${dark.matches ? "lighter" : "darker"} a stripe, the closer the price was to its record at the time.`;
  q("#falls .peak").innerHTML = waitsNow(days);
  q("#falls h3").textContent = waitsBefore(past);
  fresh.innerHTML = canvas;
  fresh.hidden = !now;
  strip.replaceWith(fresh);
  if (now) wait(fresh, now, long, `Lowest on ${shortDate(now.low)}, ${Math.round(now.fall * 100)}% down`);
  q("#falls ol").innerHTML = past.map((w) => `<li><p><b>${many(w.days, "day")}</b> ${year(w.from)} to ${year(/** @type {number} */ (w.to))}</p><div class="strip">${canvas}</div></li>`).join("");
  past.forEach((w, k) => wait(/** @type {HTMLElement} */ (q("#falls ol").children[k].querySelector(".strip")), w, long));
}

/** What a bitcoin cost at the end of each year; one that ended lower stands on a grey band, as the colours say something else. */
function ended() {
  const all = years(days).filter((y) => y.priced).reverse(),
    P = days.day.price_close,
    box = q("#years ol");
  q("#years h2").textContent = yearsSay(days);
  q("#years .hint").textContent = `The price on 31 December of each year${all[0].done ? "" : ", and today’s"}.`;
  box.innerHTML = all
    .map((y) => {
      const off = Math.abs(y.rise * 100),
        fell = y.rise < 0 ? `${off < 9.95 ? off.toFixed(1) : Math.round(off)}%` : "";
      return `<li><button ${fell && `class="fell"`} aria-label="${y.year}${y.done ? "" : " so far"}, ${usd(P[y.last])}${fell && `, down ${fell}`}. Open it"><b>${y.year}</b><i>${[fell && `down ${fell}`, y.done ? "" : "so far", y.from === days.priced ? `from ${dayMonth(days.priced)}` : ""].filter(Boolean).join(" ")}</i><em>${usd(P[y.last])}</em></button></li>`;
    })
    .join("");
  all.forEach((y, k) => box.children[k].addEventListener("click", () => openYear(days, y.y)));
}

/** Bitcoin's story: its days, each a band in its own colour, under their years; between two, every day there was, so the way down is time. */
async function stood() {
  try {
    const all = await standOut(days),
      gap = (/** @type {number} */ a, /** @type {number} */ b) => (b > a ? `<li class="days" style="--n:${b - a}" data-from="${a}" data-to="${b - 1}">${canvas}</li>` : "");
    q("#days h2").textContent = `Bitcoin’s story in ${all.length} days`;
    q("#days .hint").textContent = "The days that changed Bitcoin or still hold a record, each in the colour of its price, as above, or grey before it had one. A close is the price at the end of a day. The thin stripes are the days between. Press a day to open it.";
    q("#days ol").innerHTML = AT.map((strip, y) => {
      let from = Math.max(BORN, strip[0]);
      const end = Math.min(days.n, strip[strip.length - 1] + 1),
        rows = all
          .filter(({ i }) => YEAR[i] === y)
          .map(({ i, what, text, told }) => {
            const c = shade(days, i),
              before = gap(from, i);
            from = i + 1;
            return `${before}<li><button data-day="${i}"${c ? ` style="background:${css(c)};color:${css(inkOn(c))}"` : ""}><b>${dayMonth(i)}</b> ${what}${text && `<span>${text}</span>`}${told && `<em>${told}</em>`}</button></li>`;
          });
      return `<li><h3>${2009 + y}</h3><ol>${rows.join("")}${gap(from, end)}</ol></li>`;
    }).join("");
    for (const li of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#days .days"))) {
      const band = /** @type {HTMLCanvasElement} */ (li.firstElementChild);
      paint(band, (c, w, h) => threads(c, days, Number(li.dataset.from), Number(li.dataset.to), [0, 0, w, h], true, bareOn(band)));
    }
  } catch {
    q("#days .hint").textContent = "They could not be read. Load the page again to retry.";
  }
}

function own() {
  const i = since(),
    { from, say, point } = mine(days, i),
    input = /** @type {HTMLInputElement} */ (q(".since input")),
    was = q("#yours canvas"),
    next = /** @type {HTMLCanvasElement} */ (was.cloneNode()); // A fresh one, so it is drawn again whatever it held.
  q("#yours h2 span").textContent = say;
  q("#yours h2 b").textContent = point;
  q(".since span").textContent = i === null ? "Pick the day" : "Another day";
  q("#yours").classList.toggle("given", i !== null);
  input.disabled = false;
  input.min = "1900-01-01";
  input.max = isoOf(days.last);
  next.setAttribute("aria-label", `The price every day since ${shortDate(from)}, ${usd(days.day.price_close[days.last])} now.`);
  was.replaceWith(next);
  if (i !== null) paint(next, (c, w, h) => hill(c, days, from, w, h));
}
/** What is sent: the sentence, the picture and where it's from. */
function poster(/** @type {Pen} */ c, /** @type {number} */ w, /** @type {number} */ h) {
  const { ground, ink } = inks(),
    { from, say, point } = mine(days, since()),
    face = (/** @type {number} */ size) => (c.font = `600 ${size}px system-ui, sans-serif`);
  c.fillStyle = ground;
  c.fillRect(0, 0, w, h);
  c.fillStyle = ink;
  face(40);
  const tall = write(c, say, 24, 66, w - 48, 43);
  c.fillStyle = getComputedStyle(q("#yours h2 b")).color;
  face(60);
  const more = write(c, point, 24, 66 + tall + 18, w - 48, 58),
    top = 66 + tall + more - 10;
  c.save();
  c.translate(0, top);
  hill(c, days, from, w, h - top - 58);
  c.restore();
  c.fillStyle = ink;
  c.font = "600 17px system-ui, sans-serif";
  c.fillText("Every day of Bitcoin", 24, h - 22);
  c.textAlign = "right";
  c.fillText("bitview.space/calendar", w - 24, h - 22);
}

let first = true;
export async function below(/** @type {Days} */ d, /** @type {(i: number) => void} */ open) {
  [days, go] = [d, open];
  falls();
  ended();
  const more = stood();
  own();
  if (!first) return more;
  first = false;
  q("#days ol").addEventListener("click", (e) => {
    const day = /** @type {HTMLElement} */ (e.target).closest("button")?.dataset.day;
    if (day) go(+day);
  });
  const shape = q("#yours .shape"),
    day = (/** @type {number} */ x) => {
      const { from } = mine(days, since());
      return Math.min(days.last, from + Math.floor((x / shape.clientWidth) * (days.last - from + 1)));
    };
  reads(shape, { at: (x) => reading(days, day(x)), press: (x) => go(day(x)) });
  q("#yours input").addEventListener("change", (e) => {
    const { value, validity } = /** @type {HTMLInputElement} */ (e.target);
    if (value && !validity.rangeUnderflow) (keepSince(Math.min(indexOf(value), days.last)), own());
  });
  q("#send").textContent = `${SHARES ? "Share" : "Save"} the picture`;
  q("#send").addEventListener("click", () => send(poster));
  q(".how-link").addEventListener("click", openHow);
  return more;
}
