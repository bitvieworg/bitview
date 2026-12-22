// @ts-check
// What Terms and Privacy do beyond being read (legal.css says how they are laid out): the switch between plain words and the
// legal text where one page fits, the clauses a reader opened, Copy, and the place kept when the screen turns or folds.
const root = document.documentElement, both = matchMedia("(min-width: 40em)");
const clauses = [...document.querySelectorAll("article")], folds = clauses.map((clause) => /** @type {HTMLDetailsElement} */ (clause.firstElementChild));
const [plain, legal] = /** @type {NodeListOf<HTMLButtonElement>} */ (document.querySelectorAll(".switch button"));

// ── A clause is open where both pages fit, where the reader turned to the legal text, or where they pressed its sentence.
// Turning or folding changes only the first: the reader's choice and the clauses they opened are kept ──

/** @type {Set<HTMLDetailsElement>} */
const opened = new Set();
const laidOut = () => both.matches || "legal" in root.dataset;
// (A clause that stands open has nothing to press: the keyboard passes over it.)
const lay = () => { for (const fold of folds) fold.open = laidOut() || opened.has(fold), /** @type {HTMLElement} */ (fold.firstElementChild).tabIndex = laidOut() ? -1 : 0; };
for (const fold of folds) {
  fold.firstElementChild?.addEventListener("click", (event) => {
    event.preventDefault();
    if (laidOut()) return;
    opened[fold.open ? "delete" : "add"](fold);
    lay();
  });
  // (The browser opens a clause itself when its own search, or a link to words, finds something in it.)
  fold.addEventListener("toggle", () => fold.open && !laidOut() && opened.add(fold));
}
/** @param {boolean} on */
const turn = (on) => {
  root.toggleAttribute("data-legal", on);
  plain.ariaPressed = String(!on);
  legal.ariaPressed = String(on);
  lay();
};
// (Kept for the tab, so a reload deep in the legal text, or going from Terms to Privacy, stays in it. Storage can be refused.)
const KEPT = "legal text";
for (const button of [plain, legal]) button.addEventListener("click", () => {
  turn(button === legal);
  try { sessionStorage.setItem(KEPT, String(button === legal)); } catch {}
});
let kept;
try { kept = sessionStorage.getItem(KEPT); } catch {}
turn(kept === "true");
both.addEventListener("change", lay);

// ── Copy: the legal text, then which clause it is, of which day, and where ──

// (The page's name and address as its own link to it says them, on the site the text is from, whoever serves this copy.)
const here = /** @type {HTMLAnchorElement} */ (document.querySelector("nav [aria-current]"));
const site = /** @type {HTMLLinkElement} */ (document.querySelector("link[rel=canonical]")).href;
for (const clause of clauses) {
  const [number, words, button] = /** @type {HTMLCollectionOf<HTMLElement>} */ (/** @type {Element} */ (clause.querySelector(".exact")).children);
  let timer = 0;
  button.addEventListener("click", async () => {
    const address = new URL(`${here.getAttribute("href")}${clause.parentElement?.id}/`, site);
    try {
      await navigator.clipboard.writeText(`${words.innerText.trim()}\n\nBitview ${here.textContent} ${number.textContent}, ${document.querySelector("time")?.textContent}. ${address}`);
      button.textContent = "Copied";
    } catch {
      button.textContent = "Couldn't copy";
    }
    clearTimeout(timer);
    timer = setTimeout(() => (button.textContent = "Copy"), 1600);
  });
}

// ── The place kept: the clause at the top of the screen, and how far through it, since its height changes with the shape ──

/** @type {{ clause: Element, top: number, through: number } | undefined} */
let reading;
let width = innerWidth;
addEventListener("scrollend", () => {
  // (Mid-turn the browser scrolls the page itself, before its new layout: that is nobody's place.)
  if (innerWidth !== width) return;
  const clause = clauses.find((clause) => clause.getBoundingClientRect().bottom > 8), box = clause?.getBoundingClientRect();
  reading = scrollY > 0 && clause && box ? { clause, top: Math.max(box.top, 0), through: Math.max(-box.top, 0) / box.height } : undefined;
});
new ResizeObserver(() => {
  if (innerWidth === width) return;
  width = innerWidth;
  if (!reading) return;
  const box = reading.clause.getBoundingClientRect();
  scrollTo({ top: scrollY + box.top + reading.through * box.height - reading.top, behavior: "instant" });
}).observe(root);
