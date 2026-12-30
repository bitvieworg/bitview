// The big place on top of Home, as home.mjs writes it into index.html: which apps stand in it, in their order, and its HTML. home-day.js turns it to the day's app as the page is read; hero.js moves it.
import { MINUTES, POSTERS } from "./home-rows.mjs";

/** An app's place: `sky` the colour its picture begins with and `foot` the one it ends in, by day and by night where it has a picture for each;
 * `glow` its light on the page under it; `film` how many seconds its film runs; `shapes` which of its posters stand on which screen (`posters/NAME-SHAPE.webp`, or `.svg`), where it isn't as the others' (`SHAPES`). */
/** @typedef {import("./home-pictures.mjs").Posters} Posters */
/** @typedef {{ sky?: string[], foot: string[], glow: string[], film?: number, shapes?: [media: string, shape: string, sharp?: string][] }} Place */
const WIDE = "(min-aspect-ratio: 1.2)", SHARP = "(min-width: 600px) and (min-resolution: 2dppx)";
/** Upright or wide, and twice as sharp on a large upright screen with the points for it (a tablet, a phone unfolded). @type {[media: string, shape: string, sharp?: string][]} */
const SHAPES = [[WIDE, "wide"], [SHARP, "tall", "-sharp"], ["", "tall"]];
/** (Where there is no sharper one.) @type {[media: string, shape: string][]} */
const PLAIN = [[WIDE, "wide"], ["", "tall"]];
/** The round: each day opens Home with one of them, the next day with the one before it (home-day.js), so only neighbours here can meet, the last and the first too. By day and by night none has one alike beside it: the four with orange in them (Tide, Size, Hourglass, Soon) and the four that are black at night (Satoshi, Distribution, Lost, Soon) stand in turn, and Soon, which is both, between Oops? and Settled, clear by day too of the pale ones (Distribution, Satoshi). None of the ten that stand right under it (home-top.json);
 * nor one with a single pale picture, which would stand bright on a dark phone; nor Globe nor Gain and loss, whose pictures go by the day's figure; nor Never, which is there for fun. @type {Record<string, Place>} */
export const PLACES = {
  distribution: { foot: ["#ffffff", "#0c0c14"], glow: ["#c9c9d2", "#2b2b34"], shapes: PLAIN },
  hourglass: { sky: ["#5b92a8", "#34492f"], foot: ["#c4a987", "#503114"], glow: ["#c6c6be", "#544327"] },
  lost: { foot: ["#e6dfd0", "#0c0a09"], glow: ["#cfc4ae", "#3a332c"] },
  oops: { foot: ["#9dbbb0", "#12241f"], glow: ["#9dbbb0", "#1f4a3e"] },
  // (By day in the gold of its light: on its page's pale ground its card was the last thing seen in its row. Its pictures are drawn on these, home.mjs.)
  soon: { foot: ["#fdd77b", "#0d0e12"], glow: ["#fdd77b", "#6b3d17"] },
  settled: { foot: ["#f0c4bc", "#3e1a32"], glow: ["#e2ada2", "#48333f"], shapes: PLAIN },
  tide: { sky: ["#6fb7be", "#1f4656"], foot: ["#d8d5cc", "#3b424a"], glow: ["#bdc7c4", "#344047"], shapes: PLAIN },
  satoshi: { foot: ["#f3f4f6", "#07080a"], glow: ["#d8d3c8", "#4a4034"], film: 8 },
  size: { sky: ["#8edf91", "#012a1b"], foot: ["#9feb9b", "#01270e"], glow: ["#d6dca8", "#4a3a1c"], shapes: [[WIDE, "wide"], ["", "whole-tall"]] },
};
export const BIG = Object.keys(PLACES);
const grounds = (/** @type {string} */ app, where = "foot") => /** @type {string[]} */ (/** @type {any} */ (PLACES[app])[where] ?? PLACES[app].foot);
const dark = (/** @type {string} */ hex) => [1, 3, 5].reduce((sum, i, k) => sum + parseInt(hex.slice(i, i + 2), 16) * [0.21, 0.72, 0.07][k], 0) < 128;
/** It has a picture for day and one for night. */
export const both = (/** @type {string} */ app) => grounds(app).length > 1;
/** Its foot is dark by day too: the words on it are white. */
const own = (/** @type {string} */ app) => (dark(grounds(app)[0]) ? " own" : "");

/** An app's big picture, in every shape and light, for the browser to take the screen's. `first`: the light one the page opens with (`posters/NAME-first-SHAPE.webp`: whole and framed as the picture itself, 7 to 22 KB, at quality 30 or, Tide's pebbles, 18; never an AVIF, which an iPhone in Lockdown Mode doesn't show). A drawing is as light as one, so it is its own. @param {Posters} posters @param {string} app */
function still(posters, app, first = false) {
  const looks = !both(app) ? [["", ""]] : [["(prefers-color-scheme: dark)", "-dark"], ["", "-light"]];
  const file = (/** @type {string} */ its) => { const whole = posters.file(app + its); return first && !whole.endsWith(".svg") ? posters.file(`${app}-first${its}`) : whole; };
  const all = (PLACES[app].shapes ?? SHAPES).filter(([, , sharp]) => !first || !sharp).flatMap(([room, shape, sharp = ""]) => looks.map(([light, look]) => ({ media: [room, light].filter(Boolean).join(" and "), src: `/assets/home/${file(`-${shape}${look}${sharp}`)}` }))), last = all.pop();
  return `<picture${first ? ` data-app="${app}"` : ""}>${all.map(({ media, src }) => `<source media="${media}" srcset="${src}">`).join("")}<img src="${last?.src}" alt="" draggable="false"${first ? ' fetchpriority="high"' : ""}></picture>`;
}

export const logo = (tag = "span") => `<${tag} class="brand"${tag === "a" ? ' href="/" aria-label="Bitview"' : ""}><img src="/assets/logo/logo.svg" alt="">Bitview</${tag}><p>See Bitcoin for yourself</p>`;
const OPENS = '<span class="opens"><svg viewBox="0 0 10 18" aria-hidden="true"><path d="M1.5 1.5 8.5 9l-7 7.5"/></svg></span>';
/** (Each has the logo on it, black or white, whichever its sky asks for: all in one place, so a swipe turns its ink with the picture under it. Its picture waits in a template, where a browser asks for none, for hero.js, each a turn ahead. Without scripts the first opens.) */
const scene = (/** @type {Posters} */ posters, /** @type {string} */ app, /** @type {number} */ i) => `<div class="scene${own(app)}" data-app="${app}"${PLACES[app].film ? ` data-film="${PLACES[app].film}"` : ""} style="--i: ${i}; --glow: light-dark(${PLACES[app].glow}); ${["day", "night"].map((when, k) => { const top = grounds(app, "sky").at(k) ?? grounds(app, "sky")[0]; return `--${when}: ${grounds(app).at(k) ?? grounds(app)[0]}; --${when}-sky: ${top}; --${when}-on: ${dark(top) ? "#fff" : "#0c0d10"}`; }).join("; ")}"><div class="pic"><template>${still(posters, app)}</template>${i ? "" : `<noscript>${still(posters, app, true)}</noscript>`}${app === "soon" ? MINUTES : ""}</div><div class="top">${logo()}</div></div>`;
/** What stands in the head: the light pictures, and which of them opens Home; without scripts the first. @param {Posters} posters @param {string} day home-day.js */
export const chosen = (posters, day) => `<template id="first">${BIG.map((app) => still(posters, app, true)).join("")}</template>\n    <script>\n${day}</script>\n    <noscript><style>.shows { display: flex !important; } .stage > :first-child { display: block !important; opacity: 1; }</style></noscript>`;
/** A figure stands large beside its words, two lines of them on a phone; with none before the words, or more words than that, it's a sentence. */
const told = (/** @type {string} */ said) => (/^<b>.*<\/b>.{0,40}$/.test(said) ? "" : " told");
/** A drawn name's shape, and how far up it the middle of its small letters is: a third of what stands on their foot, which is close in every face here. */
const measured = (/** @type {{ ratio: number, under: number }} */ { ratio, under }) => { const foot = under * ratio; return `--shape:${ratio.toFixed(2)};--mid:${(foot + (1 - foot) / 3).toFixed(3)}`; };
/** @param {Posters} posters @param {Record<string, { name: string, title: string, its: { ratio: number, under: number }, said: string }>} its each app's name, that as a drawing with its proportions, and its sentence */
export const big = (posters, its) => `<div class="big"><div class="top" aria-hidden="true">${logo()}</div><div class="stage" style="--last: ${BIG.length - 1}" aria-hidden="true">${BIG.map((app, i) => scene(posters, app, i)).join("")}</div><script>begin(document.querySelector(".stage"));</script><section class="shows" style="display: none" aria-label="Apps">${BIG.map((app) => `<article class="show${own(app)}" data-app="${app}"><a class="lead" style="${measured(its[app].its)}" href="/${app}/"${POSTERS[app].lies ? ` data-lies="${app}"` : ""} data-opens="${app}"><h2 aria-label="${its[app].name}">${its[app].title}</h2>${OPENS}<p class="value${told(its[app].said)}" data-line="${app}">${its[app].said}</p></a></article>`).join("")}</section></div>
<div class="under"><p class="strip" aria-hidden="true">${BIG.map((_, i) => `<i${i ? "" : ' class="front"'}><b></b></i>`).join("")}</p><button class="runs" aria-label="Pause"><svg viewBox="0 0 18 18" aria-hidden="true"><path class="pause" d="M5.5 2.5v13M12.5 2.5v13"/><path class="play" d="M4.5 2.2 15.5 9 4.5 15.8Z"/></svg></button></div>
<script>speak(document.querySelector(".shows"), document.querySelector(".under"));</script>`;
