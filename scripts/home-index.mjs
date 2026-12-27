// Home's last part, every app from A to Z, written into index.html by home.mjs from the same list as the rows above it.

/** Its own site, not a page here: it has no row and no pictures, only its place in the list. */
const STATS = { name: "Status", link: 'href="https://stats.bitview.space/"' };

/** The letters that begin a column when the list stands in `of` of them, the longest as short as it can be. (Left to the browser, one column was three apps longer than the next.) @param {[string, unknown[]][]} letters @param {number} of */
function begins(letters, of) {
  // (A letter takes the room of its apps, and about a third of one more before the next, as home.css sets them.)
  const rooms = letters.map(([letter, { length }]) => ({ letter, room: length + 0.35 }));
  for (let most = Math.max(...rooms.map(({ room }) => room)); ; most += 0.05) {
    const first = [];
    let high = Infinity;
    for (const { letter, room } of rooms) if ((high += room) > most) first.push(letter), (high = room);
    if (first.length <= of) return first.slice(1);
  }
}

/** @param {string[]} all @param {(app: string) => string} named */
export function everyApp(all, named) {
  const apps = [...all.map((app) => ({ name: named(app), link: `href="/${app}/" data-opens="${app}"` })), STATS].sort((a, b) => a.name.localeCompare(b.name, "en"));
  const letters = [...Map.groupBy(apps, ({ name }) => name[0].toUpperCase())], breaks = [2, 3, 4, 6].map((of) => ({ of, first: begins(letters, of) }));
  const begun = (/** @type {string} */ letter) => breaks.filter(({ first }) => first.includes(letter)).map(({ of }) => of).join(" ");
  const row = (/** @type {typeof STATS} */ { name, link }) => `<li><a ${link}>${name}</a></li>`;
  return `  <section class="every" id="every"><h2>Every app, A to Z</h2><div class="letters">${letters.map(([letter, its]) => `<section${begun(letter) && ` data-begins="${begun(letter)}"`}><h3>${letter}</h3><ul>${its.map(row).join("")}</ul></section>`).join("")}</div></section>\n`;
}
