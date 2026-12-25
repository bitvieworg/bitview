// @ts-check
// Everything the page says of a day: its amounts, each section's headline and the lines under it, and what a pressed piece is.
import { dated, monthYear } from "/modules/bitview-charts/dates.js";
import { START, DAY, MOST } from "./data.js";
import { percent, shares } from "./shares.js";
/** @typedef {import("./data.js").Measure} Measure @typedef {import("./data.js").Edges} Edges @typedef {import("./data.js").High} High @typedef {import("./cuts.js").Cut} Cut */

const count = (/** @type {number} */ v) => Math.round(v).toLocaleString("en-US");
/** ["14.3", "million"], ["$996", "billion"] @param {number} v @param {Measure} m @returns {[string, string]} */
export function amount(v, m) {
  const sign = m === "bitcoin" ? "" : "$", [by, unit] = v >= 1e12 ? [1e12, "trillion"] : v >= 1e9 ? [1e9, "billion"] : v >= 1e6 ? [1e6, "million"] : [1, ""], n = v / by;
  return [sign + (by === 1 ? count(n) : n.toFixed(by === 1e12 ? 2 : m === "bitcoin" || n < 10 ? 1 : 0)), unit];
}
export const long = (/** @type {number} */ v, /** @type {Measure} */ m) => amount(v, m).join(" ").trim();
export const mark = (/** @type {number} */ v, /** @type {Measure} */ m) => m === "bitcoin" ? `${v / 1e6}M` : v >= 1e12 ? `$${v / 1e12} trillion` : v >= 1e9 ? `$${v / 1e9} billion` : `$${v / 1e6} million`;
/** A price, to the cent while it is small. */
export const dollars = (/** @type {number} */ v) => v < 10 ? `$${v.toFixed(2)}` : `$${count(v)}`;
/** A price in three figures: it stands for a whole piece of the stack. */
const about = (/** @type {number} */ v) => v < 1 ? `${Math.round(v * 100)}¢` : `$${count(Number(v.toPrecision(3)))}`;
/** A small amount in the day's money. */
const worth = (/** @type {number} */ v) => v >= 1 ? dollars(v) : v < .015 ? "a cent" : `${Math.round(v * 100)} cents`;

/** The new bitcoin of every four years so far, by the rule every computer in Bitcoin checks: 50 a block, half as much after every 210,000 blocks. @param {number} made */
export function eras(made) { const out = []; for (let k = 0, size = 105e5; made > 1e-6 && k < 5; k++, size /= 2) { out.push(k === 4 ? made : Math.min(size, made)); made -= size; } return out; }

/** Each piece of a day, from the floor up: how much, its share as it is written, and its height, from 0 to 1. A picture of its own has its own pieces.
 * @param {Cut} cut @param {Edges} edges @returns {{ value: number, n?: number, share: string, high: number, name?: string, part?: { value: number, n: number, share: string } }[]} */
export function parts(cut, edges) {
  const row = edges[cut.table] ?? cut.bands.map(() => 0), whole = row[row.length - 1];
  if (cut.form === "rows") { // (Each row is a piece of all; `part` is what is colored of it.)
    const k = cut.parts.length, all = cut.parts.map((_, j) => row[k + j] - (j ? row[k + j - 1] : 0)).map((v) => v < whole * 1e-9 ? 0 : v), n = shares(all, whole);
    return all.map((value, j) => { const own = Math.min(value, row[j] ?? 0), part = { value: own, n: Math.round(value ? own / value * 100 : 0), share: percent(own, value) }; return { value, share: percent(value, whole, n[j]), high: whole ? row[k + j] / whole : 0, part }; });
  }
  if (cut.form === "costs") return cut.parts.map(({ end }, j) => { const from = j ? cut.parts[j - 1].end : 0, low = about(row[Math.round(from * 20)]), high = about(row[Math.round(end * 20)]), share = percent(end - from, 1); return { value: edges.all[0] * (end - from), share, high: end, name: !j ? `Under ${high}` : end === 1 ? `Over ${low}` : low === high ? low : `${low}–${low[0] === "$" ? high.slice(1) : high}` }; });
  const values = cut.form === "halves" ? [...eras(row[0]), whole - row[0]] : cut.parts.map((p, j) => Math.max(0, row[p.end] - (j ? row[cut.parts[j - 1].end] : 0))).map((v) => v < whole * 1e-9 ? 0 : v), n = shares(values, whole); let to = 0;
  return values.map((value, j) => ({ value, n: n[j], share: percent(value, whole, n[j]), high: whole ? (to += value) / whole : 0, ...(cut.form === "halves" ? { name: (j === values.length - 1 ? cut.parts[cut.parts.length - 1] : cut.parts[j]).name } : {}) }));
}
/** What a cut's headline speaks of: its lowest pieces together, or the one named, and their true share. (On the slab the pieces are rounded to add up to a hundred, so there it can be a percent off.) @param {Cut} cut @param {Edges} edges @param {number} [piece] */
function finding(cut, edges, piece) {
  const all = parts(cut, edges), value = (piece === undefined ? all.slice(0, cut.lowest ?? 1) : all.slice(piece).slice(0, 1)).reduce((sum, p) => sum + p.value, 0);
  return { value, share: percent(value, edges[cut.table].at(-1) ?? 0) };
}

/** @typedef {{ cut: Cut, m: Measure, relative: boolean, now: boolean, day: number, edges: Edges, price: number, records: { long: High, loss: High } | null, stands: string, stays: boolean }} Told `stands`: what the section says before any figure is there, true on every day of bitcoin */
/** The headline's share in words. @param {Told} t */
const found = (t) => finding(t.cut, t.edges).share.replace("<", "under ").replace(">", "over ");
const capital = (/** @type {string} */ s) => s[0].toUpperCase() + s.slice(1);
/** How the page counts, said once where it isn't plain bitcoin. @param {Told} t */
const at = ({ now, price }) => `${now ? "today’s" : "that day’s"} ${dollars(price)}`;
const counts = (/** @type {Told} */ t) => t.m === "bitcoin" ? "" : t.m === "cost" ? "Every coin at its price when it last moved. " : `Every coin at ${at(t)}. `;
const full = (/** @type {Told} */ t) => `Every day is shown as shares of 100%${t.m === "bitcoin" ? "" : t.m === "cost" ? ", every coin at its price when it last moved" : ", every coin at that day’s price"}.`;
/** "71% of bitcoin", "$717 billion", "By cost, 67%" @param {Told} t */
const part = (t) => { const { value } = finding(t.cut, t.edges), share = found(t); return t.m === "bitcoin" ? `${share} of bitcoin` : t.relative ? `By ${t.m}, ${share.replace("under ", "<")}` : long(value, t.m); };
const most = (/** @type {Told} */ t, /** @type {High | undefined} */ high) => high && t.m === "bitcoin" ? ` The most ever was <a href="/distribution/${t.cut.id}/?day=${new Date(START + high.day * DAY).toISOString().slice(0, 10)}" data-day="${high.day}">${Math.round(high.share * 100)}%, in ${monthYear(START + high.day * DAY, true)}</a>.` : "";
/** The lines under a headline: what a day's shares are, or how the page counts and a short word on what is meant, or what the section always says. @param {Told} t @param {string} [short] */
const tell = (t, short) => { const says = t.stands.replaceAll("today’s price", at(t)); return t.relative && !t.cut.form && !t.cut.shares ? full(t) : counts(t) ? `${counts(t)}${short ?? says}` : `${says}${t.stays ? " Shown in bitcoin." : ""}`; };
const NONE = ["Bitcoin had no price yet.", "The first prices we have are from the summer of 2010."];

/** Each section's headline and the lines under it. @type {Record<string, (t: Told) => string[]>} */
const SAYS = {
  all: (t) => { const v = t.edges.all[0];
    return t.m === "bitcoin" ? [`There ${t.now ? "are" : "were"} ${count(v)} bitcoin.`, `That’s ${(v / MOST * 100).toFixed(v / MOST > .99 ? 1 : 0)}% of all there will ever be. ${t.stands}`]
      : t.m === "cost" ? [`All coins cost ${long(v, t.m)}.`, `${counts(t)}${t.stands}`] : [`Bitcoin ${t.now ? "is" : "was"} worth ${long(v, t.m)}.`, `${counts(t)}${t.stands}`]; },
  term: (t) => [`${part(t)} ${t.now ? "is" : "was"} long term.`, `${t.relative ? full(t) : counts(t) ? `${counts(t)}Long term: not moved for 150 days or more.` : t.stands}${most(t, t.records?.long)}`],
  profit: (t) => t.price ? [`${part(t)} ${t.now ? "is" : "was"} at a loss.`, `${t.relative ? full(t) : t.m === "cost" ? `${counts(t)}At a loss: above ${at(t)}.` : t.stands.replace("today’s price", at(t))}${most(t, t.records?.loss)}`] : ["No gains and no losses yet.", `${NONE[0]} The first ones we have are from the summer of 2010.`],
  size: (t) => [`Big addresses ${t.now ? "hold" : "held"} ${found(t)}.`, t.relative ? full(t) : counts(t) ? `${counts(t)}Big: over 1,000 bitcoin each, the two darkest layers.` : t.stands],
  age: (t) => { const { value, share } = finding(t.cut, t.edges); return value ? [t.m === "bitcoin" ? `${share} ${t.now ? "hasn’t" : "hadn’t"} moved in 10 years.` : t.relative ? `10+ years old: ${share} by ${t.m}.` : `${part(t)} ${t.now ? "is" : "was"} 10+ years old.`, t.relative ? full(t) : counts(t) ? `${counts(t)}10+ years old: not moved for at least 10 years.` : t.stands] : ["Nothing was 10 years old yet.", t.relative ? full(t) : `${counts(t)}The first bitcoin turned 10 in January 2019.`]; },
  few: (t) => { const [small, , , , rich] = parts(t.cut, t.edges), all = t.edges.few[4], n = tiles(t.edges.few); return !all ? ["No addresses yet.", "The first bitcoin was paid straight to a key, without one."] : n < 2 ? ["Nearly all had a full bitcoin.", `${count(all)} addresses held any, and ${rich.share} of them 1 bitcoin or more.`]
    : [`1 address in ${n} ${t.now ? "has" : "had"} a bitcoin.`, `Each tile is one address in ${n}. ${small.share} of all ${long(all, "bitcoin")} ${t.now ? "hold" : "held"} less than 0.001 bitcoin${t.price ? `, ${t.now ? "" : "then "}${worth(t.price / 1000)}` : ""}. One person can have many.`]; },
  satoshi: (t) => [`Bitcoin’s maker likely ${t.now ? "has" : "had"} ${found(t)}.`, `Satoshi mined about ${(t.edges.satoshi[0] / (t.m === "worth" ? t.price || 1 : 1) / 1e6).toFixed(1)} million in the first year. Hardly any ever moved, and the share shrinks as more is made.${t.stays ? " Shown in bitcoin." : ""}`],
  come: (t) => { const left = t.edges.come[1] - t.edges.come[0], reward = 50 / 2 ** (eras(t.edges.come[0]).length - 1 || 0); return [`${count(left)} ${t.now ? "bitcoin are" : "were"} to come.`, `Each four years make half of what was left: 50 new bitcoin a block at first, ${t.now ? `${reward} now` : `${reward} by then`}. The last is due around 2140.`]; },
  losing: (t) => { const rows = parts(t.cut, t.edges), worst = rows.reduce((o, p, j) => (p.part?.value ?? 0) > (rows[o].part?.value ?? 0) ? j : o, 0); return !t.price ? ["No gains and no losses yet.", NONE[0]] : [`${t.cut.parts[worst].name}: ${rows[worst].part?.share} at a loss.`, `Each row is an age, as tall as its ${t.m === "bitcoin" ? "bitcoin" : t.m}. Red is the part of it that last moved above ${at(t)}.`]; },
  awake: (t) => [`${part(t).replace(" of bitcoin", "")} ${t.now ? "is" : "was"} ${t.relative && t.m !== "bitcoin" ? "" : "likely "}in use.`, t.relative ? `${full(t)} In use: an estimate.` : counts(t) ? `${counts(t)}In use: an estimate, from how often coins of each age move.` : t.stands],
  prices: (t) => { const ten = t.edges.prices[2]; return !t.price ? NONE : [ten < .005 ? "10% moved before any price." : `10% last moved under ${ten < 1 ? `${Math.ceil(ten * 100)}¢` : `$${count(Math.ceil(ten))}`}.`, t.stands.replace("today’s price", at(t))]; },
  stirs: (t) => [`Over 10 years: ${parts(t.cut, t.edges)[0].part?.share} in use.`, tell(t, "Each row is an age. The blue is likely in use.")],
  mobile: (t) => [`${found(t)} would move again.`, tell(t, "If each age goes on moving as so far. Each square is 1%.")],
  entry: (t) => { const { value, share } = finding(t.cut, t.edges, 1); return t.price ? [`${t.m === "bitcoin" || t.relative ? `${t.m === "bitcoin" ? "" : `By ${t.m}, `}${share}` : long(value, t.m)}${t.m === "bitcoin" ? " moved while" : t.relative ? " was" : " moved"} expensive.`, tell(t, "Expensive: above the average price paid until then.")] : NONE; },
  steps: (t) => { if (!t.price) return NONE; const top = finding(t.cut, t.edges, -1); return [top.value ? `${top.share} ${t.now ? "is" : "was"} up over 1,000%.` : "Nothing was up over 1,000%.", tell(t, "Each bar is a step of gain or loss, the line is the price.")]; },
  both: (t) => { if (!t.price) return NONE; const [a, b] = t.edges.both; return [b ? `Long term: ${percent(a, b)} at a loss.` : "Nothing was long term yet.", tell(t, "Left the long term, right the short. Red is at a loss.")]; },
  bedrock: (t) => { const { value } = finding(t.cut, t.edges); return value ? [`${part(t).replace(" of bitcoin", "")} ${t.m === "bitcoin" ? "last moved" : t.relative ? "was" : "moved"} in bedrock.`, tell(t, "Bedrock: a day with more bitcoin at a loss than on 95 of every 100 days before it.")] : ["Nothing had moved in bedrock.", tell(t, "Bedrock: a day with more bitcoin at a loss than on 95 of every 100 days before it.")]; },
  again: (t) => [`${found(t)} ${t.now ? "sits" : "sat"} at reused addresses.`, tell(t, "Reused: paid to more than once.")],
  keykind: (t) => { const p = parts(t.cut, t.edges), k = p[0].high ? 0 : 3, name = k ? "1…" : "bc1q"; return [`${name}: ${p[k].part?.share} ${t.now ? "shows" : "showed"} its key.`, `Of the bitcoin at addresses starting with ${name.replace("…", "")}, ${p[k].part?.share} ${t.now ? "shows" : "showed"} its public key. Each row is a kind, as tall as its bitcoin.${t.stays ? " Shown in bitcoin." : ""}`]; },
  keysize: (t) => { const share = parts(t.cut, t.edges)[0].part?.share; return [`Biggest: ${share} ${t.now ? "shows" : "showed"} its key.`, `Of the bitcoin at the biggest addresses, over 10,000 each, ${share} ${t.now ? "shows" : "showed"} its public key. Each row is a size.${t.stays ? " Shown in bitcoin." : ""}`]; },
  pools: (t) => [`${finding(t.cut, t.edges, -1).share} ${t.now ? "has" : "had"} no known maker.`, tell(t)],
  year: (t) => t.m === "cost" ? ["The coins of 2009 cost $0.", t.relative ? full(t) : `${counts(t)}A layer for each year: what last moved in it.`] : [found(t) === "100%" ? "All of it last moved in 2009." : t.m === "worth" ? `${part(t)} ${t.now ? "is" : "was"} from 2009.` : `${found(t)} ${t.now ? "hasn’t" : "hadn’t"} moved since 2009.`, t.relative ? full(t) : counts(t) ? `${counts(t)}A layer for each year: what last moved in it.` : t.stands],
  piece: (t) => { const n = t.edges.pieces, all = n[4]; return !n[0] ? ["No piece was tiny yet.", "Bitcoin lies in pieces. Like a banknote, each is spent whole, and what is left over comes back as a new one."] : [`${percent(n[0], all)} of pieces ${t.now ? "are" : "were"} tiny.`, `Bitcoin lies in pieces, each spent whole, like a banknote. The tiny ones hold under 0.00001 bitcoin${t.price ? `, ${t.now ? "" : "then "}${worth(t.price / 1e5)}` : ""}.`]; },
  kind: (t) => { const { value } = finding(t.cut, t.edges); return value ? [`bc1 addresses ${t.now ? "hold" : "held"} ${found(t)}.`, t.relative ? full(t) : counts(t) ? `${counts(t)}The newer kind, since August 2017.` : t.stands] : ["No bc1 addresses yet.", t.relative ? full(t) : `${counts(t)}The first one came in August 2017.`]; },
  key: (t) => [`${found(t)} ${t.now ? "shows" : "showed"} its public key.`, t.stays ? t.stands.replace(/^.*?\./, "Shown in bitcoin.") : t.stands],
};
/** One address in how many holds a bitcoin or more: one tile each. @param {number[]} row */
export const tiles = (row) => Math.max(1, Math.round(row[4] / Math.max(1, row[4] - row[3])));

/** What a pressed piece is. @type {Record<string, (part: import("./cuts.js").Part, t: Told, ago: string, j: number) => string>} */
const TOLD = {
  term: ({ name, when }, _, ago) => `${name}: last moved ${when} ${ago}.`,
  profit: ({ name, when }, t) => `${name}: last sent ${when} ${at(t)}.`,
  age: ({ when }, _, ago) => `Last moved ${when} ${ago}.`,
  size: ({ when }) => `In addresses that hold ${when} bitcoin each.`,
  few: ({ when }, t) => `They ${t.now ? "hold" : "held"} ${when} each.`,
  satoshi: ({ when }) => `${when}.`,
  awake: ({ when }, _, ago) => when ? `Likely in use, and last moved ${when} ${ago}.` : "Likely at rest. Any of it could move any day.",
  year: ({ when }, t) => `It last moved ${when}${t.now ? ", and hasn’t since" : ""}.`,
  mobile: ({ when }, _, ago) => when ? `Would move again, if its age goes on as it has. Last moved ${when} ${ago}.` : "It would sit still, if each age goes on as it has. Any of it could still move.",
  entry: ({ when }, t, _, j) => `It last moved ${when}${j || t.m === "cost" || t.edges.entry[2] - t.edges.entry[1] > t.edges.entry[2] * 1e-9 ? "" : ", or before there was one"}.`, // (Bitview before v2026.12.4 counts those among the cheap; they cost nothing.)
  steps: ({ when }, t) => `It last moved ${when} ${at(t)}.`,
  both: ({ when }, t) => `${when} at ${at(t)}.`,
  bedrock: ({ when }) => `It last moved ${when}.`,
  again: ({ when }) => `${when}.`,
  pools: ({ name }) => name === "Not known" ? "Made by miners who left no name Bitview knows." : name === "Other pools" ? "Made by all the smaller pools." : `Made by the pool ${name}, since it began.`,
  piece: ({ when }, t, _, j) => `In pieces of ${when.replace("under", "less than")} each. There ${t.now ? "are" : "were"} ${count(t.edges.pieces[j] - (j ? t.edges.pieces[j - 1] : 0))} of them.`,
  kind: ({ when }) => `${when}.`,
  key: ({ when }) => `${when}.`,
};
/** What a section says of a day, or of the one piece of it that is pressed. @param {Told} t @param {number} piece @returns {string[]} */
export function says(t, piece) {
  const { cut, m, edges, price } = t;
  if (!price && m !== "bitcoin") return NONE;
  const plain = () => { const [title, under] = SAYS[cut.id](t); return [title.startsWith("bc1") ? title : capital(title), under]; };
  if (piece < 0) return plain();
  const said = parts(cut, edges)[piece], own = cut.parts[piece]; if (!said) return plain();
  const ago = t.now ? "ago" : `before ${dated(START + t.day * DAY, true)}`, bitcoin = `${long(said.value, m)}${m === "bitcoin" ? " bitcoin" : ""}`;
  if (cut.form === "rows" && said.part) { const key = cut.rows?.left === "Shown"; return [`${said.part.share} ${{ "At a loss": t.now ? "is at a loss" : "was at a loss", "In use": "likely in use", Shown: t.now ? "shows its key" : "showed its key" }[cut.rows?.left ?? ""]}.`, `${long(said.part.value, m)} of the ${bitcoin} ${key ? own.when : `that last moved ${own.when} ${ago}`}. ${counts(t)}`]; }
  if (cut.form === "costs") return [`${said.share}: ${said.name?.[0].toLowerCase()}${said.name?.slice(1)}.`, `${bitcoin} last moved at such a price.`];
  if (cut.form === "halves") { const last = piece === parts(cut, edges).length - 1; return [`${bitcoin}, or ${said.share}.`, last ? "Still to be made, until around the year 2140." : `Made from ${said.name?.replace("–", " to ")}, ${50 / 2 ** piece} a block.`]; }
  return [`${cut.id === "few" ? `${long(said.value, m)} addresses` : bitcoin}, or ${said.share}.`, `${TOLD[cut.id](own, t, ago, piece)} ${counts(t)}`];
}
