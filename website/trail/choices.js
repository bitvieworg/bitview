// @ts-check
// What the reader chose: the view, the menus and the day. Read from the address, else as they left it, and kept in both.
import { AGES } from "./data.js";
import { dayOf, isoOf } from "./words.js";

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
export const menus = { data: /** @type {HTMLSelectElement} */ ($("data")), mode: /** @type {HTMLSelectElement} */ ($("mode")), weight: /** @type {HTMLSelectElement} */ ($("weight")), cohort: /** @type {HTMLSelectElement} */ ($("cohort")) };
$("ages").append(...AGES.map(([id, name]) => new Option(name, id)));

/** How many days before a day its change is counted from. @type {Record<string, number>} */
export const COMPARED = { value: 0, "1w": 7, "1m": 28, "3m": 91, "6m": 182, "1y": 364, "2y": 728, "4y": 1456 };
/** The ages shown together on the day, each with its place from the newest (0) to the oldest (1). @type {Record<string, { cohort: string, name: string, age: number }[]>} */
const TOGETHER = {
  "split:term": [{ cohort: "sth", name: "Short-term", age: 0.12 }, { cohort: "lth", name: "Long-term", age: 0.82 }],
  "split:age": AGES.map(([cohort, name], i) => ({ cohort, name, age: i / (AGES.length - 1) })),
};

/** @typedef {{ dimension: "2d" | "3d", data: import("./data.js").Asked["data"], mode: string, weight: string, cohort: string, past: "on" | "off" }} Choice */
/** How the page opens: all bitcoin, in bitcoin. What stands under the land tells of that, whatever the menus say. @type {Readonly<Choice>} */
export const PLAIN = { dimension: "3d", data: "supply", mode: "value", weight: "none", cohort: "all", past: "on" };
export const choice = { ...PLAIN };
export const differ = (/** @type {Choice} */ a, /** @type {Choice} */ b) => Object.entries(a).some(([key, value]) => b[/** @type {"data"} */ (key)] !== value);
/** The day chosen, if it isn't the last: an address or a memory that named the last day would stay on it as days come. @type {number | undefined} */
let chosenDay;
/** A view is kept once the reader has pressed for one: an address from someone who never did opens as the page does. */
let viewChosen = false;

/** What a choice asks the server for, the ages shown together as all of them. @returns {import("./data.js").Asked} */
export const asks = (/** @type {Choice} */ { data, cohort, weight }) => ({ data, weight, cohort: cohort.startsWith("split:") ? "all" : cohort });
/** The ages to show together, with an amount: a change has no parts. */
export const togetherOf = (/** @type {{ cohort: string, mode: string }} */ { cohort, mode }) => (mode === "value" ? TOGETHER[cohort] : undefined);

// ── Kept, and read back ──

const KEPT = "satoshi-trail:settings", VERSION = 2;
/** The day to open on, undefined for the last. */
export function restore() {
  /** @type {Record<string, any>} */
  let stored = {};
  // (Storage can be refused; the summaries are the old page's.)
  try {
    stored = JSON.parse(localStorage.getItem(KEPT) ?? "{}") ?? {};
    localStorage.removeItem("satoshi-trail:summaries:v3");
  } catch {}
  const asked = new URLSearchParams(location.search), values = { dimension: ["2d", "3d"], past: ["on", "off"], ...Object.fromEntries(Object.entries(menus).map(([key, menu]) => [key, [...menu.options].map(({ value }) => value)])) };
  for (const [key, allowed] of Object.entries(values)) {
    const found = [asked.get(key), stored[key]].find((value) => allowed.includes(value));
    if (!found) continue;
    choice[/** @type {"data"} */ (key)] = found;
    if (key === "dimension") viewChosen = true;
  }
  const day = [asked.get("date"), stored.v === VERSION && stored.date].find((date) => /^\d{4}-\d\d-\d\d$/.test(date) && !Number.isNaN(Date.parse(date)));
  chosenDay = day ? dayOf(day) : undefined;
  sync();
  return chosenDay;
}

let keeping = 0;
function keep() {
  clearTimeout(keeping);
  keeping = 0;
  const { dimension, past, ...menusChosen } = choice, all = { ...menusChosen, ...(viewChosen && { dimension }), ...(past === "off" && { past }), ...(chosenDay !== undefined && { date: isoOf(chosenDay) }) };
  try {
    localStorage.setItem(KEPT, JSON.stringify({ ...all, v: VERSION }));
  } catch {}
  const url = new URL(location.href);
  for (const key of ["dimension", "past", "date"]) url.searchParams.delete(key);
  for (const [key, value] of Object.entries(all)) url.searchParams.set(key, value);
  history.replaceState(history.state, "", url);
}
/** Keeps the choice and the day: a moment later, as browsers allow an address only so many changes. */
export function remember(/** @type {number | undefined} */ day) {
  chosenDay = day;
  clearTimeout(keeping);
  keeping = setTimeout(keep, 200);
}
addEventListener("pagehide", () => keeping && keep());

// ── The controls ──

const past = $("past");
/** Writes each control as the choice is. */
function sync() {
  for (const [key, menu] of Object.entries(menus)) menu.value = choice[/** @type {"data"} */ (key)];
  for (const option of menus.cohort.options) if (option.value.startsWith("split:")) option.disabled = choice.mode !== "value";
  if (choice.mode !== "value" && choice.cohort.startsWith("split:")) menus.cohort.value = "all";
  for (const view of /** @type {const} */ (["2d", "3d"])) /** @type {HTMLInputElement} */ ($(`view-${view}`)).checked = choice.dimension === view;
  past.setAttribute("aria-checked", String(choice.past === "on"));
  for (const menu of Object.values(menus)) {
    const word = menu.selectedOptions[0].text, shown = /** @type {HTMLElement} */ (menu.previousElementSibling);
    shown.textContent = word;
    // (With no room for every word, the long ones give way and every menu stays in sight.)
    /** @type {HTMLElement} */ (menu.parentElement).style.flexShrink = word.length > 10 ? "1" : "0";
  }
}
/** Calls `changed` once a control has changed the choice, with what it was. */
export function onChoice(/** @type {(was: Choice) => void} */ changed) {
  const change = (/** @type {Partial<Choice>} */ now) => {
    const was = { ...choice };
    Object.assign(choice, now);
    sync();
    changed(was);
  };
  for (const [key, menu] of Object.entries(menus)) menu.addEventListener("change", () => change({ [key]: menu.value }));
  for (const view of /** @type {const} */ (["2d", "3d"])) $(`view-${view}`).addEventListener("change", () => ((viewChosen = true), change({ dimension: view })));
  past.addEventListener("click", () => change({ past: choice.past === "on" ? "off" : "on" }));
}
/** A change in words: "1-month change". */
export const modeName = (/** @type {string} */ mode) => [...menus.mode.options].find(({ value }) => value === mode)?.text.toLowerCase();
