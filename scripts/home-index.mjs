// Home's last part, every app from A to Z, written into index.html by home.mjs from the same apps.json as the rows above it.

/** @typedef {import("../website/assets/home/page.js").App} App */
/** How wide home.css sets a question on an open Duo, in letters: a longer one would take a second line, and every row is to be as high. */
export const LINE = 34;
/** Its own site, not a page here: it has no row and no pictures, only its place in the list. */
const STATS = { name: "Status", asks: "Is Bitview up, fast and used?", link: 'href="https://stats.bitview.space/"' };

/** The letters that begin a column when the list stands in `of` of them, the longest as short as it can be. (Left to the browser, one column was three apps longer than the next.) @param {[string, unknown[]][]} letters @param {number} of */
function begins(letters, of) {
  // (A letter takes the room of its apps, and a quarter of one more before the next.)
  const rooms = letters.map(([letter, { length }]) => ({ letter, room: length + 0.25 }));
  for (let most = Math.max(...rooms.map(({ room }) => room)); ; most += 0.25) {
    const first = [];
    let high = Infinity;
    for (const { letter, room } of rooms) if ((high += room) > most) first.push(letter), (high = room);
    if (first.length <= of) return first.slice(1);
  }
}

/** @param {typeof import("../website/assets/home/page.js")} page @param {(app: string) => string} asks */
export function everyApp({ APPS, named }, asks) {
  const apps = [...Object.keys(APPS).map((app) => ({ name: named(/** @type {App} */ (app)), asks: asks(app), link: `href="/${app}/" data-opens="${app}"` })), STATS].sort((a, b) => a.name.localeCompare(b.name, "en"));
  const letters = [...Map.groupBy(apps, ({ name }) => name[0].toUpperCase())], breaks = [2, 3, 4].map((of) => ({ of, first: begins(letters, of) }));
  const begun = (/** @type {string} */ letter) => breaks.filter(({ first }) => first.includes(letter)).map(({ of }) => of).join(" ");
  const row = (/** @type {typeof STATS} */ { name, asks, link }) => `<li><a ${link}><strong>${name}</strong> <span>${asks}</span></a></li>`;
  return `  <section class="every" id="every"><h2>Every app, A to Z</h2><div class="letters">${letters.map(([letter, its]) => `<section${begun(letter) && ` data-begins="${begun(letter)}"`}><h3>${letter}</h3><ul>${its.map(row).join("")}</ul></section>`).join("")}</div></section>\n`;
}
