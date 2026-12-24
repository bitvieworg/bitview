// What every /about/ direction says about who makes Bitview and where its numbers come from, read from the
// sources the decided file names (sponsors/data.js, assets/used-by/list.js), never typed into a page.
import { DEVELOPER, SPONSORING, SUPPORT } from "/sponsors/data.js";
import { USERS } from "/assets/used-by/list.js";

const month = (ym) => new Date(`${ym}-01T00:00:00Z`).toLocaleDateString("en-GB", { month: "long", year: "numeric", timeZone: "UTC" });
const grantEnd = SUPPORT.filter((s) => s.who === "OpenSats").map((s) => s.to).sort().at(-1);
const link = (l) => `<a href="${l.url}">${l.name}</a>`;

/** Who makes it and who pays, in the owner's wording for the grant. */
export const WHO = `One person, ${DEVELOPER.handle} (${DEVELOPER.links.map(link).join(", ")}). OpenSats currently funds the work, through ${month(grantEnd)}; <a href="/sponsors/">sponsors</a> ${SPONSORING.length ? "help" : "can help"} too.`;

/** The exact source claim: every input that isn't the node. */
export const SOURCE = "Every number about the chain is computed from the blocks your Bitcoin node holds, except for three things that come with the program: dollar prices before 2015, when too few payments were made to read one from the chain; the names of mining pools; and which pools share their block templates. Nothing else comes in while it runs.";

/** Who uses it: the list's first eight (it is ranked best known first) as plain names, then a link to the whole
 * list on /sponsors/, which carries each project's own link. */
const SHOWN = 8;
export const USED = `${USERS.slice(0, SHOWN).map((u) => u.name).join(", ")} <a href="/sponsors/who-builds-on-it/">and ${USERS.length - SHOWN} more</a>`;

/** Fills every [data-fact] element with its fact. */
export const fill = () => { for (const el of document.querySelectorAll("[data-fact]")) el.innerHTML = { WHO, SOURCE, USED }[el.dataset.fact]; };
