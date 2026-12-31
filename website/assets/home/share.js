// @ts-check
// A page's share card made from its picture on Home: the picture, its name in Home's lettering, one figure and a line that says
// what it is. The same files and the same figures as Home's (posters/, titles/, lines.js), a blog post's pencils drawn to its numbers (pencils/); how each lies is share.css. Loaded only
// where a card is made (data-card, docs/share-cards.md): a visitor's page never asks for it.
import { dollars } from "/gain-loss/words.js";
import { least } from "/settled/words.js";
import { figures, plan } from "./lines.js";
import look from "./share.css" with { type: "css" };

/**
 * What a card says: its figure and, where they have one, the line under it, which goes on from it as one sentence, and words over it (`lead`), which it ends or goes on, its name where it isn't its page's title (none: ""), its pencils where its picture is a row of them, the day its figure is of where that isn't today, and which of its pictures that day asks for where it has several (`view`, a class for share.css), and the address of a picture of its own (`picture`).
 * @typedef {{ figure: string, line?: string, lead?: string, name?: string, row?: import("./pencils/draw.js").Row, day?: string, view?: string, picture?: string }} Said (words between two * stand out: b)
 * What a post says on it (scripts/blog.mjs, from its file): its figure, which is the red pencil's, and its line as written, its day, and its pencils.
 * @typedef {{ figure: string, line: string, day: string, row: import("./pencils/draw.js").Row }} Post
 * What one that opens on a picture says: its title, its card's words, and its picture's address.
 * @typedef {{ title: string, line: string, picture: string }} Pictured
 * What Stack's plan came to, as its page opens (stack/index.html).
 * @typedef {{ worth: string, spent: string }} Plan
 * What Bottoms' ranking of today came to, as its page ranks it: its first line's worst miss, a percent, and how many it ranked.
 * @typedef {{ worst: number, many: number }} Ranked
 * What Growth's floor grew a year, as its page writes it: a string.
 * @type {Record<string, (own?: Post | Plan | Ranked | string) => Promise<Said | null | undefined>>}
 */
const CARDS = {
  // (A day still open can stand under the line: Home's other picture, the ball in the water, is that day's.)
  // (Its name begins a sentence whatever stands under it: over the figure alone, readers read "never 14.1% above".)
  never: async () => { const got = await figures("never"); return got && { lead: `has a day ended below Bitcoin’s ${got[2]}-\u2060week average price.`, figure: got[0], line: got[1] === "sunk" ? "below it so far today" : "above it today", view: got[1] === "sunk" ? "sunk" : "" }; },
  miners: async () => { const got = await figures("miners"); return got && { figure: got[1], line: `of the week’s new bitcoin came from ${got[0]} mining group${got[0] === 1 ? "" : "s"}` }; },
  exposed: async () => { const got = await figures("exposed"); return got && { figure: got[0], line: "of all bitcoin could be stolen by a future quantum computer" }; },
  // (The first line's worst miss, its score on the page: at one of the lows, nearer at the others, so "a crash low". Said as how far off, not how close: that read as a signal to buy on.)
  bottoms: async (own) => { const { worst, many } = /** @type {Ranked} */ (own); return { lead: `Even the best of ${many} signals missed a Bitcoin crash low by`, figure: `${worst.toFixed(1)}%` }; },
  // (Its page's headline, with the page's figure: what has been, as a growth a year alone reads as a promise.)
  growth: async (own) => ({ lead: "Bitcoin’s floor has grown", figure: /** @type {string} */ (own), line: "a year over the last four years" }),
  midlines: async () => { const got = await figures("midlines"); if (!got) return null; const [, way, line, far] = got; return { lead: "Bitcoin is", figure: far, line: `${far === "0.0%" ? "off" : way} ${line === "the middle price paid" ? "the middle price people paid for it" : "the price it has stayed closest to"}` }; },
  pendulum: async () => { const got = await figures("pendulum"); return got && { figure: `${got[0]}/100`, line: "is the mood of Bitcoin’s market: 0\u00a0for\u00a0fear, 100\u00a0for\u00a0hope" }; },
  // (The page's own opening plan, not Home's plain one: who came for another figure than the page's large one trusted it less. With what went in, so that it says no more than what happened. "Mostly when bitcoin was low" is its rule: more than half of the four years' dollars, 54% on 26 December 2026, bought on 24 days that closed at or under one of Bedrock's floors, about half off the record before or more.)
  stack: async (own) => { const { worth, spent } = /** @type {Plan} */ (own); return { lead: `${plan("four", "bitcoin’s big")}, is now worth`, figure: worth, line: `${spent} went in` }; },
  // (The larger of the two leads, and the hill and the crater are drawn to them.)
  "gain-loss": async () => { const got = await figures("gain-loss"); if (!got) return null; const [gained, lost, view] = got, [more, less] = [{ sum: gained, way: "gained" }, { sum: lost, way: "lost" }].sort((a, b) => b.sum - a.sum); return { figure: dollars(more.sum), line: `${more.way} in a day by bitcoins that moved. Others ${less.way} ${dollars(less.sum)}`, view }; },
  // (Its key stands over the salt; the least, in orange as its heaps, is never left out.)
  settled: async () => { const got = await figures("settled"); return got && { lead: "Each heap\na trillion", figure: got[0], line: `by bitcoin since 2009\n*At least ${least}* of it reached a different address` }; },
  // (Counted by Studio in its own list of charts, which it makes from what the server has. Asked of its global: named here, its app would be in the import map of every page with a card.)
  studio: async () => ({ figure: (await /** @type {any} */ (globalThis).studio.charts()).toLocaleString("en-US"), line: "Bitcoin charts\nready to open, or make your own" }),
  // (The newest post's.)
  blog: async (post) => ({ .../** @type {Said} */ (await CARDS.post(post)), name: "Blog" }),
  // (Its sentence's first word is its figure, whatever unit follows: "1.07M", "BTC hasn’t moved since 2009". And what it came from stays on one line.)
  post: async (post) => {
    const { figure, line, ...rest } = /** @type {Post} */ (post), [, first, words] = /** @type {RegExpExecArray} */ (/^(\S+) (.+)$/.exec(`${figure} ${line.replace(/(up|down) from /, "$1\u00a0from\u00a0")}`));
    return { ...rest, name: "", figure: first, line: words };
  },
  // (A post that opens on a picture: its title, its plain words, and that picture whole beside them.)
  pictured: async (post) => { const { title, line, picture } = /** @type {Pictured} */ (/** @type {unknown} */ (post)); return { name: "", figure: title, line, picture }; },
};

/** The card of `app` laid over its page, which waits for it before it says it's drawn; one that can't be made says why there, so nobody waits for it. @param {string} app @param {Post | Plan | Ranked | string} [own] what the page gives it */
export async function share(app, own) {
  try { await lay(app, own); } catch (error) { document.documentElement.setAttribute("data-drawing", `its card: ${error instanceof Error ? error.message : error}`); throw error; }
}
/** @param {string} app @param {Post | Plan | Ranked | string} [own] */
async function lay(app, own) {
  const said = await CARDS[app](own);
  if (!said) throw new Error(`${app}: no figure today for its card`);
  document.adoptedStyleSheets.push(look);
  const card = document.createElement("div"), part = (/** @type {string} */ tag, /** @type {string} */ words) => {
    const element = document.createElement(tag);
    element.append(...words.split("*").map((run, i) => (i % 2 ? part("b", run) : run)));
    return element;
  };
  card.id = "share-card", card.className = `${app} ${said.view ?? ""}`;
  const called = said.name ?? document.title.replace(/ · Bitview$/, "");
  if (called) {
    card.innerHTML = await (await fetch(`/assets/home/titles/${app}.svg`)).text();
    // (Lettering, not words: its label is what a check of the card reads.)
    const name = /** @type {SVGElement} */ (card.firstElementChild);
    name.removeAttribute("aria-hidden"), name.setAttribute("aria-label", called);
  }
  if (said.day) document.documentElement.style.setProperty("--card-dated", said.day);
  const figure = part("strong", said.figure), lead = said.lead ? [Object.assign(part("p", said.lead), { className: "lead" })] : [], line = said.line ? [part("p", said.line)] : [];
  card.append(...lead, figure, ...line);
  document.body.append(card);
  // (A picture still coming isn't a page's to wait for; and the longest figures and lines are set smaller, to their room: a title beside a picture runs over two lines, so it has a height too.)
  const picture = async () => said.picture ? card.insertBefore(Object.assign(new Image(), { src: said.picture, alt: "" }), card.firstChild).decode() : said.row
    ? (await import("./pencils/draw.js")).draw(card.insertBefore(document.createElement("canvas"), card.firstChild), said.row)
    : Object.assign(new Image(), { src: /** @type {string} */ (/"(.+)"/.exec(getComputedStyle(card).getPropertyValue("--poster"))?.[1]) }).decode();
  await Promise.all([document.fonts.ready, picture()]);
  for (const [words, room] of /** @type {[HTMLElement, () => number][]} */ ([[figure, () => Math.min(figure.clientWidth / figure.scrollWidth, said.picture ? figure.clientHeight / figure.scrollHeight : 1)], ...[...lead, ...line].map((p) => [p, () => p.clientHeight / p.scrollHeight])]))
    for (let size = parseFloat(getComputedStyle(words).fontSize); room() < 1; ) words.style.fontSize = `${--size}px`;
}
