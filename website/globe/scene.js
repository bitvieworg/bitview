// @ts-check
// A scene: a sentence, and under it (beside it on a wide screen) a globe of pins with each country's name and share
// lettered on it, turned by a finger, a trackpad or the arrow keys. What it can't show where it is now, a country round the
// back and the share with no place, stands at the globe's foot, in two spots that never move.
import { FLICK_LEAST, FLICK_RATE, spring, thrown, velocityTracker } from "/modules/bitview-motion/physics.js";
import { reduced } from "/modules/bitview-motion/reduced.js";
import { HEAD, LONG, axis, bearing, dot, drawMarked, drawPins, drawWorld, normal, seen, sum, unit, view } from "./earth.js";
import { inks, onInks } from "./inks.js";
import { count, percent } from "./words.js";

/** @typedef {import("./earth.js").Vector} Vector */
/** @typedef {{ at?: Vector, country?: string, city?: string }} Placed  a pin's place; none for a block whose pool has none */
/**
 * Where the pins stand. `countries` are those large enough for a label at the foot, left to right as they come round, `at`
 * how far; `open` is how far round the globe is at first; `shares` is every country's.
 * @typedef {{ pins: Placed[], countries: { name: string, share: number, at: number }[], axis: import("./earth.js").Axis, open: number, shares: Record<string, number>, left: number }} Plan
 */
/** @typedef {{ slug: string, name: string, height?: number }} Pinned  what a pin stands for: a block, or without `height` some of a pool's */
/** @typedef {{ pins: Set<number>, note: string }} Found  pins just found, and what to say of them */
/** A name on the globe, letter by letter: each with its middle on the sphere, and the directions east and north there. */
/** @typedef {{ letter: string, font: string, size: number, at: Vector, east: Vector, north: Vector }} Letter */

/** An arrow to press, pointing right until its label turns it. */
export const ARROW = `<svg viewBox="0 0 30 30" aria-hidden="true"><circle cx="15" cy="15" r="13.5"/><path d="M8 15H22M16 9L22 15L16 21"/></svg>`;
/** The page's share card (scripts/home.mjs sets data-card): its names are read in a feed at half their size, and it has no labels to press. */
const CARD = document.documentElement.hasAttribute("data-card");
/** Names lie half a pin's length above the ground. */
const LIFT = 1 + LONG / 2;
/** Each letter has a square of CELL times its size in its name's picture, drawn FINE times as fine as the screen. */
const CELL = 1.5, FINE = 1.5;
/** A finger's reach round a pin, and how far it moves before it turns the globe instead (px). */
const REACH = 24, SLACK = 5;
/** How long a new block is spoken of. */
const NEWS = 10_000;

/** A globe in a scene, bare until it is given pins. */
export function globe(/** @type {HTMLElement} */ scene, /** @type {import("./earth.js").World} */ world) {
  const find = (/** @type {string} */ selector) => /** @type {HTMLElement} */ (scene.querySelector(selector));
  const stage = find(".stage"), canvas = /** @type {HTMLCanvasElement} */ (find("canvas")), context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), labels = find(".labels"), status = find(".status span"), choice = /** @type {HTMLSelectElement | null} */ (scene.querySelector("select"));
  /** @type {Plan} */
  let plan = { pins: [], countries: [], shares: {}, left: 0, axis: axis(), open: bearing(axis(), unit(-60, 0)) };
  /** @type {Pinned[]} */
  let blocks = [];
  let sentence = "", turn = plan.open, picked = -1;
  /** @type {(Found & { risen: number }) | undefined} */
  let fresh;
  let lit = /** @type {string[]} */ ([]);
  // Its size and place in the stage; how much of the right side a camera covers; the size of its names.
  let width = 0, height = 0, R = 0, x = 0, y = 0, covered = 0, size = 14;
  /** Which country is named at the foot, in plan.countries. */
  let next = -1;
  let drawn = /** @type {import("./earth.js").Pin[]} */ ([]);

  // ── Its size ──

  /** The largest globe that shows every pin in sight as it opens and keeps the labels at its foot clear of them. Beside words it runs off the far edge. */
  function fit() {
    const box = stage.getBoundingClientRect(), density = devicePixelRatio, beside = box.x > 1;
    [width, height] = [box.width, box.height];
    canvas.width = width * density;
    canvas.height = height * density;
    context.setTransform(density, 0, 0, density, 0, 0);
    covered = parseFloat(getComputedStyle(scene).paddingRight);
    const opening = view(plan.axis, plan.open), front = plan.pins.flatMap(({ at }) => (at ? [seen(opening, at)] : [])).filter(([, , z]) => z > 0);
    const top = Math.max(0.8, ...plan.pins.flatMap(({ at }) => (at ? [seen(opening, at)[1] * (1 + LONG)] : []))) + HEAD, right = Math.max(0, ...front.map(([a]) => a * (1 + LONG) + HEAD));
    // (The lowest pin of those in sight at first, and of each labelled country once it is in front.)
    const low = Math.min(...front.map(([, b]) => b), ...plan.countries.flatMap(({ name, at }) => {
      const facing = view(plan.axis, at);
      return plan.pins.flatMap((pin) => (pin.at && pin.country === name ? [seen(facing, pin.at)[1]] : []));
    }));
    // (Two labels are 25 letters' heights wide, and one is 4.2 high.)
    const least = CARD ? 32 : Math.min(14, Math.max(11, width * 0.034)), tall = () => (CARD ? 0 : size * 4.2 + 20);
    for (R = Math.round(Math.max(width * 0.62, height / 1.5)); R > 60; R--) {
      size = Math.max(Math.min(R * 0.042, (width - 50) / 25), least);
      x = beside ? Math.max(R * (1.02 + LONG), width / 2) : width / 2;
      y = R * Math.max(1, top) + (beside ? Math.min(24, height * 0.04) : 6);
      if (y + R * 0.03 <= height && y - low * R + tall() <= height && x + R * right <= width - 6) break;
    }
    // The labels stay on the globe, where chalk can be read: at its foot, or higher where it narrows under them.
    const reach = Math.min(R * 0.8, width / 2, size * 12.5 + 23), foot = Math.min(height, y + Math.sqrt(R * R - reach * reach) + 12);
    const far = Math.max(Math.abs(foot - 14 - y), Math.abs(foot - 14 - size * 4.2 - y)), half = Math.sqrt(Math.max(0, R * R - far * far)), [left, end] = [x - half + 18, width - x - half + 18];
    labels.style.setProperty("--name", `${size}px`);
    labels.style.bottom = `${height - foot}px`;
    labels.style.paddingLeft = left > (beside ? 0 : covered) ? `${left}px` : "";
    labels.style.paddingRight = end > covered ? `${end}px` : "";
    letter();
    paint();
  }

  // ── Its names ──

  let names = /** @type {{ name: string, middle: Vector, letters: Letter[], picture: HTMLCanvasElement }[]} */ ([]);
  /**
   * Sets each country's name and share on the globe beside its pins, as an atlas does, along the parallel: east or west of
   * them, else below, wherever it is clear of other pins and names and, with the country in front, can all be read. A
   * small country with no such place goes unnamed.
   */
  function letter() {
    names = [];
    const byCountry = Object.groupBy(plan.pins.filter(({ at }) => at), ({ country }) => /** @type {string} */ (country));
    for (const [name, pins = []] of Object.entries(byCountry).sort(([a], [b]) => plan.shares[b] - plan.shares[a])) {
      const spots = pins.map(({ at }) => /** @type {Vector} */ (at)), middle = normal(sum(spots)), known = plan.countries.find((country) => country.name === name);
      const others = plan.pins.flatMap(({ at, country }) => (at && country !== name ? [at] : []));
      // (Judged as the globe opens, or with the country in front if it is round the back then.)
      const facing = view(plan.axis, known && seen(view(plan.axis, plan.open), middle)[2] < 0.3 ? known.at : plan.open);
      const sides = beside(name, spots, Boolean(known)).map((letters) => ({ letters, ...judged(letters, others, facing) }));
      const free = sides.filter(({ clear }) => clear), best = free.find(({ worst }) => worst > 0.3) ?? (free.length ? free : known ? sides : []).toSorted((a, b) => b.worst - a.worst)[0];
      if (best) names.push({ name, middle, letters: best.letters, picture: pictured(best.letters) });
    }
  }
  /** A country's lettering at each place it could stand: east of its pins, west, below. A labelled country's share has a line of its own, large. */
  function beside(/** @type {string} */ name, /** @type {Vector[]} */ spots, /** @type {boolean} */ known) {
    const share = plan.shares[name], figure = percent(share, 0.05), base = known ? size : CARD ? size : Math.max(11.5, size * 0.84);
    const lines = known ? [{ text: name.toUpperCase(), size: base, space: 0.13, weight: 640 }, { text: figure, size: base * 2.5, space: 0, weight: 560 }] : [{ text: `${name.toUpperCase()} ${figure}`, size: base, space: 0.1, weight: 640 }];
    const [a, b] = sum(spots), lon = Math.atan2(b, a), lats = spots.map(([, , z]) => Math.asin(z)), lowest = Math.min(...lats), between = (lowest + Math.max(...lats)) / 2, scale = R * LIFT, gap = 9 + (R * LONG) / 2;
    // (How far east of the middle each pin is, along its parallel.)
    const east = spots.map(([px, py, pz]) => {
      const off = Math.atan2(py, px) - lon;
      return Math.atan2(Math.sin(off), Math.cos(off)) * Math.cos(Math.asin(pz));
    });
    return /** @type {const} */ (["east", "west", "below"]).map((side) => lines.flatMap(({ text, size, space, weight }, line) => {
      const lat = (side === "below" ? lowest - (gap + base + 5) / scale : between) + (line ? -0.72 * size - 4 : 5) / scale, font = `${weight} ${size}px Archivo, sans-serif`;
      context.font = font;
      const widths = [...text].map((letter) => context.measureText(letter).width + space * size), long = widths.reduce((all, w) => all + w, 0), around = scale * Math.cos(lat);
      let from = side === "east" ? Math.max(...east) * scale + gap : side === "west" ? Math.min(...east) * scale - gap - long : -long / 2;
      return [...text].map((letter, i) => {
        const at = lon + (from + widths[i] / 2) / around, [s, c] = [Math.sin(at), Math.cos(at)];
        from += widths[i];
        return /** @type {Letter} */ ({ letter, font, size, at: [Math.cos(lat) * c, Math.cos(lat) * s, Math.sin(lat)], east: [-s, c, 0], north: [-Math.sin(lat) * c, -Math.sin(lat) * s, Math.cos(lat)] });
      });
    }));
  }
  /** Whether a lettering is clear of the other countries' pins and names, and how far toward the reader its worst letter is, -1 if one is off the screen. */
  function judged(/** @type {Letter[]} */ letters, /** @type {Vector[]} */ others, /** @type {Vector[]} */ facing) {
    const worst = Math.min(...letters.map(({ at, size }) => {
      const [a, , z] = seen(facing, at), middle = x + a * R * LIFT, half = size * 0.35;
      return middle - half > 12 && middle + half < width - covered ? z : -1;
    }));
    const clear = letters.every(({ at, size }) => {
      const near = (/** @type {Vector} */ v, /** @type {number} */ px) => dot(at, v) > Math.cos((size * 0.55 + px) / R);
      return !others.some((pin) => near(pin, HEAD * R + 4 + LONG * R * 0.35)) && !names.some((name) => name.letters.some((other) => near(other.at, other.size * 0.55)));
    });
    return { worst, clear };
  }
  /** A name's letters drawn once, a row of halos over a row of fills: turning the globe then moves pictures, where drawing slanted letters anew cost a phone half its frames. */
  function pictured(/** @type {Letter[]} */ letters) {
    const picture = document.createElement("canvas"), pen = /** @type {CanvasRenderingContext2D} */ (picture.getContext("2d")), scale = devicePixelRatio * FINE, tall = Math.max(...letters.map(({ size }) => size)) * CELL;
    picture.width = Math.ceil(letters.reduce((all, { size }) => all + size * CELL, 0) * scale);
    picture.height = Math.ceil(tall * 2 * scale);
    pen.scale(scale, scale);
    Object.assign(pen, { fillStyle: inks.chalk, strokeStyle: inks.sea, lineJoin: "round", textAlign: "center" });
    let from = 0;
    for (const { letter, font, size } of letters) {
      const middle = from + (size * CELL) / 2;
      pen.font = font;
      pen.lineWidth = size * 0.11;
      pen.strokeText(letter, middle, size * 1.1);
      pen.fillText(letter, middle, size * 1.1 + tall);
      from += size * CELL;
    }
    return picture;
  }
  /** The names in sight, fading as they near the rim, and at the foot the country that isn't. */
  function drawNames(/** @type {Vector[]} */ facing) {
    const density = devicePixelRatio, away = new Set(plan.countries.keys());
    for (const { name, middle, letters, picture } of names) {
      const at = letters.map((letter) => seen(facing, letter.at)), shown = Math.min(1, Math.max(0, (Math.min(seen(facing, middle)[2] - 0.1, ...at.map(([, , z]) => z)) - 0.12) / 0.15));
      const known = plan.countries.findIndex((country) => country.name === name), inside = at.every(([a]) => x + a * R * LIFT > 0 && x + a * R * LIFT < width - covered);
      if (shown > 0.5 && inside) away.delete(known);
      // (A small country's name gives way to the labels at the foot.)
      if (!shown || (known < 0 && (!inside || at.some(([, b]) => y - b * R * LIFT > height - size * 6)))) continue;
      context.globalAlpha = shown;
      for (const row of [0, picture.height / 2]) {
        let from = 0;
        letters.forEach((letter, i) => {
          const east = seen(facing, letter.east), north = seen(facing, letter.north), side = letter.size * CELL, scale = density * FINE;
          context.setTransform(density * east[0], -density * east[1], -density * north[0], density * north[1], density * (x + at[i][0] * R * LIFT), density * (y - at[i][1] * R * LIFT));
          context.drawImage(picture, from * scale, row, side * scale, side * scale, -side / 2, -letter.size * 1.1, side, side);
          from += side;
        });
      }
    }
    context.globalAlpha = 1;
    context.setTransform(density, 0, 0, density, 0, 0);
    // (The country at the foot stays there until it comes into sight; then the nearest one out of sight takes its place.)
    if (!away.has(next)) next = [...away].sort((a, b) => Math.abs(way(a)) - Math.abs(way(b)))[0] ?? -1;
    plan.countries.forEach((_, i) => {
      const label = /** @type {HTMLElement} */ (labels.children[i]), side = i !== next ? "" : way(i) < 0 ? "left" : "right";
      if (label.dataset.side === side) return;
      if (!side && label === document.activeElement) canvas.focus({ preventScroll: true });
      label.dataset.side = side;
    });
  }
  /** The shorter way round to a labelled country; for one almost opposite, the side its label is on. */
  function way(/** @type {number} */ i) {
    const off = plan.countries[i].at - turn, by = Math.atan2(Math.sin(off), Math.cos(off)), side = i ? 1 : -1;
    return Math.abs(by) > 2.4 && Math.sign(by) !== side ? by + side * 2 * Math.PI : by;
  }

  // ── A frame ──

  function paint() {
    if (!R || !width) return;
    const facing = view(plan.axis, turn), r = HEAD * R;
    drawn = plan.pins.flatMap(({ at }, i) => {
      if (!at) return [];
      const [a, b, z] = seen(facing, at), long = 1 + LONG * (fresh?.pins.has(i) ? fresh.risen : 1);
      return [/** @type {import("./earth.js").Pin} */ ({ i, foot: [x + a * R, y - b * R], head: [x + a * R * long, y - b * R * long], z })];
    }).sort((a, b) => a.z - b.z);
    const front = drawn.filter(({ z }) => z > 0), marked = picked < 0 && fresh ? [...fresh.pins][0] : picked, read = front.find(({ i }) => i === marked);
    context.clearRect(0, 0, width, height);
    // (Of the pins behind, only those whose heads stand out past the rim.)
    drawPins(context, drawn.filter(({ z, head }) => z <= 0 && Math.hypot(head[0] - x, head[1] - y) > R - r), r, inks);
    drawWorld(context, world, facing, [x, y, R], inks, lit);
    drawNames(facing);
    drawPins(context, front, r, inks, [x, y, R]);
    if (read) drawMarked(context, read, r, inks);
    // (Its focus ring is round, like it.)
    if (canvas.matches(":focus-visible")) {
      context.beginPath();
      context.arc(x, y, R - 5, 0, 7);
      context.strokeStyle = inks.chalk;
      context.lineWidth = 3;
      context.stroke();
    }
  }
  let queued = 0;
  const later = () => void (queued ||= requestAnimationFrame(() => ((queued = 0), paint())));
  /** Says what a pin is, or the pin being read, or the block just found; the period can be chosen only beside the first. */
  function say() {
    const { name = "", height = 0 } = blocks[picked] ?? {}, note = name ? `${name}, ${plan.pins[picked].city}: ${height ? `block ${count(height)}` : "some of its blocks"}` : fresh?.note;
    status.textContent = note ?? sentence;
    if (choice) choice.hidden = !blocks.length || note !== undefined;
  }

  // ── Turned by a finger sideways (up and down is the page's), a trackpad, the arrow keys or a label; a tap reads a pin ──

  let moving = 0;
  /** A movement of its own, one at a time: `step` puts the globe where it is at a frame's time and says whether it goes on. */
  function move(/** @type {(now: number) => boolean} */ step) {
    cancelAnimationFrame(moving);
    const frame = (/** @type {number} */ now) => {
      moving = step(now) ? requestAnimationFrame(frame) : 0;
      paint();
    };
    moving = requestAnimationFrame(frame);
  }
  function stop() {
    cancelAnimationFrame(moving);
    moving = 0;
  }
  function turnTo(/** @type {number} */ to) {
    stop();
    if (picked >= 0) {
      picked = -1;
      say();
    }
    turn = to;
    later();
  }
  function face(/** @type {number} */ country) {
    const to = turn + way(country);
    turnTo(reduced() ? to : turn);
    if (reduced()) return;
    const path = spring({ from: turn, to, duration: 650, rest: 0.0005 }), start = performance.now();
    move((now) => {
      const done = path.done(now - start);
      turn = done ? to : path.at(now - start);
      return !done;
    });
  }
  let down = /** @type {{ x: number, turn: number, moved: boolean, caught: boolean } | undefined} */ (undefined);
  const speed = velocityTracker();
  stage.addEventListener("pointerdown", (event) => {
    // (One finger turns it: a second one is ignored here and below.)
    if (!event.isPrimary || /** @type {Element} */ (event.target).closest("button, a")) return;
    down = { x: event.clientX, turn, moved: false, caught: moving > 0 };
    stop();
    speed.reset();
    stage.setPointerCapture(event.pointerId);
  });
  stage.addEventListener("pointermove", (event) => {
    if (!down || !event.isPrimary) return;
    const by = event.clientX - down.x;
    speed.add(event.timeStamp, event.clientX);
    if ((down.moved ||= Math.abs(by) >= SLACK)) turnTo(down.turn - by / R);
  });
  stage.addEventListener("pointerup", (event) => {
    if (!event.isPrimary) return;
    const velocity = speed.velocity(event.timeStamp);
    // (A tap that caught a flick only stops it. A finger's flick glides on; a mouse's or a pen's drag stops where it is let go.)
    if (down && !down.moved && !down.caught) read(event);
    else if (down?.moved && event.pointerType === "touch" && Math.abs(velocity) >= FLICK_LEAST && !reduced()) {
      const flick = thrown({ velocity, rate: FLICK_RATE });
      move((now) => ((turn -= flick.step(now) / R), !flick.done));
    }
    down = undefined;
  });
  stage.addEventListener("pointercancel", (event) => event.isPrimary && (down = undefined));
  stage.addEventListener("wheel", (event) => {
    if (Math.abs(event.deltaX) <= Math.abs(event.deltaY)) return;
    event.preventDefault();
    turnTo(turn + event.deltaX / R);
  }, { passive: false });
  canvas.addEventListener("keydown", (event) => {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    turnTo(turn + (event.key === "ArrowLeft" ? -0.2 : 0.2));
  });
  for (const type of ["focus", "blur"]) canvas.addEventListener(type, later);
  /** Reads the pin nearest a tap, the front one of two as near; none, if it was on none. */
  function read(/** @type {PointerEvent} */ { clientX, clientY }) {
    const box = stage.getBoundingClientRect();
    let nearest = REACH;
    picked = -1;
    for (const { i, z, head } of drawn) {
      const off = Math.hypot(head[0] - clientX + box.left, head[1] - clientY + box.top);
      if (z > 0 && off <= nearest) [nearest, picked] = [off, i];
    }
    say();
    later();
  }

  onInks(() => {
    letter();
    paint();
  });
  new ResizeObserver(fit).observe(stage);

  let hush = 0;
  /** Raises the pins just found from the ground, and speaks of them for a while. */
  function raise(/** @type {Found} */ found) {
    const news = (fresh = { ...found, risen: reduced() ? 1 : 0 }), start = performance.now();
    const rise = () => {
      news.risen = Math.max(news.risen, 1 - (1 - Math.min(1, (performance.now() - start) / 700)) ** 3);
      paint();
      if (news.risen < 1 && fresh === news) requestAnimationFrame(rise);
    };
    requestAnimationFrame(rise);
    hush = setTimeout(() => {
      fresh = undefined;
      say();
      later();
    }, NEWS);
  }
  /** The labels at the foot, kept when only their numbers change, so one being pressed or focused isn't lost. */
  function label(/** @type {string} */ unplaced, /** @type {boolean} */ same) {
    const made = document.createElement("div");
    made.innerHTML = plan.countries.map(({ name, share }) => `<button type="button" class="label" data-side="" aria-label="${percent(share)}, ${name}: turn the globe to it"><b>${percent(share)}</b><span>${name}${ARROW}</span></button>`).join("") + unplaced;
    if (same) {
      [...made.children].forEach((now, i) => {
        const label = labels.children[i];
        /** @type {Element} */ (label.firstElementChild).textContent = /** @type {Element} */ (now.firstElementChild).textContent;
        if (now.ariaLabel) label.ariaLabel = now.ariaLabel;
      });
      return;
    }
    labels.replaceChildren(...made.children);
    next = -1;
    plan.countries.forEach((_, i) => labels.children[i].addEventListener("click", () => face(i)));
  }
  return {
    radius: () => R,
    /** Says a line until the next pins, or a touch. */
    tell(/** @type {string} */ line) {
      status.textContent = line;
    },
    /**
     * New pins, one for each of `of`, and the sentence that says what one is. With `keep` the globe stays as the reader
     * turned it and on the pin being read; `found` are pins to raise.
     * @param {Plan} to @param {Pinned[]} of @param {string} line @param {string} unplaced the label of the share with no place
     * @param {{ keep?: boolean, found?: Found }} [how]
     */
    fill(to, of, line, unplaced, { keep = false, found } = {}) {
      const was = blocks[picked]?.height, listed = (/** @type {Plan} */ { countries }) => countries.map(({ name }) => name).join(), same = keep && listed(to) === listed(plan);
      if (!keep) {
        stop();
        turn = to.open;
      }
      plan = to;
      blocks = of;
      sentence = line;
      lit = [...new Set(plan.pins.flatMap(({ country }) => country ?? []))];
      picked = !keep ? -1 : was ? of.findIndex(({ height }) => height === was) : picked;
      label(unplaced, same);
      clearTimeout(hush);
      fresh = undefined;
      // (Not over a period being chosen.)
      if (found && (!choice || document.activeElement !== choice)) raise(found);
      say();
      // (One more pin doesn't change the globe's size, which would move everything on it by a pixel.)
      if (same && R) {
        letter();
        paint();
      } else fit();
    },
  };
}
