// @ts-check
// Rate's departures board shows the figure of its caption. When that changes, each flap that differs falls once, straight to its new figure (a real board
// runs through all that lie between: wrong ones, half a second long); one that comes meanwhile falls next. Unseen, or where less movement is asked for, it stands there at once. Plain elements (board.css), no canvas.
const FALL = 260, STAGGER = 60; // ms: a flap's fall, and from one flap to the next
const less = matchMedia("(prefers-reduced-motion: reduce)");
/** What each window goes to; there while it turns. @type {WeakMap<HTMLElement, number>} */
const goal = new WeakMap();
const at = (/** @type {HTMLElement} */ it) => Number(it.style.getPropertyValue("--d")), stand = (/** @type {HTMLElement} */ it, /** @type {number} */ d) => it.style.setProperty("--d", String(d));
const seen = (/** @type {Element} */ it) => { const { top, bottom, left, right } = it.getBoundingClientRect(); return !document.hidden && bottom > 0 && right > 0 && top < innerHeight && left < innerWidth; };

/** Sets a board to a figure as the caption writes it ("0.00204"). @param {HTMLElement} board @param {string} figure */
export function show(board, figure) {
  // (Three digits, all noughts before them: so many signs say where they stand. Sheets are drawn for a bitcoin from $1,000 to $10 million.)
  if (!/^0\.0{1,4}\d{3}$/.test(figure)) throw new Error(`the board has no flaps for ${figure}`);
  const n = String(figure.length), to = [...figure.slice(-3)].map(Number), windows = /** @type {HTMLElement[]} */ ([...board.querySelectorAll(":scope > i")]);
  if (board.dataset.n !== n) { board.dataset.n = n; board.querySelectorAll("b").forEach((it) => it.remove()); windows.forEach((it, i) => { goal.delete(it); stand(it, to[i]); }); return; }
  const moves = seen(board) && !less.matches;
  windows.forEach((it, i) => {
    if (goal.has(it)) goal.set(it, to[i]);
    else if (at(it) !== to[i]) if (moves) { goal.set(it, to[i]); turn(it, i * STAGGER); } else stand(it, to[i]);
  });
}

/** @param {HTMLElement} it @param {number} wait */
async function turn(it, wait) {
  await new Promise((go) => setTimeout(go, wait));
  for (let to; (to = goal.get(it)) !== undefined && to !== at(it); ) await fall(it, to);
  goal.delete(it);
}

/** One flap falls: the old figure's upper half comes down, on its back is the new one's lower half. @param {HTMLElement} it @param {number} next */
async function fall(it, next) {
  const was = at(it), all = document.createElement("b");
  const half = (/** @type {string} */ which, /** @type {number} */ d) => { const u = document.createElement("u"); u.className = which; stand(u, d); return u; };
  const under = half("low", was), front = half("up turns", was), rear = half("low turns", next), turned = (/** @type {number} */ deg) => `var(--board-lean) rotateX(${deg}deg) var(--board-back)`;
  all.append(under, front, rear);
  // (After the windows, not in its own: a falling flap stands out of the board, over its neighbours.)
  it.parentElement?.append(all);
  all.style.cssText = ["--upper", "--lower", "--hinge"].map((k) => `${k}:${getComputedStyle(it).getPropertyValue(k)}`).join(";");
  stand(it, next);
  const down = FALL * 0.6, shows = "visible";
  under.animate({ filter: ["brightness(1)", "brightness(.6)"] }, { duration: FALL, fill: "both" });
  front.animate([{ transform: turned(0), filter: "brightness(1)", visibility: shows }, { transform: turned(-90), filter: "brightness(.5)", visibility: shows }], { duration: down, easing: "cubic-bezier(.5,0,.9,.6)" });
  await rear.animate([{ transform: turned(90), filter: "brightness(.5)", visibility: shows }, { transform: turned(0), filter: "brightness(1)", visibility: shows }], { duration: FALL - down, delay: down, fill: "forwards" }).finished.catch(() => {});
  all.remove();
}
