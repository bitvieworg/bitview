// @ts-check
// Under the first screen: the same hall, seen from closer by. One picture and few words each, drawn in advance (brain, satoshi/top-4-next/below.py).
// A block of gold is always 50 bitcoin of this miner's; everything else is counted in coins.
import { FIRST } from "./data.js";
import { count, day, held, large, wait } from "./words.js";
/** @typedef {import("./data.js").Known} Known */

const PEAK = { time: Date.UTC(2025, 9, 6) / 1000, usd: 125651.43 }; // one bitcoin at its highest so far
const HARDER = Date.UTC(2009, 11, 30) / 1000; // until then a block took the least work it can, which is what the network's difficulty counts in
const YEAR = 365.25 * 86400;

/** A picture of the hall, by night and by day. `marks`: words in it, each with its place in hundredths of the picture's width and height; `left`: how much of the word lies left of it, its place's own share where not said, moved where it would pass the page's margin.
 * @param {string} name @param {number} height for a width of 804 @param {string} alt @param {[string, number, number, number?][]} [marks] */
const picture = (name, height, alt, marks = []) => `<figure class="hall ${name}"><picture><source media="(prefers-color-scheme: dark)" srcset="./below/${name}-dark.webp" /><img src="./below/${name}-light.webp" width="804" height="${height}" alt="${alt}" loading="lazy" /></picture>${marks.map(([text, x, y, left = x]) => `<span style="left: ${x}%; top: ${y}%; translate: clamp(var(--left) - ${x}cqw, -${left}%, 100cqw - ${x}cqw - var(--right) - 100%)">${text}</span>`).join("")}</figure>`;

/** The room of the first screen, in the shape that fits. @param {string} kind @param {string} [theme] */
const room = (kind, theme = "") => [["tall", "(max-aspect-ratio: 68/100)"], ["square", "(max-aspect-ratio: 120/100)"], ["wide", "(min-aspect-ratio: 120/100)"]].map(([shape, fits]) => `<source media="${fits}${theme && ` and (prefers-color-scheme: ${theme})`}" srcset="./film/${shape}-${theme && `${theme}-`}${kind}.webp" />`).join("");

const said = (/** @type {string[]} */ ...lines) => lines.map((line) => `<p>${line}</p>`).join("");
/** A part: its title and a line or two, the picture, a line or two more. @param {string} title @param {string} before @param {string} shown @param {string} [after] */
const part = (title, before, shown, after = "") => `<section class="part"><div class="told"><h2>${title}</h2>${before}</div>${shown}${after && `<div class="more">${after}</div>`}</section>`;

/** @param {HTMLElement} box @param {Known} known @param {Awaited<ReturnType<typeof import("./data.js").readToday>>} today */
export function parts(box, { list, at, sure, last, unmoved }, today) {
  const { blocks, unmarked } = list, own = blocks.filter((b) => b.height !== FIRST), end = own[own.length - 1].time;
  const spent = own.filter((b) => b.moved), stays = own.length - spent.length;
  const unlisted = !spent.some((b) => b.moved?.height === last.height); // (one more than the list has, or several)
  const thousand = (/** @type {number} */ some, /** @type {number} */ of) => count(Math.round(some / of * 1000));
  const early = own.filter((b) => b.time < HARDER), pace = (HARDER - own[0].time) / early.length; // seconds from one block to the next

  box.hidden = false;
  box.innerHTML = held([
    part(unlisted ? `At least ${count(spent.length + 1)} of these blocks were spent` : `Only ${count(spent.length)} of these blocks were spent`,
      said(`Back then, whoever found a block, a page of Bitcoin’s record, got 50 new bitcoin. One miner, likely Bitcoin’s maker, seems to have found ${count(own.length)}${unlisted ? "" : `, and never touched ${count(stays)}`}.`),
      picture("gap", 642, "A row of gold blocks with one place empty", [["Block 9 stood here", 49, 82]]),
      said(`<a href="/explorer/block/9">Block\u00a09</a> was spent first, on January\u00a012, 2009, in the first payment ever made with bitcoin. The last went on ${day(last.time)}${sure ? ", and none since" : ""}.`)),

    part(`Seventeen months, then no trace`,
      said(`Each pile is one month’s blocks, each row a year. The last was found on ${day(end)}.`),
      picture("road", 900, "Months laid out in rows, a row for each year: seventeen piles of gold in the first two rows, then only empty places up to 2026", [["January 2009", 5, 85], ["2026", 17, 15.5]]),
      said(`This miner may have stopped, or only changed programs. After July 2010 its trace can’t be followed.`)),

    part(`How can anybody tell?`,
      said(`Each time it was run, Bitcoin’s first program counted up from zero, like a taxi’s meter. It left the count in each block it found.`),
      picture("counts", 760, "Blocks 1 to 14 in the order they were found, each with its count. In gold, one computer’s: 4, 11, 14, 26, 32, 35, 43, 44, 52, which paid Hal Finney, 54 and 59. Then 12 in white, somebody else’s. Then 60 and 62 in gold", [["Counts in blocks 1 to 14. Gold: one computer", 4, 7, 0], ["↑ paid Hal Finney", 62, 55, 0], ["↑ somebody else’s", 30, 84, 0], [`${count(own.length - own.filter((b) => b.height <= 14).length)}<br />more gold<br />blocks`, 77.5, 72.5, 0]]),
      said(`Hal Finney <a href="https://bitcointalk.org/index.php?topic=155054.0">wrote</a> that the payment came from Satoshi, Bitcoin’s maker. So the gold is likely Satoshi’s. Nobody has proved it.`)),

    part(`A home computer was enough`,
      said(`In 2009, this miner found a block every ${wait(0, pace)}.${today.work ? ` Today, the same computing power would need ${large(pace * today.work / YEAR)} years to find one.` : ""}`),
      picture("computer", 642, "The old computer on the desk, its screen dark, the lamp still on beside it"),
      said(`Any computer at home could do it then.`)),

    part(`Others spent most of theirs`,
      said(`In the same months, ${count(unmarked.blocks)} more blocks were found, nearly all by others. The gold ones were never spent.`),
      picture("rest", 884, "Two fields of a thousand places: the left one full of gold, the right one mostly empty", [[`<b>${thousand(stays, own.length)}</b>of 1,000 of<br />this miner’s blocks`, 22, 1], [`<b>${thousand(unmarked.unmoved, unmarked.blocks)}</b>of 1,000<br />other blocks`, 78, 1]])),

    part(`$${large(unmoved * PEAK.usd)}, left untouched`,
      said(`That’s what they were worth on ${day(PEAK.time)}, at bitcoin’s highest price. Each pile is the most they were worth that year.`),
      picture("worth", 640, "Piles of gold coins, one for each year, from a single coin in 2013 to 134 in 2025 and 104 in 2026", [["one coin: $1 billion", 5, 22], ["2013", 5, 90], ["2026", 95, 90]]),
      said(`${today.usd ? `Today it’s $${large(unmoved * today.usd)}. ` : ""}They’re about ${Math.round(unmoved / (today.all ?? 20_129_238) * 100)}% of all the bitcoin there is.`)),

    part(`The very first can never be spent`,
      said(`Bitcoin began with block 0, on ${day(blocks[0].time)}. The program never let anybody spend its 50 bitcoin.`),
      picture("zero", 804, "A block of dark stone, hundreds of silver coins around it on the floor", [["one coin: 100 payments", 5, 93]]),
      said(`People still send bitcoin to its address: more than 84,000 payments so far, nearly 58 bitcoin together. Whoever has the key to it could spend what they sent. So far, nobody has.`)),

    `<section class="end">
      <picture>${room("first", "dark")}${room("first", "light")}<img src="./film/tall-dark-first.webp" alt="The desk and the block from the beginning. The computer’s screen comes on." loading="lazy" /></picture>
      <picture>${room("lit")}<img class="lit" src="./film/tall-lit.webp" alt="" loading="lazy" /></picture>
      <div class="told"><h2>What if somebody comes back?</h2><p>Nobody knows why they were left. Whoever has the key to a block can spend it.</p></div>
      <span>What it might look like</span>
    </section>
    <div class="more">
      ${said("If any of these blocks is spent, everybody can see which one, and when. Nobody can see who did it. This page checks every minute, and would say so at the top.")}
    </div>`,
  ].join("")) + `
  <footer>
    <span>Counted by Bitview from Bitcoin’s own record, up to block&nbsp;${count(sure ? at.height : list.height)}. Sergio Demian Lerner found this miner’s pattern in 2013. Which blocks are gold is an estimate, from their counts and one more number in each.</span>
    <button data-send="./">Send this page</button><a href="/api/series/is_patoshi">How the blocks are picked</a>
    <a class="name" href="/" aria-label="Bitview">${picture("name", 402, "")}</a>
  </footer>`;
  const ending = /** @type {HTMLElement} */ (box.querySelector(".end"));
  new IntersectionObserver(([seen]) => ending.classList.toggle("on", seen.isIntersecting), { threshold: 0.6 }).observe(ending);
}
