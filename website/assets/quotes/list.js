// Bitview in others' words, each with its day and a link to where it stands: the one list the sponsors page's quotes
// are written from, by scripts/home.mjs.
//
// `text` is theirs, letter by letter, read at `url`. Only two things in it may be ours: "…" where something was left
// out, never so that it says more than they did, and "[…]", a word that explains one of theirs. A no-break space holds a
// number and its unit together.

/**
 * @typedef {object} Quote
 * @property {string} who a person's name, with who they write for when that is known better, or the company
 * @property {string} what who that is, in a few words, as their own page says it, and what ties them to Bitview when something does
 * @property {string} where "on X", "in its weekly report": read out with the link, not shown
 * @property {string} at the day it was published, YYYY-MM-DD: a sentence is true on its day, so the date always shows
 * @property {string} url
 * @property {string} text
 */

/** In the order shown. @type {Quote[]} */
export const QUOTES = [
  { who: "Jameson Lopp", what: "co-founder of Casa", where: "on X", at: "2026-05-18", url: "https://x.com/lopp/status/2056409360390041814",
    text: "…an excellent Bitcoin metrics site with over 22,000 charts. Even better, it's all open source so you can run your own version locally." },
  { who: "James Check, Checkonchain", what: "Bitcoin analyst, has donated to Bitview", where: "on X", at: "2026-03-23", url: "https://x.com/_Checkmatey_/status/2036212180144783867",
    text: "If you're a student of Bitcoin data, Bitcoin Research Kit [now Bitview] is an invaluable resource. Checkonchain has been extracting all our onchain data using a self-hosted instance since late last year, and it has changed everything for us." },
  { who: "Bitwise", what: "crypto asset manager", where: "in its weekly report", at: "2026-12-21", url: "https://bitwiseinvestments.eu/blog/regular-updates/Bitwise_Crypto_Market_Compass_2026_52/",
    text: "The migration of coins away from legacy addresses that are more at risk from quantum computers is well underway. According to Bitview, the amount of potentially exposed BTC has fallen from around 7.3\u00a0mn\u00a0BTC on 3\u00a0December to around 5.6\u00a0mn\u00a0BTC." },
];
