// @ts-check
// Home's first screen, what the page draws of it before the app is in and the app from then on, by the same functions.
// Its markup stands as the page's bytes come (html[data-first], the page's first script); this module, which imports
// nothing of the app, fills it in: its icons, its doors, the block, the price and the line under them.
import { indexToDate } from "/modules/bitview-client/core.js";
import { oklchToHex, toned } from "/studio/color.js";
import { $, escapeHtml, restFiles } from "/studio/elements.js";
import { grouped, plural, toTheCent } from "/studio/format.js";
import { ICONS } from "/studio/icons.js";
import { KNOWN_HALVINGS } from "/studio/intervals.js";
import { OKLCH } from "/studio/palette.js";
import { holdPresses } from "/studio/presses.js";
/** @import { Place } from "/studio/preset-charts.js" */

/** @typedef {"recent" | "previews" | "library" | "presets"} Group */
export const GROUPS = /** @type {Group[]} */ (["recent", "previews", "library", "presets"]);
export const GROUP_OF = /** @type {Record<Group, [string, Place]>} */ ({ recent: ["Recent", { recent: true }], previews: ["Previews", { previews: true }], library: ["Library", { folder: "" }], presets: ["Presets", { path: [] }] });
export const GROUP_MARK = /** @type {Record<Group, string>} */ ({ recent: "recent", previews: "eye", library: "keep", presets: "presets" });
export const DOORS = "bitview-studio:doors";
/** The doors' counts as this browser last drew them. @type {Record<Group, number | null> | null} */
export const doorsKept = (() => {
  try {
    return JSON.parse(localStorage.getItem(DOORS) ?? "null");
  } catch {
    return null;
  }
})();
let doorsDrawn = "";
/** @param {Record<Group, number | null>} counts null: not read yet @returns {boolean} whether they changed */
export function drawDoors(counts) {
  const door = (/** @type {Group} */ group) => {
    const [name, place] = GROUP_OF[group], count = counts[group];
    return `<button type="button" class="btn ghost" data-place="${escapeHtml(JSON.stringify(place))}" aria-label="${count === null ? name : `${name}, ${plural(count, "chart")}`}">${ICONS[GROUP_MARK[group]]}${name}${count ? `<span class="count">${grouped.format(count)}</span>` : ""}</button>`;
  };
  const html = `<nav class="doors" aria-label="Go to">${GROUPS.filter((group) => counts[group] !== 0 || group === "library" || group === "presets").map(door).join("")}</nav><button type="button" class="btn ghost home-new" data-action="new-chart" data-tip="New chart" data-kbd="N">${ICONS.plus}New chart</button>`;
  $("home-doors").hidden = false;
  if (html === doorsDrawn) return false;
  $("home-doors").innerHTML = doorsDrawn = html;
  return true;
}

export const THEMES = /** @type {const} */ ([
  ["system", "System", "computer", "As the device is set, and as it changes."],
  ["light", "Light", "sun", "Light surfaces; the palette's colors deepened to read on white, any other as given."],
  ["dark", "Dark", "moon", "Dark surfaces; the data's colors as they are."],
]);
/** @param {string | undefined} theme */
export function drawTheme(theme) {
  const [, name, icon] = THEMES.find(([id]) => id === theme) ?? THEMES[0];
  $("home-theme").innerHTML = ICONS[icon];
  $("home-theme").setAttribute("aria-label", ($("home-theme").dataset.tip = `Theme: ${name}`));
}

/** @param {string} icon @param {string} name @param {string} text */
export const liveFigure = (icon, name, text) => `<span class="live-figure"><span role="img" aria-label="${name}">${icon}</span>${escapeHtml(text)}</span>`;
export const blockFigure = (/** @type {number} */ height) => liveFigure(ICONS.cube, "Block", grouped.format(height));
export const priceFigure = (/** @type {number} */ price) => liveFigure(ICONS.dollar, "Price in dollars", toTheCent.format(price));
/** The block at one end, the price at the other, each with its tip. @param {[html: string, tip: string][]} halves */
export function drawPulse(halves) {
  $("home-pulse").replaceChildren(...halves.map(([html, tip]) => {
    const half = document.createElement("span");
    half.innerHTML = html;
    if (tip) half.dataset.tip = tip;
    return half;
  }));
}

export const fadeDef = (/** @type {string} */ id, /** @type {string} */ color, /** @type {number | string} */ top) => `<linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${escapeHtml(color)}" stop-opacity="${top}"/><stop offset="1" stop-color="${escapeHtml(color)}" stop-opacity="0"/></linearGradient>`;
export const areaUnder = (/** @type {string} */ id, /** @type {string[]} */ points, /** @type {number} */ w, /** @type {number} */ h) => `<polygon points="0,${h} ${points.join(" ")} ${w},${h}" fill="url(#${id})"/>`;
export const lineOver = (/** @type {string[]} */ points, /** @type {string} */ stroke, opacity = 1) => `<polyline points="${points.join(" ")}" fill="none" stroke="${escapeHtml(stroke)}"${opacity < 1 ? ` stroke-opacity="${opacity}"` : ""} stroke-width="1.5" stroke-linejoin="round" vector-effect="non-scaling-stroke"/>`;
let horizonDrawn = "";
/**
 * The price's whole life, a line at Home's foot, a rule at each halving.
 * @param {{ data: readonly number[], times: readonly number[] }} weeks @param {number} price now, 0 before it's known @param {number[]} halved @param {boolean} light
 */
export function drawHorizon({ data, times }, price, halved, light) {
  const points = data.flatMap((value, i) => (value > 0 ? [[times[i], Math.log10(value)]] : []));
  if (price > 0) points.push([Date.now() / 1000, Math.log10(price)]);
  const key = `${points.length}:${price}:${light}`;
  if (points.length < 2 || key === horizonDrawn) return;
  horizonDrawn = key;
  const W = 1000, H = 300, from = points[0][0], to = points[points.length - 1][0], values = points.map(([, value]) => value), lo = Math.min(...values), hi = Math.max(...values);
  const x = (/** @type {number} */ time) => ((time - from) / (to - from)) * W, y = (/** @type {number} */ value) => H * 0.12 + (1 - (value - lo) / (hi - lo)) * H * 0.88;
  const line = points.map(([time, value]) => `${x(time).toFixed(1)},${y(value).toFixed(1)}`), color = oklchToHex(...(light ? toned(OKLCH.orange) : OKLCH.orange));
  const halvings = halved.filter((time) => time > from && time < to).map((time) => ((at) => `<line x1="${x(time).toFixed(1)}" x2="${x(time).toFixed(1)}" y1="${y(at).toFixed(1)}" y2="${H}" class="halving"/>`)((points.find(([when]) => when >= time) ?? points[points.length - 1])[1])).join("");
  $("home-horizon").innerHTML = `<svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none"><defs>${fadeDef("horizon-fill", color, ".12")}<linearGradient id="horizon-in" x1="0" x2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset=".35" stop-color="#fff" stop-opacity=".55"/><stop offset="1" stop-color="#fff"/></linearGradient><mask id="horizon-mask"><rect width="${W}" height="${H}" fill="url(#horizon-in)"/></mask></defs><g mask="url(#horizon-mask)">${halvings}${areaUnder("horizon-fill", line, W, H)}${lineOver(line, color, 0.6)}</g></svg>`;
}

for (const element of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("[data-icon]"))) element.insertAdjacentHTML("afterbegin", ICONS[element.dataset.icon ?? ""] ?? "");

/** The block and the price as the first screen has read them, which the app starts from (0: not yet). */
export const heard = { height: 0, at: 0, price: 0 };
let handed = false;
/** The app draws from here on. */
export const takeHome = () => ((handed = true), heard);

/** What the page's first script asked for, where Home's first screen is what stands first. @type {{ weeks: Promise<any>, price: Promise<any>, health: Promise<any>, fresh: boolean } | undefined} */
const asked = /** @type {any} */ (window).homeAsked;
if (asked) {
  holdPresses();
  // (Home is the rest too, asked for once what stands first is: the app waits for it, see start.)
  restFiles();
  document.head.append(Object.assign(document.createElement("link"), { rel: "preload", as: "style", fetchPriority: "low", href: import.meta.resolve("/studio/rest.css") }));
  for (const id of ["home-horizon", "home-top", "home-help"]) $(id).hidden = false;
  const theme = document.documentElement.dataset.theme, light = theme === "light" || (theme !== "dark" && matchMedia("(prefers-color-scheme: light)").matches);
  drawTheme(theme);
  // (As this browser last had them; a first visit has none of its own. Else they wait for the app.)
  const counts = doorsKept ?? (asked.fresh ? { recent: 0, previews: 0, library: 0, presets: null } : null);
  if (counts) drawDoors(counts);
  const draw = (/** @type {() => void} */ run) => () => void (handed || run());
  const pulse = draw(() => heard.height && heard.price && drawPulse([[blockFigure(heard.height), ""], [priceFigure(heard.price), ""]]));
  const horizon = Promise.all([asked.weeks, asked.price.catch(() => 0)]).then(([{ start, data }, price]) => draw(() => drawHorizon({ data, times: data.map((/** @type {number} */ _, /** @type {number} */ i) => indexToDate("week1", start + i).getTime() / 1000) }, price, KNOWN_HALVINGS, light))());
  asked.price.then((price) => ((heard.price = price), pulse())).catch(() => {});
  asked.health.then(({ computed_height: height, last_indexed_at_unix: at }) => ((heard.height = height ?? 0), (heard.at = at ?? 0), pulse())).catch(() => {});
  // (Opened from a home screen, there whole at once under its launch, which leaves now: see start.)
  if ("launch" in document.documentElement.dataset) document.body.classList.remove("boot");
  horizon.catch(() => {}).then(() => /** @type {any} */ (window).bitviewLaunch?.ready());
}
