// @ts-check
// The visitor's own days: a name on a date, kept in this browser and nowhere else.
const KEY = "calendar.yours";
/** @returns {Record<string, string>} date to name */
export function yours() {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    return v && typeof v === "object" ? v : {};
  } catch {
    return {};
  }
}
/** Names a date, or forgets it when the name is empty. False when the browser keeps nothing. */
export function keep(/** @type {string} */ iso, /** @type {string} */ name) {
  const all = yours();
  if (name) all[iso] = name;
  else delete all[iso];
  try {
    localStorage.setItem(KEY, JSON.stringify(all));
    return true;
  } catch {
    return false;
  }
}
export const safe = (/** @type {string} */ s) => s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
