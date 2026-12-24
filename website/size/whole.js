// @ts-check
// The pictures between the walks: each one circle, whole, with a title, a line and rings that are true to scale.
import { ALL, COIN, DAY, PEOPLE, big, coins, group, known, three, usd } from "./chain.js";
import { look, curved, fillAt, first, inkOn, mix, ramp } from "./rings.js";

/** @typedef {{ share: number, fill: string, name?: string, say?: string }} Ring the circle that holds this share of the whole, and all inside it; without a name it stays plain */
/** `lead`: what has to be known before the drawing. @typedef {{ title: string, lead?: string, svg: string, text: string, small?: string, on?: string, curve?: boolean }} Picture */

const YEAR = 365.25 * 86_400, BLOCK = 600; // seconds
const said = (/** @type {number} */ s) => s < 60 ? `${s} s` : `${Math.floor(s / 60)} min${s % 60 ? ` ${s % 60} s` : ""}`;

/** Draws a picture into its section; one whose numbers aren't there leaves it out. @param {string} id @param {Picture | null} picture @param {number} R */
function fill(id, picture, R) {
  const section = /** @type {HTMLElement} */ (document.getElementById(id));
  section.hidden = !picture;
  if (!picture) return;
  const { title, lead, svg, text, small, on, curve } = picture;
  section.classList.toggle("curve", Boolean(curve));
  section.style.cssText = on ? `--on:${on};--with:${inkOn(on)}` : "";
  section.innerHTML = `<h2>${title}</h2>${lead ? `<p>${lead}</p>` : ""}<svg width="${2 * R}" height="${2 * R}" viewBox="${-R} ${-R} ${2 * R} ${2 * R}" aria-hidden="true">${svg}</svg><p>${text}${small ? `<small>${small}</small>` : ""}</p>`;
}

/** Rings from the middle out: the innermost says its name in its middle, the others along their lower edge, where there is room.
 * @param {string} id @param {Ring[]} rings @param {number} R */
function nest(id, rings, R) {
  const label = (/** @type {Ring} */ { share, fill, name, say }, /** @type {number} */ i) => {
    if (!name) return "";
    const to = R * Math.sqrt(share), room = to - R * Math.sqrt(rings[i - 1]?.share ?? 0), ink = `fill="${inkOn(fill)}"`;
    if (!i) {
      const px = Math.min(look.num, (1.7 * to) / (0.56 * (say?.length ?? 1)));
      return `<text y="${-px * 0.5}" font-size="${Math.min(look.text, px)}" ${ink}>${name}</text><text y="${px * 0.62}" font-size="${px}" class="big" ${ink}>${say}</text>`;
    }
    const long = (name.length + (say?.length ?? 0) + 2) * 0.55, px = Math.min(look.text, room * 0.72, (2.7 * (to - room / 2)) / long), r = to - room / 2 + px * 0.35;
    return px < 12 ? "" : curved(`${id}-${i}`, r, `${name}: ${say}`, px, inkOn(fill));
  };
  return rings.toReversed().map(({ share, fill }) => `<circle r="${R * Math.sqrt(share)}" fill="${fill}"/>`).join("") + rings.map(label).join("");
}

/** One bitcoin's circle, filled with those who would have to share it. @param {number} R @returns {Picture} */
function shared(R) {
  const n = Math.round((PEOPLE * COIN) / ALL), size = (R * 0.74) / Math.sqrt(n), you = Math.round(n * 0.55);
  const dots = Array.from({ length: n }, (_, i) => {
    const r = (R - size * 1.6) * Math.sqrt((i + 0.5) / n), a = i * 2.399963;
    return `<circle cx="${(r * Math.cos(a)).toFixed(1)}" cy="${(r * Math.sin(a)).toFixed(1)}" r="${(i === you ? size * 1.5 : size).toFixed(1)}" fill="${i === you ? look.light : look.ember[0]}"/>`;
  });
  dots.push(dots.splice(you, 1)[0]); // (on top of its neighbours)
  const each = ALL / PEOPLE;
  return { title: `One bitcoin for every ${n} people`, svg: `<circle r="${R}" fill="${look.dark}"/>${dots.join("")}`,
    text: `Each dot is a person, the white one is you. Share out all 21\u00a0million, the ones still to be made too, and everyone gets ${known.price ? usd(each) : coins(Math.round(each))}.`,
    small: `${big(PEOPLE)} people alive in 2026, as the United Nations estimate` };
}

/** How long one bitcoin takes to make: twice as long after each halving. @param {number} R @returns {Picture | null} */
function making(R) {
  const { now, made, height } = known;
  if (!now || !made || !height) return null;
  const halvings = Math.round(Math.log2((50 * COIN) / now.subsidy)), wait = (BLOCK * COIN) / now.subsidy;
  // (A halving's day is the first one with all the coins of the eras before it.)
  const since = (/** @type {number} */ era) => new Date(DAY(made.findIndex((v) => v >= ALL * (1 - 0.5 ** era) - COIN))).getUTCFullYear();
  const rings = Array.from({ length: Math.min(5, halvings + 1) }, (_, k) => {
    const back = Math.min(4, halvings) - k, era = halvings - back;
    return { share: 0.5 ** back, fill: ramp(look.fire, k / 4), name: era ? `${since(era)}` : "2009", say: said(Math.round(wait * 0.5 ** back)) };
  });
  // The last whole bitcoin: as many blocks from the end as it takes to add up to one.
  const end = 33 * 210_000;
  let block = end;
  for (let sum = 0; sum < COIN; block--) sum += Math.floor((50 * COIN) / 2 ** Math.floor((block - 1) / 210_000));
  const year = (/** @type {number} */ b) => new Date(Date.now() + (b - height) * BLOCK * 1000).getUTCFullYear();
  return { title: `A new bitcoin every ${wait < 90 ? `${Math.round(wait)} seconds` : `${Math.round(wait / 60)} minutes`}`, svg: nest("made", rings, R),
    lead: "Here a circle is the time it takes to make one.", text: `That time doubles about every four years. The last whole bitcoin will be begun in about ${year(block)} and done in about ${year(end)}.` };
}

/** Who holds half. @param {number} R @returns {Picture | null} */
function half(R) {
  const { now, addresses } = known;
  if (!now || !addresses) return null;
  const mined = now.circulating_supply, few = addresses.fullest(mined / 2), about = +few.toPrecision(2), p = look.ember;
  return { title: `Half of all bitcoin sits in ${group(about)} addresses`,
    svg: `${rest(R)}${nest("held", [{ share: mined / 2 / ALL, fill: p[0], name: `${group(about)} addresses`, say: `${big(mined / 2 / COIN)} bitcoin` }, { share: mined / ALL, fill: p[2], name: `${big(addresses.count - few)} addresses`, say: "the other half" }], R)}`,
    text: `Some of those ${group(about)} belong to companies that keep the coins of millions of people.` };
}

/** What nobody has made yet: only its edge. @param {number} R */
const rest = (R) => `<circle r="${R}" fill="${look.ground}" stroke="${inkOn(look.ground)}" stroke-width="2"/>`;

/** The first dot's dollars on each 1 January there was a price. @param {number} R @returns {Picture | null} */
function years(R) {
  const { days, price } = known;
  if (!days || !price) return null;
  const dollars = Math.round((first / COIN) * price), jan = (/** @type {number} */ y) => days[(Date.UTC(y, 0) - DAY(0)) / 864e5];
  const bought = [];
  for (let y = 2010; jan(y) !== undefined; y++) if (jan(y) > 0) bought.push({ y, v: dollars / jan(y) });
  const rings = bought.sort((a, b) => a.v - b.v), most = /** @type {{ y: number, v: number }} */ (rings.at(-1)), amount = (/** @type {number} */ v) => `${v >= 10 ? group(v) : three(v)}\u00a0bitcoin`;
  const p = look.forest, today = dollars / price, second = rings.at(-2), small = second ? R * Math.sqrt(second.v / most.v) : 0, ink = `fill="${look.light}"`, pen = `stroke="${look.light}" stroke-width="2"`; // (on the first dot's own green)
  // (Today's is a point: a line leads to it, and the years too small to tell apart are one dark ground for it. The second largest has no room for its name inside, so it hangs from it.)
  const px = Math.min(look.text, R * 0.1), name = (/** @type {number} */ y, /** @type {string} */ words) => `<text y="${y}" font-size="${px}" ${ink}>${words}</text>`;
  const point = `<path d="M0 ${-R / 2}V0" ${pen}/><circle r="${R * Math.sqrt(today / most.v)}" ${ink}/>${name(-R / 2 - 10 - px * 1.2, "Today")}${name(-R / 2 - 10, amount(today))}`;
  const next = second && small > 12 && small < R / 2 ? `<path d="M0 ${small}v12" ${pen}/>${name(small + 16 + px * 0.8, `${second.y}: ${amount(second.v)}`)}` : "";
  const largest = curved("bought", (R + small) / 2 + px * 0.35, `${most.y}: ${amount(most.v)}`, px, look.light);
  return { on: fillAt(first), curve: true, title: `$${dollars} was ${amount(most.v)} in ${most.y}`,
    svg: nest("bought", rings.map(({ v }, i) => ({ share: v / most.v, fill: i === rings.length - 1 || R * Math.sqrt(v / most.v) < 8 ? p[0] : mix(p[1], p[2], (rings.length - i) % 2 * 0.3) })), R) + largest + next + point,
    text: `Each circle is what $${dollars} was on January\u00a01 of each year. Today’s is at the tip of the line, almost too small to see.` };
}

/** Counting it out, one satoshi a second. @param {number} R @returns {Picture} */
function counting(R) {
  const all = COIN / YEAR, full = Math.floor(all), months = Math.round((all - full) * 12), p = look.fire;
  return { curve: true, title: "Count one satoshi a second",
    svg: nest("count", [...Array.from({ length: full }, (_, i) => ({ share: (i + 1) / all, fill: p[i], name: `${i + 1} year${i ? "s" : ""}`, say: coins((i + 1) * YEAR) })), { share: 1, fill: p[3] }], R) + curved("count-all", R + 8, `${full} years ${months} months: 1\u00a0bitcoin`, look.text, inkOn(look.ground), true),
    text: `Day and night, you reach one bitcoin after ${full} years and ${months} months. All 21\u00a0million would take ${Math.floor(ALL / YEAR / 1e6)} million years, as long as the dinosaurs have been gone.` };
}

/** The circle's radius on a screen, beside its words or above them. @param {number} W @param {number} T */
const radius = (W, T) => Math.min(W / 2 - 16, Math.max(130, W >= 560 && W / T >= 1.2 && T <= 700 ? Math.min(W / 4 - 40, T / 2 - 28) : Math.min(T * 0.34, 340))); // (smaller, nobody could read its rings)
/** @param {Record<string, (R: number) => Picture | null>} makers each by its section */
const all = (makers) => (/** @type {number} */ W, /** @type {number} */ T) => { const R = radius(W, T); for (const [id, make] of Object.entries(makers)) fill(id, make(R), R); };
export const near = all({ "for-everyone": shared, "time-to-make-one": making }), cuts = all({ "who-holds-half": half }), after = all({ "dollars-by-year": years, "counting-it-out": counting });
