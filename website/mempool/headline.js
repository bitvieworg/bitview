// @ts-check
// The words at the top of the first screen, one function for each thing they can say.
import { drawable, figureSvg } from "./figures.js";
import { ordinary } from "./fees.js";
import { about, bitcoin, clock, fee } from "./words.js";

const $ = (/** @type {string} */ id) => /** @type {HTMLElement} */ (document.getElementById(id));
/** Says it, if it isn't said already. @param {HTMLElement} el @param {string} text */
export const write = (el, text) => { if (el.textContent !== text) el.textContent = text; };

const DONT = "don’t hand anything over until it has arrived.";
let large = "";
/** @param {string} lead @param {string} what in our own figures if they have all its signs @param {string | [string, string][]} sub words, or lines that begin bold */
function tell(lead, what, sub) {
  write($("lead"), lead || "\u00a0"); // (an empty line keeps its height)
  if (large !== what) {
    large = what;
    const own = drawable(what), el = $("large");
    el.className = own ? "" : "words";
    if (own) {
      el.innerHTML = figureSvg(what);
      measurePrice();
    } else el.textContent = what;
  }
  if (typeof sub === "string") return write($("sub"), sub);
  if ($("sub").textContent === sub.flat().join("")) return;
  $("sub").replaceChildren(...sub.map(([who, then]) => {
    const line = document.createElement("span"), bold = document.createElement("b");
    bold.textContent = who;
    line.append(bold, then);
    return line;
  }));
}

/** How wide the price is: on a wide screen the buttons stand beside it. Another screen size makes it another. */
export function measurePrice() {
  const [figures] = $("large").children;
  if (figures) document.documentElement.style.setProperty("--price", `${figures.getBoundingClientRect().width}px`);
}
/** What it costs now, or did when the server last answered. @param {number} rate @param {number} seconds @param {boolean} quiet hardly anybody waits @param {number | null} since in ms, when it's silent */
export const tellPrice = (rate, seconds, quiet, since) => tell(since ? `No answer since ${clock(since)}:` : "", fee(rate * ordinary()), `to send any amount of bitcoin, in ${about(seconds)}.${quiet ? " Hardly anybody is waiting." : ""}`);
export const priceSaid = () => `${large}, ${$("sub").textContent}`;

export const tellSilent = () => tell("This server doesn’t answer right now.", "One moment", "The page keeps asking.");

export const tellBlock = () => tell("", "There goes a block", "Everything at the front went in together.");
/** What became of yours. @param {boolean} goes @param {string} price a price tried; "" for a payment already sent @param {boolean} replaced that payment is the one that took its place */
export function tellOutcome(goes, price, replaced) {
  const lead = price && `With a fee of ${price}`;
  if (goes) tell(lead, price ? "You’d be in" : "It’s in", price ? "Yours would have gone with this block. The next comes in about ten minutes." : `${replaced ? "The new one" : "It"} has arrived.`);
  else tell(lead, price ? "You’d wait" : "Not yet", "but you moved up. The next block comes in about ten minutes.");
}

/** @param {string} lead @param {string} what @param {string} sent @param {string} paid */
const tellBoth = (lead, what, sent, paid) => tell(lead, what, [["If you sent it, ", sent], ["If you’re being paid, ", paid]]);
/** The time so many seconds from now, to the next five minutes, and whether that's tomorrow: no time is given farther ahead. @param {number} seconds */
function by(seconds) {
  const ms = Math.ceil((Date.now() + seconds * 1000) / 300_000) * 300_000;
  return { time: clock(ms), tomorrow: new Date(ms).getDate() !== new Date().getDate() };
}
/** @param {number} seconds */
const before = (seconds) => { const { time, tomorrow } = by(seconds); return `the new one should arrive before ${time}${tomorrow ? " tomorrow" : ""}.`; };
/** A payment already sent, by what the server says of it. */
export const tellPayment = {
  looking: () => tell("Looking for it.", "…", ""),
  /** @param {boolean} replaced it took the place of the one asked for */
  arrived: (replaced) =>
    tellBoth(replaced ? "The new one has arrived." : "It has arrived at its address.", "It’s in", "there is nothing left to do.", `${replaced ? "it may not be for you: " : ""}make sure your own wallet shows it, with the right amount.`),
  gone: () => tellBoth("This server no longer has it.", "Gone", "raise its fee in your wallet. Don’t send a second one.", "don’t hand anything over. It may never arrive."),
  unknown: () => tellBoth("This server hasn’t seen it, and keeps looking.", "Not found", "it may not have left your wallet yet.", "don’t hand anything over."),
  /** The newest payment to an address was already there when one asked, so it may be any: it says when it arrived and how much it was. @param {{ time: number, sats: number }} last `time` in seconds */
  last({ time, sats }) {
    const day = new Date(time * 1000), now = new Date(), today = day.toDateString() === now.toDateString(), year = day.getFullYear();
    tell(`The last payment to this address arrived ${today ? "today at" : year === now.getFullYear() ? "on" : `in ${year}, on`}`, today ? clock(time * 1000) : day.toLocaleDateString("en-GB", { day: "numeric", month: "short" }), [
      [`If you sent these ${bitcoin(sats)}, `, "there is nothing left to do."],
      ["If you’re being paid, ", "this may be an older one. Don’t hand anything over unless the day and the amount are right. The page keeps looking."],
    ]);
  },
  /** @param {number | null} since in ms, once it's long */
  silent: (since) => tellBoth(since ? `This server hasn’t answered since ${clock(since)}.` : "This server doesn’t answer right now.", "One moment", "this changes nothing for your payment.", DONT),
  /** Another took its place and waits: with a higher fee, or back to the sender. Which of the two can't be told apart, so no time is promised to who is being paid.
   * @param {number | null} seconds null when it takes long */
  replaced: (seconds) =>
    tellBoth("The sender raised the fee or cancelled it.", "Replaced", seconds === null ? "the new one is on its way, but its fee is low." : before(seconds), "don’t hand anything over until the new one has arrived in your wallet. It may not be for you."),
  /** @param {number} seconds */
  soon(seconds) {
    const { time, tomorrow } = by(seconds);
    tellBoth(`This payment should arrive ${tomorrow ? "tomorrow, " : ""}before`, time, "there is nothing to do. Don’t send it again.", DONT);
  },
  /** @param {boolean} next it stands in the first group @param {boolean} today half of those like it arrive within a day */
  late: (next, today) =>
    tellBoth(next ? "It goes next, unless people come who pay more." : "It’s on its way, but its fee is low.", today ? "Maybe today" : "Not today", "you can raise its fee. Don’t send it again.", today ? DONT : "don’t hand anything over. It may never arrive."),
};
