// The box under the version buttons: code pasted in it is read here, against lists the page fetches when the box is first
// touched, and what changes in it is said beneath: the lines, what to write instead, and the whole of it to copy.
import { answered, failed, json } from "/assets/read.js";

/** What `read` gives: asked for once, and again after a failure. @template T @param {() => Promise<T>} read */
function once(read) {
  /** @type {Promise<T> | undefined} */
  let reading;
  return () => (reading ??= read().catch((error) => {
    reading = undefined;
    throw error;
  }));
}

/** mend.js, with `rows`: what became of each name and address there was since 0.12.2, names.txt's. */
export const record = once(async () => {
  const [mend, names] = await Promise.all([import("./mend.js"), answered("/changes/names.txt")]);
  if (!names.ok) throw new Error(`The server answered ${names.status}.`);
  return { ...mend, rows: mend.table(await names.text()) };
});

const lists = once(async () => {
  const page = (/** @type {number} */ n) => json(`/api/series/list?per_page=1000&page=${n}`);
  const [mend, api, first] = await Promise.all([record(), json("/openapi.json"), page(0)]);
  const rest = await Promise.all(Array.from({ length: first.max_page }, (_, n) => page(n + 1)));
  return { ...mend, all: mend.listed(mend.rows, [first, ...rest].flatMap((/** @type {{ series: string[] }} */ answer) => answer.series), api) };
});

/** How many changed lines are shown before the rest is asked for. */
const SHOWN = 25;
const plural = (/** @type {number} */ n, /** @type {string} */ one) => `${n.toLocaleString("en-US")} ${one}${n === 1 ? "" : "s"}`;

/** @param {(version: string) => string} day a release's day */
export function box(day) {
  const [told, says, then, copy, lines, more] = ["told", "says", "then", "copy", "lines", "more"].map((id) => /** @type {HTMLElement} */ (document.getElementById(id)));
  const input = /** @type {HTMLTextAreaElement} */ (document.getElementById("code"));
  let asked = 0, typing = 0, mended = "", label = "";

  /** @param {string} said @param {string} [next] @param {string[]} [changed] */
  const tell = (said, next = "", changed = []) => {
    says.innerHTML = said;
    then.innerHTML = next;
    lines.innerHTML = changed.slice(0, SHOWN).join("");
    lines.hidden = !changed.length;
    more.hidden = changed.length <= SHOWN;
    more.textContent = `Show all ${plural(changed.length, "line")}`;
    more.onclick = () => ((lines.innerHTML = changed.join("")), (more.hidden = true));
  };

  async function read() {
    const text = input.value, request = ++asked;
    clearTimeout(typing);
    told.hidden = !text.trim();
    copy.hidden = true;
    tell("Reading your code…");
    if (told.hidden) return;
    try {
      const { all, read, mend, asks, about, early, show } = await lists();
      if (request !== asked) return;
      const hits = read(text, all), { copy: whole, told: noted, ...rest } = mend(text, hits, day);
      const names = (/** @type {typeof hits} */ some) => new Set(some.map((hit) => hit.text)).size;
      const fixed = names(hits.filter((hit) => hit.is === "rename")), left = names(hits.filter((hit) => asks(hit, day)));
      const old = names(hits.filter((hit) => hit.is === "nothing")), alone = hits.length === 1 && hits[0].text === text.trim();
      const still = (old ? ` ${plural(old, "old name")} in it still ${old === 1 ? "answers" : "answer"}.` : "") + early(hits, day);
      mended = whole;
      copy.hidden = whole === text;
      copy.textContent = label = alone ? "Copy the name" : "Copy the code";
      if (alone) {
        const [says, then] = about(hits[0], day);
        tell(says, then + early(hits, day));
      } else if (!hits.length) tell("Nothing of Bitview’s in this.", "It looks for series names, like <code>price</code>, and links, like <code>/api/series/price/day1</code>.");
      else if (!fixed && !left) tell("Nothing to change.", `Every name of Bitview’s in it works.${still}`);
      else {
        tell(
          [fixed && `${plural(fixed, "correction")} made.`, left && `${plural(left, "name")} ${fixed ? "still " : ""}${left === 1 ? "needs" : "need"} you.`].filter(Boolean).join(" "),
          (left ? `Marked below, with what to do. Change what uses ${left === 1 ? "it" : "them"} too.${noted && !copy.hidden ? " The notes are copied as comments." : ""}` : "Same numbers, new names.") + still,
          show(rest),
        );
      }
    } catch (error) {
      if (request !== asked) return;
      console.error(error);
      tell("This can’t be checked right now.");
      then.replaceChildren(...failed(error, read, "more"));
    }
  }

  // (Read ahead from the first touch: whoever came for a release's notes never asks for them.)
  input.addEventListener("focus", () => void lists().catch(() => {}), { once: true });
  input.addEventListener("input", (event) => {
    clearTimeout(typing);
    if (!/^insertFrom(Paste|Drop)/.test(/** @type {InputEvent} */ (event).inputType)) return void (typing = setTimeout(read, 250));
    read();
    // (A phone's keyboard would cover the answer.)
    if (matchMedia("(pointer: coarse)").matches) input.blur();
  });
  copy.addEventListener("click", async () => {
    const done = await navigator.clipboard?.writeText(mended).then(() => true, () => false) || selected(mended);
    copy.textContent = done ? "Copied" : "Copy refused";
    setTimeout(() => (copy.textContent = label), 2000);
  });
}

/** Copies by the selection: over http, as from a server of one's own, there is no clipboard. @param {string} text */
function selected(text) {
  const holder = Object.assign(document.createElement("textarea"), { value: text, readOnly: true });
  holder.style.cssText = "position: fixed; top: 0; opacity: 0";
  document.body.append(holder);
  holder.select();
  const done = document.execCommand("copy");
  holder.remove();
  return done;
}
