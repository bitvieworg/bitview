// @ts-check
// "Where is it now?": the sheet that takes a payment's id, or the address it went to.
import { write } from "./headline.js";

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
const dialog = /** @type {HTMLDialogElement} */ ($("ask")), field = /** @type {HTMLInputElement} */ ($("id"));
/** Where the page stood: Safari moves it to make room for the keyboard. */
let top = 0;
/** When it opened. */
let since = -Infinity;

export const isOpen = () => dialog.open;
export function openSheet() {
  top = scrollY;
  since = performance.now();
  dialog.show();
  $("dim").hidden = false;
}
export function closeSheet() {
  dialog.close();
  $("dim").hidden = true;
  field.value = "";
  scrollTo({ top, behavior: "instant" });
}
/** The id or the address in a text; "" when there is none. Nothing else of what one pastes leaves the page. @param {string} text */
function named(text) {
  const [id] = text.match(/(?<![0-9a-z])(?:[0-9a-f]{64}|bc1[02-9ac-hj-np-z]{11,87})(?![0-9a-z])/i) ?? [];
  return id?.toLowerCase() ?? text.match(/(?<![0-9A-Za-z])[13][1-9A-HJ-NP-Za-km-z]{25,34}(?![0-9A-Za-z])/)?.[0] ?? "";
}
/** What was copied, if it names a payment. Safari asks first, with its own "Paste"; a no, or a browser that can't, is "". */
export const copied = async () => named(await navigator.clipboard?.readText().catch(() => "") ?? "");
// The touch that waves Safari's "Paste" away opens the sheet under the finger: it presses nothing there.
addEventListener("click", (event) => { if (dialog.open && performance.now() - since < 400) { event.stopImmediatePropagation(); event.preventDefault(); } }, true);
/** Calls `then` with each id or address one gives. @param {(id: string) => void} then */
export function onId(then) {
  const look = (/** @type {string} */ text) => {
    const id = named(text);
    if (id) then(id);
    else write($("wrong"), "That isn’t a payment’s id, which has 64 letters and numbers, or an address.");
  };
  dialog.onsubmit = (event) => { event.preventDefault(); look(field.value); };
  field.oninput = (event) => {
    const id = named(field.value);
    // (An address typed by hand looks like one long before its end: Enter says when.)
    if (id.length === 64 || (id && /** @type {InputEvent} */ (event).inputType === "insertFromPaste")) then(id);
  };
  $("paste").onclick = async () => {
    // (Not there on a plain-http page that isn't localhost, as a Bitview of one's own.)
    const text = await navigator.clipboard?.readText().catch(() => undefined);
    if (text !== undefined) return look(text);
    write($("wrong"), "This page can’t read what you copied. Paste it into the field yourself.");
    field.focus();
  };
}
