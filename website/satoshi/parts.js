// @ts-check
// Under the first screen: the same hall, seen from closer by. One picture and few words each, drawn in advance (brain, satoshi/top-4-next/below.py).
// A block of gold is always 50 bitcoin of this miner's; everything else is counted in coins.
import { FIRST } from "./data.js";
import { count, day, held, large, wait } from "./words.js";
/** @typedef {import("./data.js").Known} Known */

const PEAK = { time: Date.UTC(2025, 9, 6) / 1000, usd: 125651.43 }; // one bitcoin at its highest so far
const HARDER = Date.UTC(2009, 11, 30) / 1000; // until then a block took the least work it can, which is what the network's difficulty counts in
const YEAR = 365.25 * 86400;

/** A picture of the hall, by night and by day. `marks`: words in it, each with its place in hundredths of the picture's width and height; the same share of the word lies left of it, so none leaves the picture.
 * @param {string} name @param {number} height for a width of 804 @param {string} alt @param {[string, number, number][]} [marks] */
const picture = (name, height, alt, marks = []) => `<figure class="hall ${name}"><picture><source media="(prefers-color-scheme: dark)" srcset="./below/${name}-dark.webp" /><img src="./below/${name}-light.webp" width="804" height="${height}" alt="${alt}" loading="lazy" /></picture>${marks.map(([text, x, y]) => `<span style="left: ${x}%; top: ${y}%; translate: -${x}%">${text}</span>`).join("")}</figure>`;

/** The room of the first screen, in the shape that fits. @param {string} kind @param {string} [theme] */
const room = (kind, theme = "") => [["tall", "(max-aspect-ratio: 68/100)"], ["square", "(max-aspect-ratio: 120/100)"], ["wide", "(min-aspect-ratio: 120/100)"]].map(([shape, fits]) => `<source media="${fits}${theme && ` and (prefers-color-scheme: ${theme})`}" srcset="./film/${shape}-${theme && `${theme}-`}${kind}.webp" />`).join("");

const said = (/** @type {string[]} */ ...lines) => lines.map((line) => `<p>${line}</p>`).join("");
/** What few will want, behind the question it answers. @param {string} question @param {string[]} answer */
const fold = (question, ...answer) => `<details><summary>${question}</summary>${said(...answer)}</details>`;
/** A part: its title and a line or two, the picture, a line or two more. @param {string} title @param {string} before @param {string} shown @param {string} after */
const part = (title, before, shown, after) => `<section class="part"><div class="told"><h2>${title}</h2>${before}</div>${shown}<div class="more">${after}</div></section>`;

/** @param {HTMLElement} box @param {Known} known @param {Awaited<ReturnType<typeof import("./data.js").readToday>>} today */
export function parts(box, { list, at, sure, last, unmoved }, today) {
  const { blocks, unmarked } = list, own = blocks.filter((b) => b.height !== FIRST), end = own[own.length - 1].time;
  const spent = own.filter((b) => b.moved), stays = own.length - spent.length, whole = Math.floor(unmoved);
  const unlisted = !spent.some((b) => b.moved?.height === last.height); // (one more than the list has, or several)
  const thousand = (/** @type {number} */ some, /** @type {number} */ of) => count(Math.round(some / of * 1000));
  const early = own.filter((b) => b.time < HARDER), pace = (HARDER - own[0].time) / early.length; // seconds from one block to the next

  box.hidden = false;
  box.innerHTML = held([
    part(unlisted ? `At least ${count(spent.length + 1)} of these blocks were spent` : `Only ${count(spent.length)} of these blocks were spent`,
      said(`One miner seems to have found ${count(own.length)} blocks, each with 50 new bitcoin${unlisted ? "" : `, and never touched ${count(stays)} of them`}.`),
      picture("gap", 642, "A row of gold blocks with one place empty", [["Block 9 stood here", 49, 82]]),
      fold("What’s a block, and where did those go?",
        `A block is a page of Bitcoin’s record. Whoever finds one gets new bitcoin, 50 back then.`,
        `<a href="/explorer/block/9">Block\u00a09</a> was the first to go. On January 12, 2009, 10 of its bitcoin went to Hal Finney, the first payment ever made with bitcoin, and 40 back to the miner. Nobody knows who spent the other blocks. The last went on ${day(last.time)}${sure ? ", and none since" : ""}.`,
        ...(unlisted ? [] : [`The ${count(stays)} blocks left hold ${count(whole)} bitcoin: 50 each, and ${count(whole - stays * 50)} in fees altogether.`]))),

    part(`Seventeen months, then no trace`,
      said(`Each pile is one month’s blocks, each row a year. The last was found on ${day(end)}.`),
      picture("road", 900, "Months laid out in rows, a row for each year: seventeen piles of gold in the first two rows, then only empty places up to 2026", [["January 2009", 5, 85], ["2026", 17, 15.5]]),
      said(`This miner may have stopped, or only changed programs. After July 2010 its trace can’t be followed.`)),

    part(`How can anybody tell?`, "",
      picture("lanes", 900, "Blocks laid out in the order they were found, low counts at the bottom and high ones at the top: one miner’s in steep lines of gold, everybody else’s in flat lines of white", [["↑ more attempts", 3, 11], ["this miner", 50, 11], ["everybody else", 3, 50], ["March 13", 3, 91], ["March 25, 2009", 97, 91]]),
      said(`The first mining program wrote a count of its attempts into each block. One miner’s climbs far faster than the others’. That miner found ${count(own.filter((b) => b.height <= 100).length)} of the first 100 blocks: likely Satoshi.`)
      + fold("Why likely Satoshi?",
        `Satoshi is the name bitcoin’s maker used; nobody knows who that was. Hardly anybody else was mining when the first blocks were found. And Hal Finney, one of the first to run bitcoin, <a href="https://bitcointalk.org/index.php?topic=155054.0">wrote</a> that it was Satoshi who sent him that first payment. So it’s likely, but nobody has proved it.`,
        `Sergio Demian Lerner found the pattern in 2013. The count starts again now and then, so one miner makes several lines. About 1,100 more blocks are probably this miner’s, too. They aren’t counted here.`)),

    part(`A home computer was enough`,
      said(`In 2009, this miner found a block every ${wait(0, pace)}.${today.work ? ` Today, the same computing power would need ${large(pace * today.work / YEAR)} years to find one.` : ""}`),
      picture("computer", 642, "The old computer on the desk, its screen dark, the lamp still on beside it"),
      said(`Any computer at home could do it then.${today.work ? ` Now a block takes ${large(today.work)} times the work.` : ""}`)),

    part(`Others spent most of theirs`,
      said(`In the same months, ${count(unmarked.blocks)} more blocks were found, nearly all by others. The gold ones were never spent.`),
      picture("rest", 884, "Two fields of a thousand places: the left one full of gold, the right one mostly empty", [[`<b>${thousand(stays, own.length)}</b>of 1,000 of<br />this miner’s blocks`, 22, 1], [`<b>${thousand(unmarked.unmoved, unmarked.blocks)}</b>of 1,000<br />other blocks`, 78, 1]]),
      said(`${count(unmarked.unmoved)} of the ${count(unmarked.blocks)} are still there.`)),

    part(`$${large(unmoved * PEAK.usd)}, left untouched`,
      said(`That’s what they were worth on ${day(PEAK.time)}, at bitcoin’s highest price. Each pile is the most they were worth that year.`),
      picture("worth", 640, "Piles of gold coins, one for each year, from a single coin in 2013 to 134 in 2025 and 104 in 2026", [["one coin: $1 billion", 5, 22], ["2013", 5, 90], ["2026", 95, 90]]),
      said(`${today.usd ? `Today it’s $${large(unmoved * today.usd)}. ` : ""}They’re about ${Math.round(unmoved / (today.all ?? 20_129_238) * 100)}% of all the bitcoin there is.`)),

    part(`The very first can never be spent`,
      said(`Bitcoin began with block 0, on ${day(blocks[0].time)}. The program never let anybody spend its 50 bitcoin.`),
      picture("zero", 804, "A block of dark stone, hundreds of silver coins around it on the floor", [["one coin: 100 payments", 5, 93]]),
      said(`People still send bitcoin to its address: more than 84,000 payments so far, nearly 58 bitcoin together.`)
      + fold("Can anybody spend those?", `Whoever has the key to that address could. So far, nobody has spent any. Block 0 isn’t counted on this page.`)),

    `<section class="end">
      <picture>${room("first", "dark")}${room("first", "light")}<img src="./film/tall-dark-first.webp" alt="The desk and the block from the beginning. The computer’s screen comes on." loading="lazy" /></picture>
      <picture>${room("lit")}<img class="lit" src="./film/tall-lit.webp" alt="" loading="lazy" /></picture>
      <div class="told"><h2>What if somebody comes back?</h2><p>Nobody knows why they were left. Whoever has the key to a block can spend it.</p></div>
      <span>What it might look like</span>
    </section>
    <div class="more">
      ${said("This page checks every minute: if one is spent, it says so at the top.")}
      ${fold("Who could it be, and what then?",
        "Whoever it was may have died, lost the keys, or chosen never to use them. Somebody else may have been given a key, or find one. One day a strong enough quantum computer may work them out, too.",
        "Everybody would see which block it was and when. The record itself wouldn’t say who. What it would do to the price, nobody knows.")}
    </div>`,
  ].join("")) + `
  <footer>
    <span>Counted by Bitview from Bitcoin’s own record, up to block&nbsp;${count(sure ? at.height : list.height)}.</span>
    <button data-send="./">Send this page</button><a href="/api/series/is_patoshi">How the blocks are picked</a>
    <a class="name" href="/" aria-label="Bitview">${picture("name", 402, "")}</a>
  </footer>`;
  const ending = /** @type {HTMLElement} */ (box.querySelector(".end"));
  new IntersectionObserver(([seen]) => ending.classList.toggle("on", seen.isIntersecting), { threshold: 0.6 }).observe(ending);
}
