// @ts-check
// The look below the first screen: every payment one bead, larger for more money. A bead large enough for a finger opens its payment; on small ones, those around the finger come up large.
import { card, face, named, picks, why } from "./cards.js";
import { paint } from "./colours.js";
import { ordinary } from "./fees.js";
import { open } from "./levels.js";
import { capital, fee, many, number } from "./words.js";
/** @import { Below } from "./below.js" @import { Group, Shown } from "./cards.js" */

/** `d`: how wide it is, `x` and `y` its middle, in px; without a payment it's yours. @typedef {{ p?: Shown, d: number, x: number, y: number }} Bead */

/** So many of a group are large enough for a finger and carry their amount; so many are plainly larger than the rest. */
const LARGE = 14, MIDDLE = 110;
/** From this width on a finger can press it, and from this one on its fee has room, in units. */
const PRESSED = 44, ROOMY = 96;
/** Room for each small one, in the closest crowd; how much lower the rows of a crowd are than wide; how wide yours is. In units. */
const EACH = 5.4, TALL = 0.866, YOURS = 88;
/** How many payments one dot stands for, behind the groups. */
const MANY = 20;

/** A measure of the page's, in px (style.css). @param {string} name */
const px = (name) => parseFloat(getComputedStyle(document.documentElement).getPropertyValue(name));
/** By day the small ones are strong and the large ones bright, not pale round dark. @param {number} k @param {number} tone */
const shade = (k, tone) => paint(k, tone, [1, 2, 2, 3, 3][tone]);

/** A number from 0 to 1 that only looks like chance: the same each time for the same seed. @param {number} seed */
function chance(seed) {
  let h = Math.imul(seed ^ (seed >>> 15), 2246822507);
  h = Math.imul(h ^ (h >>> 13), 3266489909);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
/** The same for a payment, so that its bead keeps its place as well as it can. @param {string} id @param {number} salt */
function chanceOf(id, salt) {
  let h = salt * 2654435761;
  for (const c of id.slice(0, 16)) h = Math.imul(h ^ c.charCodeAt(0), 16777619);
  return chance(h);
}

/** How wide each bead is, by its amount against the others of its group: never smaller than one that sends less. @param {Shown[]} list @param {number} unit @returns {Map<Shown, number>} */
function widths(list, unit) {
  const log = (/** @type {Shown} */ p) => Math.log(Math.max(p.usd, 0.01)), all = [...list].sort((a, b) => b.usd - a.usd);
  const [most, large, middle, least] = [0, LARGE - 1, MIDDLE - 1, all.length - 1].map((i) => log(all[Math.min(i, all.length - 1)]));
  const part = (/** @type {number} */ x, /** @type {number} */ low, /** @type {number} */ high) => (x - low) / Math.max(high - low, Math.log(5)); // about the same amount, about the same size
  return new Map(all.map((p, i) => {
    const x = log(p);
    return [p, unit * (i < LARGE ? 46 + 66 * part(x, large, most) : i < MIDDLE ? Math.round(8 + 24 * part(x, middle, large) ** 2) : 2.8 + 0.4 * Math.round(6 * part(x, least, middle)))];
  }));
}

/** `n` places spread loosely and evenly over a field, wherever it is `free`, from its top to its end. @param {number} n @param {number} wide @param {number} tall @param {number} area what is free of it @param {number} unit
 * @param {(x: number, y: number) => boolean} [free] @returns {[number, number][]} */
function spread(n, wide, tall, area, unit, free = () => true) {
  // From even rows, each place moved a little; closer together until all have one.
  for (let apart = Math.sqrt(area / (n * TALL)); ; ) {
    /** @type {[number, number][]} */ const places = [];
    const loose = Math.min(0.6 * apart, Math.max(0, apart - 3 * unit)), edge = 2.5 * unit;
    for (let j = 0, y0 = apart / 2; y0 < tall; j++, y0 += apart * TALL) for (let i = 0, x0 = j % 2 ? apart : apart / 2; x0 < wide; i++, x0 += apart) {
      const x = x0 + (chance(Math.imul(i + 1, 73856093) ^ Math.imul(j + 1, 19349663)) - 0.5) * loose, y = y0 + (chance(Math.imul(i + 1, 83492791) ^ Math.imul(j + 1, 49979687)) - 0.5) * loose;
      if (x > edge && x < wide - edge && y > edge && free(x, y)) places.push([x, y]);
    }
    // The few too many go here and there: every so-manyth would leave lines through the field.
    for (let k = 1; places.length > n; k++) places.splice(Math.floor(chance(k) * places.length), 1);
    if (places.length === n) return places;
    apart *= 0.995 * Math.sqrt(Math.max(0.5, places.length / n));
  }
}

/** Which small squares of a field are taken. @param {number} wide @param {number} tall @param {number} side */
function grid(wide, tall, side) {
  const cols = Math.ceil(wide / side), rows = Math.ceil(tall / side), taken = new Uint8Array(cols * rows);
  return {
    tall: rows * side,
    free: (/** @type {number} */ x, /** @type {number} */ y) => !taken[Math.floor(y / side) * cols + Math.floor(x / side)],
    /** Takes a round place, or says that some of it is taken. @param {number} x @param {number} y @param {number} r */
    take(x, y, r) {
      const spots = [], first = Math.max(0, Math.ceil((y - r) / side - 0.5)), last = Math.min(rows - 1, Math.floor((y + r) / side - 0.5));
      for (let j = first; j <= last; j++) {
        const dy = (j + 0.5) * side - y, half = Math.sqrt(Math.max(0, r * r - dy * dy)), end = Math.min(cols - 1, Math.floor((x + half) / side - 0.5));
        for (let i = Math.max(0, Math.ceil((x - half) / side - 0.5)); i <= end; i++) {
          if (taken[j * cols + i]) return false;
          spots.push(j * cols + i);
        }
      }
      for (const spot of spots) taken[spot] = 1;
      return true;
    },
  };
}
/** Places all beads of a group: the large ones first, wherever there is room, clear air round each; then the small ones evenly over what is left.
 * @param {Group} group @param {number} wide @param {number} unit @returns {{ beads: Bead[], tall: number }} */
function scatter({ list, you }, wide, unit) {
  const width = widths(list, unit), isSmall = (/** @type {Shown} */ p) => /** @type {number} */ (width.get(p)) < 8 * unit;
  const small = list.filter(isSmall).map((p) => ({ p, by: chanceOf(p.id, 3) })).sort((a, b) => a.by - b.by).map(({ p }) => p);
  /** @type {{ p?: Shown, d: number }[]} */ const big = list.filter((p) => !isSmall(p)).map((p) => ({ p, d: /** @type {number} */ (width.get(p)) }));
  if (you) big.push({ d: YOURS * unit });
  big.sort((a, b) => b.d - a.d);
  const air = (/** @type {number} */ d) => (d >= PRESSED ? 6 : 2.5) * unit, taking = big.reduce((sum, { d }) => sum + Math.PI * (d / 2 + air(d)) ** 2, 0);
  // Thrown at random, large ones fill six tenths of a field at most.
  const high = Math.max(taking + small.length * TALL * (EACH * unit) ** 2, taking * 1.65, 110 * unit * wide) / wide, field = grid(wide, 2 * high + 200 * unit, 3 * unit), beads = /** @type {Bead[]} */ ([]);
  let tall = high;
  for (const { p, d } of big) {
    const r = d / 2, id = p?.id ?? "me";
    for (let n = 1; ; n++) {
      const deep = Math.min(field.tall - d, Math.max(0, high - d) * (1 + Math.max(0, n - 40) / 60));
      // Yours as deep in its group as it stands in the queue, while there is room.
      const part = !p && you && n < 30 ? Math.min(1, Math.max(0, you.part + (chanceOf(id, n + 99) - 0.5) * 0.1)) : chanceOf(id, n + 7919);
      const x = r + chanceOf(id, n) * (wide - d), y = r + part * deep;
      if (!field.take(x, y, r + air(d)) && n <= 400) continue;
      beads.push({ p, d, x, y });
      tall = Math.max(tall, y + r);
      break;
    }
  }
  if (small.length) spread(small.length, wide, tall, Math.max(wide * tall - taking, small.length), unit, field.free).forEach(([x, y], i) => beads.push({ p: small[i], d: /** @type {number} */ (width.get(small[i])), x, y }));
  return { beads, tall };
}

/** One group's beads: those for a finger are buttons, all others one drawing. @param {HTMLElement} box @param {Group} group @param {number} wide @param {number} unit @param {() => void} up */
function field(box, group, wide, unit, up) {
  const { beads, tall } = scatter(group, wide, unit), dots = /** @type {Map<string, string>} */ (new Map());
  const pressed = beads.filter(({ p, d }) => !p || d >= PRESSED);
  for (const { p, d, x, y } of beads) if (p && d < PRESSED) {
    const look = `style="${shade(group.k, p.tone)}" stroke-width="${d.toFixed(1)}"`;
    dots.set(look, `${dots.get(look) ?? ""}M${x.toFixed(1)} ${y.toFixed(1)}h0`);
  }
  const button = (/** @type {Bead} */ { p, d, x, y }) => {
    const roomy = d >= ROOMY * unit, size = Math.max(roomy ? 17.8 : 12, d * (roomy ? 0.235 : 0.27));
    const place = `width:${d.toFixed(1)}px;left:${(x - d / 2).toFixed(1)}px;top:${(y - d / 2).toFixed(1)}px;font-size:${size.toFixed(1)}px`;
    if (!p) return `<button class="bead you" style="${place}"><i></i><b>${group.you?.says}<small>${group.you?.time}</small></b></button>`;
    return `<button class="bead" style="${shade(group.k, p.tone)};${place}" aria-label="${capital(named(p))}, fee ${fee(p.fee)}">${roomy ? `<b>${face(p)}</b><span>fee ${fee(p.fee)}</span>` : face(p)}</button>`;
  };
  box.style.height = `${tall}px`;
  box.innerHTML = `<svg width="100%" height="${tall}" aria-hidden="true">${[...dots].map(([look, d]) => `<path d="${d}" ${look} />`).join("")}</svg><button class="near" aria-label="Look closer"></button>${pressed.map(button).join("")}`;
  /** @type {NodeListOf<HTMLElement>} */ (box.querySelectorAll(".bead")).forEach((el, i) => { const { p } = pressed[i]; el.onclick = p ? () => card(p, group) : up; });
  /** @type {HTMLElement} */ (box.querySelector(".near")).onclick = ({ detail, offsetX, offsetY }) => {
    const [x, y] = detail ? [offsetX, offsetY] : [wide / 2, tall / 2]; // (a key has no place: then the middle)
    const around = beads.flatMap(({ p, d, ...at }) => (p ? [{ p, far: Math.hypot(at.x - x, at.y - y) - d / 2 }] : [])).sort((a, b) => a.far - b.far);
    closer(around.slice(0, 24).map(({ p }) => p), group);
  };
}
/** Those around the finger, each large enough to press. @param {Shown[]} list @param {Group} group */
function closer(list, group) {
  const rate = (/** @type {Shown} */ p) => p.fee / p.v;
  // The one whose fee looks as if it should go sooner says why it doesn't.
  const [odd] = list.filter((p) => rate(p) >= group.low / 1.5 && why(p, group)).sort((a, b) => rate(b) - rate(a));
  const oddSays = odd ? ` The one ${odd.self ? "sent to self" : `of ${face(odd)}`} has a fee of ${fee(odd.fee)}, and ${why(odd, group)}.` : "";
  open("The line", "crowd", (el) => {
    const unit = px("--unit");
    const bead = (/** @type {Shown} */ p) => { const d = [78, 84, 92, 106, 128][p.tone] * unit; return `<button class="bead" style="${shade(group.k, p.tone)};width:${d}px;font-size:${Math.max(17.8, d * 0.23)}px"><b>${face(p)}</b><span>fee ${fee(p.fee)}</span></button>`; };
    el.innerHTML = `<h2>Where you touched</h2><p>${list.length} of ${many(group.list.length, "payment")}. They arrive in ${group.time}.${oddSays}</p><div class="tray">${list.map(bead).join("")}</div>`;
    /** @type {NodeListOf<HTMLElement>} */ (el.querySelectorAll(".bead")).forEach((bead, i) => { bead.onclick = () => card(list[i], group); });
  });
}

/** @param {Group} group */
function groupWords({ k, name, list, time }) {
  const { length } = list, count = length ? `${number(length)} ${length === 1 ? "payment" : "payments together"}, in ${time}. <span></span>` : "";
  return `<section class="group" data-at="${capital(time)}"><div class="sign" style="${paint(k, 2)}"><h3>${name}</h3><p>${count}</p></div><div class="field"></div></section>`;
}
/** @param {NonNullable<Below["rest"]>} rest @param {number} wide @param {number} unit */
function restWords({ count, v, high, you }, wide, unit) {
  const dots = Math.ceil(count / MANY), tall = (dots * TALL * (EACH * unit) ** 2) / wide, places = spread(dots, wide, tall, wide * tall, unit);
  return `<section class="group" data-at=""><div class="sign"><h3>Later, or never</h3><p>${number(count)} more, so each dot here is ${MANY} of them. They pay under ${fee(high * ordinary())} and would fill ${many(Math.max(1, Math.round(v / 1e6)), "more group")} like those above. Whoever comes later and pays more still goes before them.</p>${you ? `<button class="you">${you.says}${you.time && `, ${you.time}`}</button>` : ""}</div>
    <svg class="dots" width="${wide}" height="${tall}" aria-hidden="true"><path d="${places.map(([x, y]) => `M${x.toFixed(1)} ${y.toFixed(1)}h0`).join("")}" stroke-width="${2.8 * unit}" /></svg></section>`;
}
/** @param {string} html one element */
function made(html) {
  const all = document.createElement("template");
  all.innerHTML = html;
  return /** @type {Element} */ (all.content.firstElementChild);
}
/** One part after the other, so that whoever asks can leave the browser time between them. @param {Below} below @returns {Generator<Element>} */
export function* draw({ groups, rest, count, note, lowest, up }) {
  const unit = px("--unit"), wide = innerWidth - 2 * px("--edge") - (innerWidth > innerHeight ? 300 * unit : 0);
  yield made(`<div class="words"><h2>Every payment waiting</h2><p>One bead each${rest ? `; for those at the very end, one dot for every ${MANY}` : ""}. In each group, the larger the amount, the larger its bead. The fee decides which group it’s in, and a group goes all together. ${note}</p></div>`);
  for (const group of groups) {
    const el = made(groupWords(group)), box = /** @type {HTMLElement} */ (el.querySelector(".field"));
    if (!group.list.length) { box.style.height = `${600 * unit}px`; yield el; continue; } // not read yet
    const stops = picks(group), span = /** @type {HTMLElement} */ (el.querySelector(".sign span"));
    span.innerHTML = stops.map(({ says, note }) => `<button>${says}</button>${note && `<small>${note}</small>`}`).join("");
    span.querySelectorAll("button").forEach((button, i) => { button.onclick = () => card(stops[i].p, group); });
    field(box, group, wide, unit, up);
    yield el;
  }
  if (rest) {
    const el = made(restWords(rest, wide, unit));
    el.querySelector(".you")?.addEventListener("click", up);
    yield el;
  }
  yield made(`<footer><h2>The end of the line</h2><p>${number(count)} payments are waiting. The very last one pays about ${lowest}.</p></footer>`);
}
