// @ts-check
// The rows: a year each, every day side by side in its true colour. How tall each year stands is the page's own way of seeing (`looks.js`).
import { css, inkOn } from "./colour.js";
import { AT, BORN, FIRST_OF, PLACE, YEAR, dayAt } from "./cloth.js";
import { MONTHS } from "./days.js";
import { glide } from "./glide.js";

/** @typedef {import("./colour.js").RGB} RGB */
/** What a year looks like: how many times as tall as a plain one, and how far its months are out over it (0 to 1). @typedef {{ tall: number, open: number }} Year */
/** `year` says it for a year, `height` being the box's; `top` is the highest day a day is held against, `note` its words, two lines.
 * @typedef {{ gap: number, year: (y: number, at: number, reading: boolean, height: number) => Year, top: (at: number) => number, note: (top: number) => [string, string] }} Look */

const LEAP = 366,
  MONTH = 18, // px over an open year for the months' names
  STRAY = 0.35; // of a row: how far a finger may stray out of its year, as a thumb's arc does, before the year changes
const canvasOf = (/** @type {number} */ w, /** @type {number} */ h) => {
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  return /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
};
/**
 * The rows in a box, read by a finger, a pointer or keys. A finger's slide reads, its press picks, and a press on the picked day opens it; so does a click.
 * @param {HTMLElement} box
 * @param {{ days: Awaited<ReturnType<typeof import("./days.js").loadDays>>, look: Look, colour: (i: number) => RGB | null,
 *   read: (i: number) => void, done: () => void, open: (i: number, from: HTMLElement | null) => void, tell: (i: number) => string, label: string }} o
 */
export function rowsOf(box, o) {
  // The first years with nothing to show have no row.
  const first = YEAR[o.days.priced],
    from = o.days.priced,
    rows = AT.length - first,
    { look } = o;
  const canvas = document.createElement("canvas"),
    cell = document.createElement("i"),
    c = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d"));
  canvas.ariaHidden = "true";
  cell.className = "cell";
  box.append(canvas, cell);
  box.tabIndex = 0;
  box.setAttribute("role", "slider");
  box.setAttribute("aria-label", o.label);
  box.setAttribute("aria-valuemin", String(from));
  box.setAttribute("aria-valuemax", String(o.days.last));
  let inks = { font: "", ink: "", faint: "", ground: "" };
  let at = o.days.last,
    W = 0, // the days' own width: the years' names stand in the margin before them
    X = 0,
    H = 0,
    k = 1,
    reading = false,
    cloth = canvasOf(1, 1); // a pixel high a year, as wide as the rows
  /** Each year as it looks now, and as it will: every one heads for its own. @type {Year[]} */ let now = [];
  const goal = () => Array.from({ length: rows }, (_, y) => look.year(y + first, at, reading, H));
  let to = /** @type {Year[]} */ ([]);
  /** Where each year begins, and where the last ends. */
  function tops() {
    const all = now.reduce((sum, { tall }) => sum + tall, 0),
      edge = [0];
    for (const { tall } of now) edge.push(edge[edge.length - 1] + (tall / all) * H);
    return edge;
  }
  /** The days' colours, made anew: at another width, in the other colours, at a newer price. */
  function dye() {
    const { color, fontFamily } = getComputedStyle(box);
    inks = { font: fontFamily, ink: color, faint: getComputedStyle(canvas).color, ground: getComputedStyle(document.body).backgroundColor };
    X = parseFloat(getComputedStyle(box).paddingLeft);
    W = canvas.clientWidth - X;
    H = canvas.clientHeight;
    if (W <= 0 || !H) return void (W = 0);
    k = devicePixelRatio || 1;
    canvas.width = Math.round((X + W) * k);
    canvas.height = Math.round(H * k);
    const picture = (/** @type {(i: number) => RGB | null} */ colour) => {
      const px = new ImageData(LEAP, rows);
      for (let y = 0; y < rows; y++)
        for (let p = 0; p < LEAP; p++) {
          const strip = AT[y + first],
            i = strip[p] ?? (p === 59 ? strip[58] : undefined),
            v = i === undefined || i < BORN || i > o.days.last ? null : colour(i);
          if (v) px.data.set([...v, 255], 4 * (y * LEAP + p));
        }
      return px;
    };
    // Stretched sideways here, once. Downwards each frame, a year never into another.
    const small = canvasOf(LEAP, rows);
    small.putImageData(picture(o.colour), 0, 0);
    cloth = canvasOf(Math.round(W * k), rows);
    cloth.imageSmoothingEnabled = LEAP < cloth.canvas.width;
    cloth.drawImage(small.canvas, 0, 0, cloth.canvas.width, rows);
    now = to = goal();
    draw();
  }
  function draw() {
    if (!W || !H) return;
    const { font, ink, faint, ground } = inks;
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.clearRect(0, 0, canvas.width, canvas.height);
    c.imageSmoothingEnabled = false;
    c.textBaseline = "middle";
    const edge = tops().map((v) => Math.round(v * k)),
      x0 = Math.round(X * k),
      wide = cloth.canvas.width,
      across = (/** @type {number} */ place) => x0 + Math.round((place / LEAP) * wide),
      top = look.top(at),
      write = (/** @type {string} */ text, /** @type {number} */ x, /** @type {number} */ y, /** @type {string} */ colour, weight = 400, size = 12) => ((c.font = `${weight} ${size * k}px ${font}`), (c.fillStyle = colour), c.fillText(text, x, y));
    now.forEach(({ tall: times, open }, y) => {
      const begins = edge[y] + Math.round(MONTH * k * open),
        tall = edge[y + 1] - begins - (y < rows - 1 ? Math.round(look.gap * k) : 0),
        plain = times < 1.5;
      c.drawImage(cloth.canvas, 0, y, wide, 1, x0, begins, wide, tall);
      c.textAlign = "right";
      if (tall > 9 * k) write(String(2009 + first + y), x0 - 7 * k, begins + (plain ? tall : 22 * k) / 2 + 0.5 * k, plain ? faint : ink, plain ? 400 : 600);
      if (open > 0.5) {
        c.textAlign = "left";
        c.globalAlpha = 2 * open - 1;
        for (let m = 0; m < 12; m += W < 330 ? 3 : 1) write(MONTHS[m].slice(0, 3), across(FIRST_OF[m]), begins - (MONTH / 2) * k, faint);
        c.globalAlpha = 1;
      }
      if (y + first !== YEAR[top] || top === at) return;
      // The highest day: a line of its own colour, cut out of its row; its name before it, as the day that is read stands after it, once the row is tall enough.
      const v = /** @type {RGB} */ (o.colour(top)),
        x = across(PLACE[top]),
        room = 110 * k,
        side = x - x0 > room ? -1 : 1,
        lines = look.note(top);
      c.fillStyle = ground;
      c.fillRect(x - 2 * k, begins, 8 * k, tall);
      c.fillStyle = css(v);
      c.fillRect(x, begins, 4 * k, tall);
      if (plain || tall < 44 * k || (side > 0 && YEAR[at] === YEAR[top] && across(PLACE[at]) - x < room)) return;
      c.textAlign = side < 0 ? "right" : "left";
      const on = css(inkOn(o.colour(top + 20 * side) ?? v));
      write(lines[0], x + (side < 0 ? -11 : 15) * k, begins + tall / 2 - 10 * k, on, 600, 15);
      write(lines[1], x + (side < 0 ? -11 : 15) * k, begins + tall / 2 + 10 * k, on, 500, 15);
    });
    mark(edge);
  }
  function mark(/** @type {number[]} */ edge) {
    cell.hidden = at < from || (at === o.days.last && !reading); // At rest the last day is where the colours end.
    if (at < from) return; // A date before the first price may have no row.
    const y = YEAR[at] - first,
      v = o.colour(at),
      wide = 6,
      x = X + Math.min(W - wide - 3, ((PLACE[at] + 0.5) / LEAP) * W - wide / 2),
      top = edge[y] / k + MONTH * now[y].open;
    cell.style.cssText = `width:${wide}px;height:${edge[y + 1] / k - top - look.gap}px;translate:${x}px ${top}px;background:${v ? css(v) : "var(--bare)"}`;
  }
  const start = glide((part) => {
    const share = part(65);
    let more = false;
    now = now.map((y, n) => {
      const t = to[n];
      if (Math.abs(t.tall - y.tall) + Math.abs(t.open - y.open) < 0.004) return t;
      more = true;
      return { tall: y.tall + (t.tall - y.tall) * share, open: y.open + (t.open - y.open) * share };
    });
    draw();
    return more;
  });
  const settle = () => W && ((to = goal()), start());
  function pick(/** @type {number} */ i) {
    if (i !== at) ((at = i), said());
    o.read(at);
  }
  function said() {
    box.setAttribute("aria-valuenow", String(at));
    box.setAttribute("aria-valuetext", o.tell(at).replace("\n", ", "));
    settle();
  }
  const lift = (/** @type {boolean} */ on) => {
    if (reading === on) return;
    reading = on;
    box.classList.toggle("read", on);
    o.read(at);
    settle();
  };
  /** Nothing is being read any more: a finger lifted, a pointer gone, the picture redrawn under them. */
  const rest = () => {
    doing = "";
    clearTimeout(timer);
    lift(false);
    o.done();
  };
  const across = (/** @type {number} */ px) => Math.floor(((px - canvas.getBoundingClientRect().left - X) / W) * LEAP);
  /** The place from the top of the row under a height. */
  const rowAt = (/** @type {number} */ py) => {
    const b = py - canvas.getBoundingClientRect().top;
    return Math.max(0, Math.min(rows - 1, tops().findIndex((v) => v > b) - 1 + (b >= H ? rows + 1 : 0)));
  };
  const day = (/** @type {number} */ n, /** @type {number} */ px) => Math.max(from, dayAt(first + n, across(px)));
  box.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    pick(day(rowAt(e.clientY), e.clientX));
    lift(true);
  });
  box.addEventListener("pointerleave", (e) => e.pointerType === "mouse" && rest());
  // A finger: its row opens at once. A slide begun sideways, or after a short hold, reads: along a year its days, up and down the years. Begun up or down it
  // scrolls the page, and the day that was picked stays. A press picks its day; one on the picked day opens it.
  let doing = /** @type {"" | "down" | "read" | "scroll"} */ (""),
    timer = 0,
    sx = 0,
    sy = 0,
    begun = 0, // the row the finger came down on, from the top, how far into it (-0.5 to 0.5), and how many it has gone since
    into = 0,
    gone = 0,
    was = 0;
  /** The day under a sliding finger: a year is as far from the next as in rows all alike, however thin the years stand. */
  function under(/** @type {Touch} */ t) {
    const step = Math.max(18, H / rows),
      off = into + (t.clientY - sy) / step;
    gone = Math.max(Math.ceil(off - 0.5 - STRAY), Math.min(Math.floor(off + 0.5 + STRAY), gone));
    gone = Math.max(-begun, Math.min(rows - 1 - begun, gone));
    return day(begun + gone, t.clientX);
  }
  box.addEventListener(
    "touchstart",
    (e) => {
      if (e.touches.length > 1) return rest();
      const t = e.touches[0],
        edge = tops();
      [sx, sy, was, gone] = [t.clientX, t.clientY, at, 0];
      begun = rowAt(sy);
      into = edge[begun + 1] - edge[begun] > 1.5 * (H / rows) ? 0 : (sy - canvas.getBoundingClientRect().top - edge[begun]) / (edge[begun + 1] - edge[begun]) - 0.5;
      doing = "down";
      clearTimeout(timer);
      timer = window.setTimeout(() => {
        if (doing === "down") ((doing = "read"), pick(under(t)), lift(true));
      }, 140);
    },
    { passive: true },
  );
  box.addEventListener(
    "touchmove",
    (e) => {
      const t = e.touches[0],
        dx = Math.abs(t.clientX - sx),
        dy = Math.abs(t.clientY - sy);
      if (doing === "down" && Math.max(dx, dy) > 7) {
        clearTimeout(timer);
        if (dx > dy) ((doing = "read"), lift(true));
        else (rest(), (doing = "scroll"));
      }
      if (doing !== "read") return;
      e.preventDefault();
      pick(under(t));
    },
    { passive: false },
  );
  box.addEventListener(
    "touchend",
    (e) => {
      if (!doing || doing === "scroll") return void (doing = "");
      if (e.cancelable) e.preventDefault(); // No click after it.
      const here = day(begun, sx),
        near = YEAR[was] === YEAR[here] && Math.abs(PLACE[was] - across(sx)) * (W / LEAP) < 22,
        pressed = doing === "down";
      if (pressed) pick(near ? was : here);
      rest();
      if (pressed && near) o.open(at, cell);
    },
    { passive: false },
  );
  box.addEventListener("touchcancel", () => doing && rest());
  box.addEventListener("contextmenu", (e) => e.preventDefault());
  box.addEventListener("click", (e) => (pick(day(rowAt(e.clientY), e.clientX)), rest(), o.open(at, cell)));
  box.addEventListener("keydown", (e) => {
    const d = ["ArrowLeft", "ArrowRight"].indexOf(e.key),
      y = ["ArrowUp", "ArrowDown"].indexOf(e.key);
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.key === "Enter") {
      e.preventDefault();
      return o.open(at, null);
    }
    if (d < 0 && y < 0) return;
    e.preventDefault();
    const n = YEAR[at] - first + 2 * y - 1;
    pick(Math.min(o.days.last, d >= 0 ? Math.max(from, at + 2 * d - 1) : Math.max(from, dayAt(first + Math.max(0, Math.min(rows - 1, n)), PLACE[at]))));
    o.done();
  });
  // The box's size never follows the browser's toolbar (svh), so any change is a turn, a fold or a window: draw again.
  new ResizeObserver(() => {
    if (canvas.clientWidth && (canvas.clientWidth !== X + W || canvas.clientHeight !== H)) (dye(), rest());
  }).observe(box);
  said();
  dye();
  return {
    draw: dye,
    cell,
    /** A day picked elsewhere. */
    to: (/** @type {number} */ i) => {
      if (i !== at) ((at = Math.max(BORN, i)), said());
    },
  };
}
