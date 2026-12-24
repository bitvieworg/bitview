// @ts-check
// What only many days show: a year after each year's worst day.
import { yearOf } from "/gain-loss/data.js";
import { terraces } from "/gain-loss/marks.js";
/** @typedef {import("/gain-loss/data.js").Day} Day @typedef {import("/gain-loss/day.js").Place} Place */

/** What $100 of bitcoin bought on each year's worst day had gained or lost a year later. @param {Day[]} days those that are over @param {Place} place @param {number} width */
export function drawAfter(days, { said, picture, rest }, width) {
  const all = [...Map.groupBy(days, yearOf).values()].flatMap((some) => {
    const day = some.reduce((a, b) => (b.loss > a.loss ? b : a)), then = days[days.indexOf(day) + 365];
    return then ? [{ day, times: then.price / day.price }] : [];
  });
  const higher = all.filter((a) => a.times > 1).length, year = days.slice(0, -365), /** As many times out of as many, so that the two compare at a glance. */ any = Math.round((year.filter((d, i) => days[i + 365].price > d.price).length / year.length) * all.length), off = higher - any;
  said.innerHTML = `Say you bought $100 of bitcoin on each year’s worst day, the one that lost most. A year later it was worth more <b>${higher} times in ${all.length}</b>.`;
  rest.textContent = `Bought on any day at all, it was about ${any} times in ${all.length}. The worst days did ${off ? `${Math.abs(off) < 3 ? "a little " : ""}${off < 0 ? "worse" : "better"} than` : "as well as"} the others. That is what happened, not what comes next.`;
  picture.innerHTML = terraces(all.map(({ day, times }) => ({ amounts: { gain: Math.max(0, times - 1), loss: Math.max(0, 1 - times), worth: 1 }, name: String(yearOf(day)), more: `<b class="${times > 1 ? "gain" : "loss"}">\x24${Math.round(times * 100).toLocaleString("en-US")}</b>` })), { width, cols: [4, 8, 16], least: 70, high: 120 }).html;
}
