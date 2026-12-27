// @ts-check
// A page's share card made from its picture on Home: the picture, its name in Home's lettering, one figure and a line that says
// what it is. The same files and the same figures as Home's (posters/, titles/, lines.js); how each lies is share.css. Loaded only
// where a card is made (data-card, docs/share-cards.md): a visitor's page never asks for it.
import { json } from "/assets/read.js";
import { figures } from "./lines.js";
import look from "./share.css" with { type: "css" };

/**
 * What a card says: its figure, the line under it, and, where the day decides the picture, its poster.
 * @typedef {{ figure: string, line: string, poster?: string }} Said
 * @type {Record<string, () => Promise<Said | null | undefined>>}
 */
const CARDS = {
  // (A day still open can stand under the line: Home's other picture, the ball in the water, is that day's.)
  never: async () => { const got = await figures("never"); return got && { figure: got[0], line: `${got[1] === "sunk" ? "under" : "above"} the line Bitcoin has never closed below`, poster: `${got[1]}-gap` }; },
  miners: async () => { const got = await figures("miners"); return got && { figure: got[1], line: `of the week’s new bitcoin came from ${got[0]}` }; },
  // (The newest post's figure as it is now, named as its chart names it, less how the chart lays its days out.)
  blog: async () => {
    const { format } = await import("/blog/format.js"), lead = document.querySelector(".lead"), { id = "", format: as = "" } = /** @type {HTMLElement} */ (lead?.querySelector(".since")).dataset;
    const { data } = await json(`/api/series/${id}/day1?start=-2`), line = lead?.querySelector("figcaption")?.textContent?.replace(/,? (?:by day|for each day|read at|since)\b.*/, "").replaceAll("'", "’") ?? "";
    return { figure: format(as)(data.findLast(Number.isFinite)), line };
  },
};

/** The card of `app` laid over its page, which waits for it before it says it's drawn. @param {string} app */
export async function share(app) {
  const [said, title] = await Promise.all([CARDS[app](), fetch(`/assets/home/titles/${app}.svg`).then((r) => r.text())]);
  if (!said) throw new Error(`${app}: no figure today for its card`);
  document.adoptedStyleSheets.push(look);
  const card = document.createElement("div"), part = (/** @type {string} */ tag, /** @type {string} */ words) => Object.assign(document.createElement(tag), { textContent: words });
  card.id = "share", card.className = app;
  card.style.setProperty("--poster", `url("/assets/home/posters/${said.poster ?? `${app}-broad`}.webp")`);
  card.innerHTML = title;
  // (Lettering, not words: its label is what a check of the card reads.)
  const name = /** @type {SVGElement} */ (card.firstElementChild);
  name.removeAttribute("aria-hidden"), name.setAttribute("aria-label", document.title.replace(/ · Bitview$/, ""));
  const figure = part("strong", said.figure), line = part("p", said.line);
  card.append(figure, line);
  document.body.append(card);
  // (A picture still coming isn't a page's to wait for; and the longest figures and lines are set smaller, to their room.)
  await Promise.all([document.fonts.ready, Object.assign(new Image(), { src: /** @type {string} */ (/"(.+)"/.exec(card.style.getPropertyValue("--poster"))?.[1]) }).decode()]);
  for (const [words, room] of /** @type {[HTMLElement, () => number][]} */ ([[figure, () => figure.clientWidth / figure.scrollWidth], [line, () => line.clientHeight / line.scrollHeight]]))
    for (let size = parseFloat(getComputedStyle(words).fontSize); room() < 1; ) words.style.fontSize = `${--size}px`;
}
