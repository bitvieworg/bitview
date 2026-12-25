// @ts-check
/** Fills in the last receipt and the list from the payments: those kept with the page, and any made since. */
/** @typedef {{ day: Date, fee: number, sent: number | null, usual: number, price: number | null, id: string, loop: boolean }} Slip */

import { failed, json } from "/assets/read.js"
import { dated } from "/modules/bitview-charts/dates.js"
import { feesSince } from "./fees.js"

const $ = /** @type {(q: string) => HTMLElement} */ (document.querySelector.bind(document))
const DAY = 864e5

/** @param {number} v */
const dollars = v => v === 0 ? "$0" : v < .01 ? "under 1¢" : v < .995 ? Math.round(v * 100) + "¢" : "$" + Math.round(v).toLocaleString("en-US")
/** @param {number} v */
const coins = v => v.toLocaleString("en-US", { maximumFractionDigits: 8 })
/** In the dollars of its day, or in bitcoin before it had a price. @param {number} v @param {Slip} s */
const worth = (v, s) => s.price ? dollars(v * s.price) : `${coins(v)} bitcoin`
/** @param {string} text @param {() => void} press */
const button = (text, press) => Object.assign(document.createElement("button"), { type: "button", textContent: text, onclick: press })

/** What was counted, and up to which block and day. @type {import("./fees.js").Fees} */
let fees
/** @type {Slip[]} */
let slips = []
/** Whether the blocks since the page was made have been read, so that "19 days ago" can be said. */
let upToDate = false

// ── The last one ──

function drawLast() {
  const last = slips.reduce((a, b) => b.day >= a.day ? b : a), place = $("[data-last]"), pictured = last.id.startsWith(place.dataset.last ?? "")
  const fee = worth(last.fee, last), long = fee.length > 8 ? "fee long" : "fee"
  const paper = document.createElement("div")
  paper.className = pictured ? "slip" : "stub"
  // the pictured one paid out one sum, and not to itself: with no change in it, "at most" isn't needed
  const sent = last.sent === null ? "<dt>Sent</dt><dd>to itself</dd>"
    : `<dt>${pictured ? "Sent" : "Sent, at&nbsp;most"}</dt><dd>${worth(last.sent, last)}</dd><dd class="coins">${coins(last.sent)} bitcoin</dd>`
  paper.innerHTML = `<p class="day">${dated(last.day, true)}</p><dl>${sent}
    <dt class="${long}">Fee</dt><dd class="${long} lost">${fee}</dd><dd class="coins">${coins(last.fee)} bitcoin</dd></dl>`
  // the picture is of one payment, its length and its printed line: a newer one gets a plain paper
  place.className = pictured ? "fig last" : ""
  $("[data-last] picture").hidden = !pictured
  place.querySelector(".slip, .stub")?.remove()
  place.append(paper)
  $("[data-say=usual]").textContent = worth(last.usual, last)
  const ago = Math.floor((Date.now() - +last.day) / DAY)
  $("[data-ago]").textContent = `The last time was ${!upToDate ? dated(last.day, true) : ago < 1 ? "today" : ago === 1 ? "yesterday" : `${ago} days ago`}`
}

// ── The list ──

/** @type {Record<string, { by: (s: Slip) => number, says: (v: number, s: Slip) => string }>} */
const orders = {
  "In dollars": { by: s => s.fee * (s.price ?? 0), says: worth },
  "In bitcoin": { by: s => s.fee, says: v => v && v < .01 ? "under 0.01" : v.toFixed(2) },
  "By day": { by: s => +s.day, says: worth },
}
const [order, years] = document.querySelectorAll(".all nav"), list = $(".all ol"), more = $("[data-more]")
/** The largest dozen first, the address that paid itself as one row; both open, and stay so. */
const FEW = 12
/** Kept with the page's place in the history: a reload, or Back from a payment, finds the list as it was left. @type {[string, boolean, boolean]} */
let [sorted, whole, loop] = history.state?.view ?? ["In dollars", false, false]
order.append(...Object.keys(orders).map(name => button(name, () => { sorted = name; drawList() })))

function drawList() {
  history.replaceState({ ...history.state, view: [sorted, whole, loop] }, "")
  const { by, says } = orders[sorted]
  const all = slips.toSorted((a, b) => by(b) - by(a)), one = all.find(s => s.loop)
  const rows = loop ? all : all.filter(s => s === one || !s.loop)
  $("[data-count]").textContent = `All ${all.length}`
  $("[data-say=to]").textContent = dated(fees.day, true)
  for (const b of order.children) b.ariaPressed = String(b.textContent === sorted)
  // the one address stands in its place, or last when that is further down than the few
  const shown = rows.filter((s, i) => whole || i < FEW || s.loop)
  list.replaceChildren(...shown.map((s, i) => {
    const li = document.createElement("li")
    li.classList.toggle("far", i > 0 && rows[rows.indexOf(s) - 1] !== shown[i - 1])
    li.dataset.year = String(s.day.getUTCFullYear())
    const sent = s.sent === null ? "to itself" : says(s.sent, s)
    li.innerHTML = `<a href="/explorer/tx/${s.id}" aria-label="${dated(s.day)}, sent ${s.sent ? "at most " : ""}${sent}, fee ${says(s.fee, s)}"><span>${dated(s.day)}</span><span>${sent}</span><b>${says(s.fee, s)}</b></a>`
    if (s === one && !loop) li.append(button(`Show all ${all.filter(s => s.loop).length} from this address`, () => { loop = true; drawMore() }))
    return li
  }))
  more.textContent = `Show all ${all.length}`
  more.hidden = whole && loop
}
/** The button pressed is gone or moved: who goes by keyboard goes on at the first row it brought. */
function drawMore() {
  const had = new Set(Array.from(list.querySelectorAll("a"), a => a.href))
  drawList()
  Array.from(list.querySelectorAll("a")).find(a => !had.has(a.href))?.focus({ preventScroll: true })
}
const drawYears = () => years.replaceChildren(...[...new Set(slips.map(s => s.day.getUTCFullYear()))].sort((a, b) => b - a).map(year =>
  button(String(year), () => { sorted = "By day"; whole = true; drawList(); $(`[data-year="${year}"]`).scrollIntoView({ block: "start" }) })))
more.onclick = () => { whole = loop = true; drawMore() }

// ── Reading ──

/** @param {import("./fees.js").Fees} read */
function take(read) {
  fees = read
  slips = fees.rows.map(([day, , fee, sent, usual, price, id, loop]) => ({ day: new Date(day), fee, sent, usual, price, id, loop: loop === 1 }))
  drawLast()
  drawYears()
  drawList()
}

/** @type {ReturnType<typeof setTimeout>} */
let midnight
let looking = false
/** Reads the blocks made since: as the page opens, when somebody comes back to it, and at midnight, when a day more has passed. */
async function look() {
  clearTimeout(midnight)
  midnight = setTimeout(look, DAY - Date.now() % DAY)
  if (looking) return
  looking = true
  try {
    const since = await feesSince(fees.to + 1, json)
    upToDate = true
    // (A server a few blocks behind what the page has already: nothing to add.)
    if (since.to > fees.to) fees = { ...since, rows: [...fees.rows, ...since.rows] }
  } catch (error) {
    // What is kept still stands, with the day it was counted to, and the last one is named by its date.
    upToDate = false
    console.error(error)
  } finally { looking = false }
  if (fees.rows.length > slips.length) take(fees)
  else {
    drawLast()
    $("[data-say=to]").textContent = dated(fees.day, true)
  }
}

async function open() {
  const root = document.documentElement
  root.dataset.drawing = ""
  delete root.dataset.failed
  $("[data-count]").textContent = "The list"
  $("[data-why]").replaceChildren()
  try { take(await json("/oops/slips.json")) } catch (error) {
    root.dataset.failed = ""
    $("[data-count]").textContent = "The list didn’t load"
    $("[data-why]").replaceChildren(...failed(error, open, "more"))
    return
  } finally { root.removeAttribute("data-drawing") }
  document.addEventListener("visibilitychange", () => { if (!document.hidden) look() })
  await look()
}
await open()
