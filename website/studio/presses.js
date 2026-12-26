// @ts-check
// A press made before what answers it is in (the app, then its rest: later.js) waits for it and is then had as it was.
import { typing } from "/studio/elements.js";

// Replayed in order once the rest is in, the last of each kind only (three taps would open, close, open).
// Not held: a press on the chart, a key's default but the page's chords (⌘K would open the browser's search), a way
// out of a failure (a start over, a picture's way back), a link.
const PRESSES = ["click", "dblclick", "contextmenu", "keydown"];
/** @type {Map<string, Map<unknown, Event>>} */
const kept = new Map([...PRESSES, "popstate", "hashchange", "storage"].map((type) => [type, new Map()]));
const appIn = /** @type {PromiseWithResolvers<void>} */ (Promise.withResolvers());
/** Runs what's given once the rest is in; till the app is, once it can be asked. @type {(run: () => void) => void} */
let whenIn = (run) => void appIn.promise.then(() => whenIn(run));
let ask = () => {};
/** @param {Event} event */
const kindOf = (event) => (event instanceof MouseEvent ? (event.target instanceof Element && event.target.closest("button, a, [role=button], [data-action]")) || event.target
  : event instanceof KeyboardEvent ? [event.metaKey, event.ctrlKey, event.altKey, event.shiftKey, event.key].join() : "key" in event ? event.key : "");
/**
 * In a field, the keys it edits with (undo, redo, select all, the clipboard) stay the field's own.
 * @param {Event} event
 */
const pageChord = (event) => event instanceof KeyboardEvent && (event.metaKey || event.ctrlKey) && event.key.length === 1
  && !(typing(event.target) && "acvxyz".includes(event.key.toLowerCase()))
  && Boolean(document.querySelector(`[data-kbd="${event.shiftKey ? "⇧ " : ""}⌘ ${CSS.escape(event.key.toUpperCase())}"]`));
/** @param {Event} event */
function hold(event) {
  ask();
  if (!event.isTrusted || (event.target instanceof Element && event.target.closest("#offline, #picture-leave, .booting"))) return;
  // (A link needs nothing of the app.)
  if (event instanceof MouseEvent && event.target instanceof Element && event.target.closest("a[href]")) return;
  event.stopImmediatePropagation();
  if (event.type === "click" || event.type === "contextmenu" || pageChord(event)) event.preventDefault();
  const kinds = /** @type {Map<unknown, Event>} */ (kept.get(event.type)), kind = kindOf(event);
  kinds.set(kind, event);
  whenIn(() => kinds.get(kind) === event && (kinds.delete(kind), event.target?.dispatchEvent(new /** @type {any} */ (event.constructor)(event.type, event))));
}
/** Every press from now on waits. */
export function holdPresses() {
  for (const type of kept.keys()) addEventListener(type, hold, true);
}
/** The app is in: what it asks for the rest by, and what it runs once that's in. @param {() => void} asks @param {(run: () => void) => void} withRest */
export function heldFor(asks, withRest) {
  ask = asks;
  whenIn = withRest;
  appIn.resolve();
}
/** The rest is in: presses are had as they come. */
export function letPresses() {
  for (const type of kept.keys()) removeEventListener(type, hold, true);
}
/** A press is of its moment: let go of, not done minutes on as the rest comes. A step reads where it is now: kept. */
export function forgetPresses() {
  for (const type of PRESSES) kept.get(type)?.clear();
}
/** A hash change held till the rest is in: the address has a link the app hasn't heard of, not to be taken from it. */
export const linkUnheard = () => Boolean(kept.get("hashchange")?.size);
