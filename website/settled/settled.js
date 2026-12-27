// @ts-check
// /settled/'s live figures. The page stands whole as it was built; this writes the server's last block into it, now and every minute, and once the total has the next trillion, that one's picture.
import { json } from "/assets/read.js";
import { NEXT, drawn, say } from "./words.js";

const root = document.documentElement, first = /** @type {HTMLPictureElement} */ (document.querySelector("#field picture")), image = /** @type {HTMLImageElement} */ (first.lastElementChild);
// (The first picture first, then all the others at once, long before they come into view.)
image.decode().catch(() => {}).then(() => { for (const part of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("[data-srcset]"))) part.setAttribute("srcset", part.dataset.srcset ?? ""); });

const SERIES = "transfer_volume_cumulative_usd,transfer_volume_usd,fees_cumulative_usd,market_cap";
const today = () => new Date().toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
/** The last figures known, the day they are of, and whether the next trillion's picture stands there. */
let now = /** @type {Parameters<typeof say>[0]} */ (drawn), day = drawn.day, next = false, asking = false;

/** @param {string} [until] the day the figures are of, where the server gives none newer */
function write(until) {
  const words = say(now, { next, until });
  for (const part of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("[data-n]"))) { const text = words[/** @type {string} */ (part.dataset.n)]; if (part.textContent !== text) part.textContent = text; }
}
/** Asks for the picture of one trillion or the next, as this screen takes it. @param {string} from @param {string} to */
const fetched = (from, to) => Object.assign(new Image(), { src: image.currentSrc.replace(`/${from}-`, `/${to}-`) });
/** The first picture and the places of its labels, by the total alone: a block taken back brings the old ones back. @param {boolean} on */
async function cross(on) {
  const [from, to] = on ? ["now", "next"] : ["next", "now"];
  await fetched(from, to).decode(); // (Apart from the page, so that labels and picture change together, or neither.)
  for (const part of first.children) for (const name of ["src", "srcset"]) { const at = part.getAttribute(name); if (at) part.setAttribute(name, at.replace(`/${from}-`, `/${to}-`)); }
  next = on;
  root.toggleAttribute("data-next", on);
}
async function read() {
  if (asking || document.hidden) return;
  asking = true;
  try {
    const [total, added, fees, worth] = (await json(`/api/series/bulk?index=height&start=-1&series=${SERIES}`, { limit: 10_000 })).map((/** @type {{ data: number[] }} */ { data }) => data[0]);
    if (![total, added, fees, worth].every(Number.isFinite)) throw new Error("a figure is missing");
    if (total >= NEXT !== next) await cross(total >= NEXT);
    // (So near that it may cross while somebody looks: its picture is here before it does.)
    else if (!next && total > NEXT - 5e10) fetched("now", "next");
    now = { total, added, fees, worth };
    day = today();
    write();
  } catch (error) { console.error(error); write(day); } finally { asking = false; }
}
if ("card" in root.dataset) {
  root.toggleAttribute("data-drawing", true);
  await (await import("/assets/home/share.js")).share("settled");
  root.toggleAttribute("data-drawing", false);
} else {
  read();
  setInterval(read, 60_000);
  document.addEventListener("visibilitychange", read);
}
