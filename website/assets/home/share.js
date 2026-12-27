// @ts-check
// A page's share card made from its picture on Home: the picture, its name in Home's lettering, one figure and a line that says
// what it is. The same files and the same figures as Home's (posters/, titles/, lines.js); how each lies is share.css. Loaded only
// where a card is made (data-card, docs/share-cards.md): a visitor's page never asks for it.
import { json } from "/assets/read.js";
import { figures } from "./lines.js";
import look from "./share.css" with { type: "css" };

/**
 * What a card says: its figure, the line under it, which goes on from it as one sentence, and, where they have one, words over it that go on from its name (`lead`); `sunk`: the day asks for its other picture.
 * @typedef {{ figure: string, line: string, lead?: string, sunk?: boolean }} Said
 * What a post says on it (scripts/blog.mjs, from its file): its figure as written, its line, and, for a figure of the post's own day, the series it is read from again.
 * @typedef {{ figure: string, line: string, id?: string, format?: string }} Post
 * @type {Record<string, (post?: Post) => Promise<Said | null | undefined>>}
 */
const CARDS = {
  // (A day still open can stand under the line: Home's other picture, the ball in the water, is that day's.)
  // (Its name begins a sentence whatever stands under it: over the figure alone, readers read "never 14.1% above".)
  never: async () => { const got = await figures("never"); return got && { lead: `has a day ended below Bitcoin’s ${got[2]}-\u2060week average price.`, figure: got[0], line: got[1] === "sunk" ? "below it so far today" : "above it today", sunk: got[1] === "sunk" }; },
  miners: async () => { const got = await figures("miners"); return got && { figure: got[1], line: `of the week’s new bitcoin came from ${got[0]}` }; },
  exposed: async () => { const got = await figures("exposed"); return got && { figure: got[0], line: "of all bitcoin could be stolen by a future quantum computer" }; },
  // (Only one line came as close: the ranking goes by each one's worst miss.)
  bottoms: async () => { const got = await figures("bottoms"); return got && { lead: `1 of ${got[2]} signals came within`, figure: got[0], line: `of the lowest price in each of Bitcoin’s last ${got[1]} crashes` }; },
  // (What has been, between two years: a growth a year alone reads as a promise.)
  growth: async () => { const got = await figures("growth"), year = new Date().getUTCFullYear(); return got && { lead: `Bitcoin’s lows ${got[0].startsWith("-") ? "fell" : "rose"}`, figure: got[0].replace("-", ""), line: `a year from ${year - 4} to ${year}` }; },
  midlines: async () => { const got = await figures("midlines"); if (!got) return null; const [far, side = "off"] = got[0] === "right on" ? ["0.0%"] : got[0].split(" "); return { lead: "Bitcoin is", figure: far, line: `${side} ${got[1] === "the middle price paid" ? "the middle price people paid for it" : "the price it has stayed closest to"}` }; },
  pendulum: async () => { const got = await figures("pendulum"); return got && { figure: `${got[0]}/100`, line: "is the mood of Bitcoin’s market: 0\u00a0for\u00a0fear, 100\u00a0for\u00a0hope" }; },
  // (With what went in, so that it says no more than what happened.)
  stack: async () => { const got = await figures("stack"); return got && { lead: "$100 of bitcoin a week for four years is now worth", figure: got[0], line: `${got[1]} went in` }; },
  // (Counted in its own list of charts, which it makes from what the server has.)
  studio: async () => ({ figure: (await (await import("/studio/app.js")).loadPresets()).length.toLocaleString("en-US"), line: "Bitcoin charts\nready to open, or make your own" }),
  // (The newest post's. Its sentence's first word is its figure, whatever unit follows: "1.07M", "BTC hasn’t moved since 2009".)
  blog: async (post) => {
    const { figure, line, id, format: as = "" } = /** @type {Post} */ (post);
    const now = id && (await import("/blog/format.js")).format(as)((await json(`/api/series/${id}/day1?start=-2`)).data.findLast(Number.isFinite));
    const [, first, rest] = /** @type {RegExpExecArray} */ (/^(\S+) (.+)$/.exec(`${now || figure} ${line}`));
    return { figure: first, line: rest };
  },
};

/** The card of `app` laid over its page, which waits for it before it says it's drawn. @param {string} app @param {Post} [post] */
export async function share(app, post) {
  const [said, title] = await Promise.all([CARDS[app](post), fetch(`/assets/home/titles/${app}.svg`).then((r) => r.text())]);
  if (!said) throw new Error(`${app}: no figure today for its card`);
  document.adoptedStyleSheets.push(look);
  const card = document.createElement("div"), part = (/** @type {string} */ tag, /** @type {string} */ words) => Object.assign(document.createElement(tag), { textContent: words });
  card.id = "share-card", card.className = app, card.classList.toggle("sunk", !!said.sunk);
  card.innerHTML = title;
  // (Lettering, not words: its label is what a check of the card reads.)
  const name = /** @type {SVGElement} */ (card.firstElementChild);
  name.removeAttribute("aria-hidden"), name.setAttribute("aria-label", document.title.replace(/ · Bitview$/, ""));
  const figure = part("strong", said.figure), line = part("p", said.line), lead = said.lead ? [Object.assign(part("p", said.lead), { className: "lead" })] : [];
  card.append(...lead, figure, line);
  document.body.append(card);
  // (A picture still coming isn't a page's to wait for; and the longest figures and lines are set smaller, to their room.)
  await Promise.all([document.fonts.ready, Object.assign(new Image(), { src: /** @type {string} */ (/"(.+)"/.exec(getComputedStyle(card).getPropertyValue("--poster"))?.[1]) }).decode()]);
  for (const [words, room] of /** @type {[HTMLElement, () => number][]} */ ([[figure, () => figure.clientWidth / figure.scrollWidth], ...[...lead, line].map((p) => [p, () => p.clientHeight / p.scrollHeight])]))
    for (let size = parseFloat(getComputedStyle(words).fontSize); room() < 1; ) words.style.fontSize = `${--size}px`;
}
