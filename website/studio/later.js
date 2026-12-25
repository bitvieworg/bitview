// @ts-check
// The rest (rest.js, rest.css): what a first chart doesn't run, loaded after it draws, so it isn't in the way.
import { restFiles } from "/studio/elements.js";
import { forgetPresses, heldFor, holdPresses, letPresses } from "/studio/presses.js";
/** @typedef {typeof import("/studio/rest.js")} Rest */
/** @type {Rest["command"]} */
export let command;
/** @type {Rest["pen"]} */
export let pen;
/** @type {Rest["grid"]} */
export let grid;
/** @type {Rest["heatmaps"]} */
export let heatmaps;
/** @type {Rest["inspector"]} */
export let inspector;
/** @type {Rest["menus"]} */
export let menus;
/** @type {Rest["presetsEdit"]} */
export let presetsEdit;
/** @type {Rest["gestures"]} */
export let gestures;
/** @type {Rest["xkcd"]} */
export let xkcd;
const restIn = /** @type {PromiseWithResolvers<void>} */ (Promise.withResolvers());
/** @type {Promise<void> | undefined} */
let loading;
/**
 * One rule for what runs before the rest is in (its modules are set together, so `command` says all are): what needs
 * its answer waits (`withRest(run)`, or `if (waitsForRest(f)) return;` in a function called again then); what only
 * undoes its own (a dialog, a menu, a pen) or draws what the rest draws as it comes in is skipped: `menus?.hideMenu()`.
 * @param {() => void} run
 */
export const withRest = (run) => (command ? run() : void restIn.promise.then(run));
/** @param {() => void} again @returns {boolean} whether it waits: `again` is called once the rest is in. */
export const waitsForRest = (again) => !command && (withRest(again), true);
// Failed (the server lost): asked again by the next press or the live check.
export const loadRest = () => (loading ??= Promise.all([(restFiles(), import("/studio/rest.js")), restSheet()]).then(([rest]) => {
  ({ command, pen, grid, heatmaps, inspector, menus, presetsEdit, gestures, xkcd } = rest);
  letPresses();
  restIn.resolve();
}, (error) => {
  loading = undefined;
  forgetPresses();
  throw error;
}));
/** @type {Promise<unknown> | undefined} */
let sheet;
// In before anything it styles shows.
const restSheet = () => (sheet ??= new Promise((resolve, reject) => {
  const link = Object.assign(document.createElement("link"), { rel: "stylesheet", href: import.meta.resolve("/studio/rest.css") });
  link.onload = resolve;
  link.onerror = () => (link.remove(), (sheet = undefined), reject(new Error("/studio/rest.css did not load")));
  document.head.append(link);
}));
export const askRest = () => void loadRest().catch(() => {});
heldFor(askRest, withRest);
holdPresses();
addEventListener("pointerdown", askRest, true);
