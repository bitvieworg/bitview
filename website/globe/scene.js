// @ts-check
// The large Earth: a pin for each hundredth of the blocks, over the country whose pools found them, with each
// country's name and share lettered on it; turned by a finger, a trackpad or the arrow keys, and pressed for what is known.
// What it can't show where it is now, a country round the back and what has no country, stands at its foot, in two spots that
// never move. Under them the line of years: between two of them the pins of the one sink as those of the other rise.
import { FLICK_LEAST, FLICK_RATE, spring, thrown, velocityTracker } from "/modules/bitview-motion/physics.js";
import { reduced } from "/modules/bitview-motion/reduced.js";
import { lacquerOf, paint as tint } from "./colours.js";
import { AXIS, GOLDEN, HEAD, LONG, bearing, dot, footOf, normal, seen, sum, view } from "./earth.js";
import { grown, inks } from "./inks.js";
import { drawEarth, drawOutline, drawPins, drawShade } from "./light.js";
import { APART, outlineOf } from "./pins.js";
import { OTHERS, REST, percent } from "./words.js";

/** @typedef {import("./earth.js").Vector} Vector */
/** `pins`: how many each country has; `countries`: those with a label, the largest first, `at` how far round; `shares`: every country's; `left`: what the labelled leave, `among`: whose countries' colours are known from other pictures. @typedef {{ pins: Record<string, number>, countries: { name: string, share: number, at: number }[], shares: Record<string, number>, left: number, among: string[] }} Plan */
/** @typedef {{ name: string, k: number, at: Vector }} Spot  where a country's k-th pin stands */
/** A name on the globe, letter by letter: each with its middle on the sphere, and the directions east and north there. */
/** @typedef {{ letter: string, font: string, size: number, at: Vector, east: Vector, north: Vector }} Letter */

/** Signs on a label: a turn that way, pointing right until its label turns it; and more to read. */
const ARROW = `<svg viewBox="0 0 30 30" aria-hidden="true"><circle cx="15" cy="15" r="13.5"/><path d="M8 15H22M16 9L22 15L16 21"/></svg>`;
export const MORE = `<svg viewBox="0 0 30 30" aria-hidden="true"><circle cx="15" cy="15" r="13.5"/><path d="M15 13.5V22M15 8V9"/></svg>`;
/** The second one on the globe itself, as a letter of a name. */
const SIGN = "ⓘ";
/** Nearer the rim than this a pin sinks into the ground: at its full length it would stand in the sky, over no land (12-23, five readers of six). */
const LOW = 0.3;
/** And here it is gone: its head alone would hang over the rim. (It sinks the same way near the line of years: none stands on that.) */
const RIM = 0.1;
/** Names lie half a pin's length above the ground. */
const LIFT = 1 + LONG / 2;
/** Each letter has a square of CELL times its size in its name's picture, drawn FINE times as fine as the screen. */
const CELL = 1.5, FINE = 1.5;
/** A finger's reach round a pin or a letter, and how far it moves before it turns the globe instead (px). */
const REACH = 24, SLACK = 5;
/** The room a name on the globe keeps to the screen's sides and to the labels (px); with less, on a turn, it fades. */
const CLEAR = 12;
/** The part of the way between two years one pin takes to rise. */
const RISE = 0.4;
/** Room over the stage for the air at the globe's rim (px; the canvas's own `top` in the styles). */
const SKY = 24;
/** How far past a country in front the globe is turned at most, so that its pins stand at the left and its name has the sea at their right. */
const PAST = 0.2;
/** How close the heads of a bunch lie: the square root of a pin's place in it, times this many heads' radii, is how far out it is. */
const CLOSE = 1.5;

/** The page's share card (scripts/home.mjs sets data-card): its names are read in a feed at half their size, and there's nothing to press. */
export const CARD = document.documentElement.hasAttribute("data-card");

/** @param {HTMLElement} scene @param {import("./light.js").Surface} earth @param {{ moved: (at: number) => void, slid: (t: number) => void, asked: (country: string) => void }} tell */
export function globe(scene, earth, tell) {
  const find = (/** @type {string} */ selector) => /** @type {HTMLElement} */ (scene.querySelector(selector));
  const stage = find(".stage"), canvas = /** @type {HTMLCanvasElement} */ (find("canvas")), context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext("2d")), labels = find(".labels"), years = find(".years");
  /** Every year's plan, then the past week's. */
  let plans = /** @type {Plan[]} */ ([]);
  /** @type {Plan} */
  let plan = { pins: {}, countries: [], shares: {}, left: 0, among: [] };
  let stands = /** @type {Record<string, Vector[]>} */ ({}), spots = /** @type {Spot[]} */ ([]);
  const outlines = /** @type {Record<string, Vector[]>} */ ({});
  /** Where a country's bunch has its foot, and east and north there. */
  const bunches = /** @type {Record<string, { middle: Vector, east: Vector, north: Vector, wide: number }>} */ ({});
  let opened = false, open = 0, turn = 0, t = 0, at = -1;
  // Its size and place in the stage, and where it begins to darken toward its foot; how much of the right side a camera covers; the size of its names, and how far down there is room for them: to the labels; and where the line of years begins.
  let aside = false, width = 0, height = 0, R = 0, x = 0, y = 0, covered = 0, size = 14, floor = 0, base = 0, shade = 0, over = earth.light.over;
  let drawn = /** @type {(import("./light.js").Pin & { name: string })[]} */ ([]);

  // ── Its size ──

  /** The largest globe that shows every pin in sight as it opens and has room, between the land of each country with a label and the labels at its foot, for that country's name and share. Beside words it runs off the far edge. */
  function fit() {
    const box = stage.getBoundingClientRect(), density = devicePixelRatio;
    aside = box.x > 1;
    [width, height] = [box.width, box.height + SKY];
    canvas.width = 0; // (as in `sized`)
    canvas.width = width * density;
    canvas.height = height * density;
    context.setTransform(density, 0, 0, density, 0, 0);
    covered = parseFloat(getComputedStyle(scene).paddingRight);
    const opening = view(AXIS, open), all = spots.map(({ at }) => seen(opening, at));
    // (A turn doesn't change a height: the lowest land of the countries with a label, whichever is in front.)
    const top = all.reduce((most, [, b]) => Math.max(most, b * (1 + LONG * Math.min(1, Math.sqrt(1 - b * b) / LOW))), 0.8) + HEAD;
    const low = Object.values(outlines).flat().reduce((least, v) => Math.min(least, seen(opening, v)[1]), 1);
    // (Two labels are 25 letters' heights wide, and one is 4.2 high; a very small window has none. A name on the globe with its share is 3.1 high and 7 px, 9 under its coast, and as it's written on a slant its end is some 12 px lower: `beside`. The room is a few pixels more than that, or a fraction of one would decide where it stands.)
    const under = years.offsetHeight, least = CARD ? 32 : Math.min(14, Math.max(12, width * 0.034)), room = labels.offsetHeight && !aside ? 4.2 : 0, tall = () => (room ? size * (room + 3.1) + 40 + CLEAR : 20) + under;
    for (R = Math.round(Math.max(width * 0.62, height / 1.5)); R > 60; R--) {
      size = Math.max(Math.min(R * 0.042, (width - 50) / 25), least);
      x = aside ? Math.max(R * (1.02 + LONG), width / 2) : width / 2;
      y = R * Math.max(1, top) + (aside ? Math.min(24, height * 0.04) : 6) + SKY;
      if (y + R * 0.03 <= height && y - low * R + tall() <= height) break;
    }
    // The labels stay on the globe, where chalk can be read: at its foot, or higher where it narrows under them.
    const reach = Math.min(R * 0.8, width / 2, size * 12.5 + 23), foot = Math.min(height - under, y + Math.sqrt(R * R - reach * reach) + 12);
    const far = Math.max(Math.abs(foot - 14 - y), Math.abs(foot - 14 - size * room - y)), half = Math.sqrt(Math.max(0, R * R - far * far)), [left, end] = [x - half + 18, width - x - half + 18];
    stage.style.setProperty("--name", `${size / grown}px`);
    // (Beside words they stand in the words' half, and the styles place them.)
    labels.style.bottom = aside ? "" : `${height - foot}px`;
    labels.style.paddingLeft = !aside && left > covered ? `${left}px` : "";
    labels.style.paddingRight = !aside && end > covered ? `${end}px` : "";
    // (Beside words so does the line of years: at its height the globe may be narrower still. Under them the globe ends on both sides of it, and it stands on a strip of sea.)
    const chord = Math.sqrt(Math.max(0, R * R - (height - under / 2 - y) ** 2)), narrow = x - chord + 30 > covered + 14;
    years.style.paddingLeft = aside && narrow ? `${x - chord + 30}px` : "";
    years.toggleAttribute("data-strip", !aside && narrow);
    // (As it opens, the country with the most blocks of the past week is in front.)
    if (!opened && plan.countries[0]) [opened, open] = [true, (turn = facingOf(plan.countries[0]))];
    shade = foot - size * room;
    // (One row of labels over their 12 px. Not as high as they are just now: with every country out of sight they stand in two.)
    floor = foot - (room && size * room + 12);
    base = height - under;
    over = earth.footed(shade, [x, y, R]);
    letter();
    paint();
  }

  // ── Its names ──

  let names = /** @type {{ name: string, middle: Vector, letters: Letter[], picture: HTMLCanvasElement }[]} */ ([]);
  /**
   * Sets each country's name and share on the globe as an atlas does, along the parallel: beside its land, east, west or
   * below, as near to its middle as can be, better over the sea than over land, wherever it is clear of other countries'
   * pins and names and, with the country in front, can all be read. The small ones have no name: their pins are counted with the others.
   * (Judged by all its places, whatever the year, so that the name stands still while the years go by.)
   */
  function letter() {
    names = [];
    for (const country of plan.countries) {
      const { name } = country, own = stands[name], middle = normal(sum(own));
      const others = Object.keys(stands).flatMap((other) => (other === name ? [] : [...stands[other], ...(outlines[other] ?? [])]));
      // (Judged as the globe opens, or with the country in front if it is round the back then.)
      const facing = view(AXIS, seen(view(AXIS, open), middle)[2] < 0.3 ? facingOf(country) : open);
      const sides = beside(name, outlines[name]).map((letters) => {
        const away = Math.acos(Math.min(1, dot(normal(sum(letters.map(({ at }) => at))), middle)));
        return { letters, worst: worst(letters, facing), off: away + (3 * letters.filter(dry).length) / letters.length };
      });
      const best = sides.filter(({ worst }) => worst > 0.3).sort((a, b) => a.off - b.off).find(({ letters }) => clear(letters, others)) ?? sides.toSorted((a, b) => b.worst - a.worst)[0];
      if (best) names.push({ name, middle, letters: best.letters, picture: pictured(best.letters) });
    }
  }
  /** A country's lettering at each place it could stand. A labelled country's share has a line of its own, large, and a name of two words may take two. */
  function beside(/** @type {string} */ name, /** @type {Vector[]} */ spots) {
    const figure = percent(plan.shares[name], 0.05), base = size, text = (/** @type {string} */ text) => ({ text, size: base, tall: base * 1.3, space: 0.01, weight: 640 });
    const share = { text: figure, size: base * 2.5, tall: base * 2.5 * 0.72 + 7, space: 0, weight: 560 }, words = name;
    const blocks = [...new Set([[words], words.split(" ")].map((parts) => parts.join("\n")))].map((parts) => [...(CARD ? parts : `${parts} ${SIGN}`).split("\n").map(text), share]);
    const [a, b] = sum(spots), lon = Math.atan2(b, a), scale = R * LIFT, gap = HEAD * R + 9;
    // (How far east of the middle and how far north its land goes, along each parallel.)
    const own = spots.map(([px, py, pz]) => {
      const off = Math.atan2(py, px) - lon, lat = Math.asin(pz);
      return { lat, east: Math.atan2(Math.sin(off), Math.cos(off)) * Math.cos(lat) };
    }), lowest = Math.min(...own.map(({ lat }) => lat)), highest = Math.max(...own.map(({ lat }) => lat));
    return blocks.flatMap((lines) => {
      const widths = lines.map(({ text, size, space, weight }) => {
        context.font = `${weight} ${size}px Archivo, sans-serif`;
        return [...text].map((letter) => (letter === SIGN ? 1.25 * size : context.measureText(letter).width + space * size));
      }), wide = Math.max(...widths.map((line) => line.reduce((all, w) => all + w, 0))), tall = lines.reduce((all, line) => all + line.tall, 0);
      /** Its lines from a height down, their left ends so far east of the country's middle. */
      const set = (/** @type {number} */ top, /** @type {number} */ left) => {
        let down = 0;
        return lines.flatMap(({ text, size, tall, weight }, line) => {
          down += tall;
          const lat = top - down / scale, around = scale * Math.cos(lat), font = `${weight} ${size}px Archivo, sans-serif`;
          let from = left * scale;
          return [...text].map((letter, i) => {
            const at = lon + (from + widths[line][i] / 2) / around, [s, c] = [Math.sin(at), Math.cos(at)];
            from += widths[line][i];
            return /** @type {Letter} */ ({ letter, font, size, at: [Math.cos(lat) * c, Math.cos(lat) * s, Math.sin(lat)], east: [-s, c, 0], north: [-Math.sin(lat) * c, -Math.sin(lat) * s, Math.cos(lat)] });
          });
        });
      };
      const spread = (/** @type {number} */ from, /** @type {number} */ to) => Array.from({ length: 9 }, (_, i) => from + ((to - from) * i) / 8);
      // (Beside the land that is as high as the letters are, or under the land they are as wide as: a coast that draws back takes the name in.)
      const sides = spread(lowest + tall / 2 / scale, highest).flatMap((top) => {
        const level = own.filter(({ lat }) => lat < top + gap / scale && lat > top - (tall + gap) / scale).map(({ east }) => east);
        return level.length ? [set(top, Math.max(...level) + gap / scale), set(top, Math.min(...level) - (gap + wide) / scale)] : [];
      });
      const below = spread(-0.3, 0.3 - wide / scale).flatMap((left) => {
        const over = own.filter(({ east }) => east > left - gap / scale && east < left + (wide + gap) / scale).map(({ lat }) => lat);
        return over.length ? [set(Math.min(...over) - 9 / scale, left)] : [];
      });
      return [...sides, ...below];
    });
  }
  /** Whether a letter touches land, in its middle or at a corner. */
  const dry = (/** @type {Letter} */ { at, east, north, size }) => [[0, 0], [-1, 0], [1, 0], [-1, 1.6], [1, 1.6]].some(([right, up]) => earth.land(normal(sum([at, ...[east, north].map((way, i) => /** @type {Vector} */ (way.map((n) => (n * [right, up][i] * size * 0.45) / R)))]))));
  /** How much room is left between a letter, seen at a spot, and the nearest of the screen's sides and the labels at its foot (px). */
  const room = (/** @type {Letter} */ { size }, /** @type {Vector} */ [a, b]) => Math.min(width / 2 - covered / 2 - Math.abs(x + a * R * LIFT - (width - covered) / 2) - size * 0.35, floor - y + b * R * LIFT);
  /** How far toward the reader a lettering's worst letter is, -1 if one has too little room. */
  const worst = (/** @type {Letter[]} */ letters, /** @type {Vector[]} */ facing) => Math.min(...letters.map((letter) => {
    const spot = seen(facing, letter.at);
    return room(letter, spot) > CLEAR ? spot[2] : -1;
  }));
  /** Whether it is clear of the other countries' pins and names. */
  const clear = (/** @type {Letter[]} */ letters, /** @type {Vector[]} */ others) => letters.every(({ at, size }) => {
    const near = (/** @type {Vector} */ v, /** @type {number} */ px) => dot(at, v) > Math.cos((size * 0.55 + px) / R);
    return dot(at, APART.at) < APART.near && !others.some((pin) => near(pin, HEAD * R + 4 + LONG * R * 0.35)) && !names.some((name) => name.letters.some((other) => near(other.at, other.size * 0.55)));
  });
  /** A name's letters drawn once, a row of halos over a row of fills: turning the globe then moves pictures, where drawing slanted letters anew cost a phone half its frames. */
  function pictured(/** @type {Letter[]} */ letters) {
    const picture = document.createElement("canvas"), pen = /** @type {CanvasRenderingContext2D} */ (picture.getContext("2d")), scale = devicePixelRatio * FINE, tall = Math.max(...letters.map(({ size }) => size)) * CELL;
    picture.width = Math.ceil(letters.reduce((all, { size }) => all + size * CELL, 0) * scale);
    picture.height = Math.ceil(tall * 2 * scale);
    pen.scale(scale, scale);
    Object.assign(pen, { fillStyle: inks.chalk, textAlign: "center" });
    let from = 0;
    for (const { letter, font, size } of letters) {
      const middle = from + (size * CELL) / 2;
      pen.font = font;
      // (A soft dark round it, so chalk reads on pale land too.)
      Object.assign(pen, { shadowColor: inks.halo, shadowBlur: size * 0.3 * scale });
      for (let i = 0; i < 3; i++) write(pen, letter, middle, size * 1.1, size);
      pen.shadowColor = "transparent";
      write(pen, letter, middle, size * 1.1 + tall, size);
      from += size * CELL;
    }
    return picture;
  }
  /** One letter; the sign for more is drawn: no font of ours has it. */
  function write(/** @type {CanvasRenderingContext2D} */ pen, /** @type {string} */ letter, /** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ size) {
    if (letter !== SIGN) return pen.fillText(letter, x, y);
    const middle = y - size * 0.36;
    Object.assign(pen, { strokeStyle: inks.chalk, lineWidth: size * 0.11, lineCap: "round" });
    pen.beginPath();
    pen.arc(x, middle, size * 0.55, 0, 7);
    pen.moveTo(x, middle - size * 0.03);
    pen.lineTo(x, middle + size * 0.26);
    pen.moveTo(x, middle - size * 0.28);
    pen.lineTo(x, middle - size * 0.26);
    pen.stroke();
  }
  /** The names in sight, fading as they near the rim, the screen's sides or the labels, and at the foot, once its name is gone, the country that isn't. */
  function drawNames(/** @type {Vector[]} */ facing) {
    const density = devicePixelRatio, away = new Set(plan.countries.keys());
    for (const { name, middle, letters, picture } of names) {
      const at = letters.map((letter) => seen(facing, letter.at)), near = (Math.min(seen(facing, middle)[2] - 0.1, ...at.map(([, , z]) => z)) - 0.12) / 0.15;
      const shown = Math.min(1, near, Math.min(...letters.map((letter, i) => room(letter, at[i]))) / CLEAR);
      if (shown <= 0) continue;
      away.delete(plan.countries.findIndex((country) => country.name === name));
      context.globalAlpha = shown;
      for (const row of [0, picture.height / 2]) {
        let from = 0;
        letters.forEach((letter, n) => {
          const east = seen(facing, letter.east), north = seen(facing, letter.north), side = letter.size * CELL, scale = density * FINE;
          context.setTransform(density * east[0], -density * east[1], -density * north[0], density * north[1], density * (x + at[n][0] * R * LIFT), density * (y - at[n][1] * R * LIFT));
          context.drawImage(picture, from * scale, row, side * scale, side * scale, -side / 2, -letter.size * 1.1, side, side);
          from += side;
        });
      }
    }
    context.globalAlpha = 1;
    context.setTransform(density, 0, 0, density, 0, 0);
    plan.countries.forEach((country, i) => {
      const label = /** @type {HTMLElement} */ (labels.children[i]), side = !away.has(i) ? "" : way(country) < 0 ? "left" : "right";
      if (label.dataset.side === side) return;
      if (!side && label === document.activeElement) canvas.focus({ preventScroll: true });
      label.dataset.side = side;
    });
  }
  /** The turn that has a labelled country in front: past it as far as its pins stay on the screen. */
  function facingOf(/** @type {{ name: string, at: number }} */ { name, at }) {
    let past = PAST;
    for (; past > 0; past -= 0.02) {
      const facing = view(AXIS, at + past);
      if (stands[name].every((pin) => x + seen(facing, pin)[0] * R * (1 + LONG) > 20)) break;
    }
    return at + past;
  }
  /** The shorter way round to a country; for one almost opposite, the side its label is on. */
  function way(/** @type {{ name: string, at: number }} */ country) {
    const off = facingOf(country) - turn, by = Math.atan2(Math.sin(off), Math.cos(off)), side = country === plan.countries[0] ? -1 : 1;
    return Math.abs(by) > 2.4 && Math.sign(by) !== side ? by + side * 2 * Math.PI : by;
  }

  // ── A frame ──

  function paint() {
    if (!R || !width) return;
    const facing = view(AXIS, turn), r = HEAD * R, before = plans[Math.floor(t)], after = plans[Math.ceil(t)], part = t % 1;
    drawn = [];
    for (const { name, k } of spots) {
      // How far it has risen: all the way at a year that has it, and between two years each pin in its turn.
      const [a, b] = [before.pins[name] ?? 0, after.pins[name] ?? 0], [low, high] = a < b ? [a, b] : [b, a], gone = a < b ? part : 1 - part;
      const up = k < low ? 1 : k >= high ? 0 : Math.min(1, Math.max(0, (gone * (1 + RISE) - (k - low) / (high - low)) / RISE));
      if (!up) continue;
      // From one foot (footOf), the heads held close together in a round: a bunch is a country's, and no pin says where in it.
      const { middle, east, north, wide } = bunches[name], foot = seen(facing, middle), stands = up * Math.min(1, foot[2] / LOW, (base - y + foot[1] * R) / (LONG * R)), far = CLOSE * HEAD * Math.sqrt(k) * stands, round = k * GOLDEN;
      if (foot[2] <= RIM || stands <= 0) continue;
      const head = seen(facing, /** @type {Vector} */ (middle.map((n, i) => n * (1 + LONG * stands) + (east[i] * Math.cos(round) * wide + (north[i] * Math.sin(round)) / wide) * far)));
      drawn.push({ name, up, lacquer: lacquerOf(name), foot: [x + foot[0] * R, y - foot[1] * R], head: [x + head[0] * R, y - head[1] * R], z: head[2], stands });
    }
    drawn.sort((a, b) => a.z - b.z);
    context.clearRect(0, 0, width, height);
    drawEarth(context, earth, turn, [x, y, R], height, over);
    drawShade(context, drawn, r);
    drawNames(facing);
    for (const { name } of plan.countries) drawOutline(context, outlines[name].map((v) => {
      const [a, b, z] = seen(facing, v);
      return [x + a * R, y - b * R, z];
    }), inks.chalk, `${inks.halo.replace("rgb", "rgba").replace(")", ", 0.45)")}`);
    drawPins(context, drawn, r, inks.stem);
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
  /** (A globe that turns paints every frame as it is.) */
  const later = () => void (moving || (queued ||= requestAnimationFrame(() => ((queued = 0), paint()))));
  // ── Turned by a finger sideways (up and down is the page's), a trackpad, the arrow keys or a label; a tap opens a country's card ──

  let moving = 0;
  /** Where a turn to a country will end, while it's under way. */
  let aim = /** @type {number | undefined} */ (undefined);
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
    [moving, aim] = [0, undefined];
    // (What it was to paint may have changed for another reason too: the year.)
    later();
  }
  function turnTo(/** @type {number} */ to) {
    stop();
    turn = to;
  }
  function face(/** @type {{ name: string, at: number }} */ country) {
    const to = turn + way(country);
    turnTo(reduced() ? to : turn);
    if (reduced()) return;
    aim = to;
    const path = spring({ from: turn, to, duration: 650, rest: 0.0005 }), start = performance.now();
    move((now) => {
      const done = path.done(now - start);
      turn = done ? to : path.at(now - start);
      if (done) aim = undefined;
      return !done;
    });
  }
  let down = /** @type {{ x: number, turn: number, moved: boolean, caught: boolean } | undefined} */ (undefined);
  const speed = velocityTracker();
  stage.addEventListener("pointerdown", (event) => {
    // (One finger turns it: a second one is ignored here and below.)
    if (!event.isPrimary || /** @type {Element} */ (event.target).closest("button, a, .years")) return;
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
    if (event.key === "Enter") return void (inFront() && tell.asked(inFront()));
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    turnTo(turn + (event.key === "ArrowLeft" ? -0.2 : 0.2));
  });
  for (const type of ["focus", "blur"]) canvas.addEventListener(type, later);
  /** Whether a country's pins can be seen, now or once the turn under way ends, at their full length: on the screen, and not so near the rim or the line of years that they sink. */
  function inSight(/** @type {string} */ name) {
    const [a, b, z] = seen(view(AXIS, aim ?? turn), bunches[name].middle), at = x + a * R;
    return z > LOW && at > 20 && at < width - covered - 20 && base - y + b * R > LONG * R;
  }
  /** The labelled country in sight, if one is. */
  const inFront = () => plan.countries.find((country, i) => /** @type {HTMLElement} */ (labels.children[i]).dataset.side === "" && Math.abs(way(country)) < 1)?.name ?? "";
  /** Opens the card of the country whose pins or name were tapped. */
  function read(/** @type {PointerEvent} */ { clientX, clientY }) {
    const box = canvas.getBoundingClientRect(), [px, py] = [clientX - box.left, clientY - box.top], facing = view(AXIS, turn);
    let nearest = REACH, name = "";
    const reach = (/** @type {number[]} */ [a, b], /** @type {string} */ whose) => {
      const off = Math.hypot(a - px, b - py);
      if (off < nearest) [nearest, name] = [off, whose];
    };
    for (const pin of drawn) reach(pin.head, pin.name);
    for (const { name, letters } of names) for (const letter of letters) {
      const [a, b, z] = seen(facing, letter.at);
      if (z > 0.1) reach([x + a * R * LIFT, y - b * R * LIFT], name);
    }
    if (name) tell.asked(name);
  }

  new ResizeObserver(() => plans.length && fit()).observe(stage);

  let listed = "";
  /** The labels at the foot, kept when only their numbers change, so one being pressed or focused isn't lost. */
  function label() {
    const { countries, left, among } = plan, now = `${countries.map(({ name }) => name)}.${among}`;
    if (now !== listed) {
      labels.innerHTML = countries.map(({ name }) => `<button type="button" class="label" data-side="" style="${tint(lacquerOf(name))}"><b></b><span><em><i>${name}</i></em>${ARROW}</span></button>`).join("") + `<button type="button" class="label rest" style="${tint(lacquerOf(OTHERS))}"><b></b><span><em>${among.map((name) => `<i style="${tint(lacquerOf(name))}"></i>`).join("")}<i>${REST}</i></em>${MORE}</span></button>`;
      listed = now;
      countries.forEach(({ name }, i) => labels.children[i].addEventListener("click", () => face(/** @type {Plan["countries"][0]} */ (plan.countries.find((country) => country.name === name)))));
      /** @type {Element} */ (labels.lastElementChild).addEventListener("click", () => tell.asked(""));
    }
    [...countries.map(({ share }) => share), left].forEach((share, i) => (/** @type {Element} */ (labels.children[i].firstElementChild).textContent = percent(share)));
    /** @type {HTMLElement} */ (labels.lastElementChild).hidden = left < 0.005;
  }
  /** Shows the frame `t` is nearest. */
  function arrive() {
    const to = Math.round(t), slid = at >= 0;
    later();
    if (to === at) return;
    [at, plan] = [to, plans[to]];
    label();
    if (R) letter();
    tell.moved(at);
    // (A year whose countries are all out of sight would look like one without pins: the globe turns to the one with the most. Those with a label, or in a year without any, all that have a pin. Not for a new block: that would turn it under somebody reading.)
    const { countries, pins } = plan, there = countries.length ? countries : Object.keys(pins).filter((name) => pins[name]).sort((a, b) => pins[b] - pins[a]).map((name) => ({ name, at: bearing(AXIS, normal(sum(stands[name]))) }));
    if (slid && there.length && !there.some(({ name }) => inSight(name))) face(there[0]);
  }
  let going = 0;
  const last = () => plans.length - 1;
  return {
    get t() {
      return t;
    },
    /** @param {{ stands: Record<string, Vector[]>, plans: Plan[] }} all the years, then the past week */
    fill(all) {
      const first = !plans.length;
      ({ stands, plans } = all);
      for (const name of new Set(plans.flatMap(({ countries }) => countries.map(({ name }) => name)))) outlines[name] = outlineOf(name);
      for (const [name, places] of Object.entries(stands)) {
        const middle = footOf(places), east = normal([-middle[1], middle[0], 0]);
        const north = /** @type {Vector} */ ([-middle[2] * east[1], middle[2] * east[0], middle[0] * east[1] - middle[1] * east[0]]), land = normal(sum(places));
        const reach = (/** @type {Vector} */ way) => Math.sqrt(places.reduce((all, v) => all + dot(way, v.map((n, i) => n - land[i])) ** 2, 0) / places.length);
        const ratio = Math.sqrt(reach(east) / reach(north));
        bunches[name] = { middle, east, north, wide: Math.min(1.25, Math.max(0.8, ratio || 1)) };
      }
      spots = Object.entries(stands).flatMap(([name, places]) => places.map((at, k) => ({ name, k, at })));
      if (first) t = last();
      at = -1;
      arrive();
      if (first) fit();
    },
    /** Under a finger, or put there. */
    seek(/** @type {number} */ to) {
      cancelAnimationFrame(going);
      t = Math.min(last(), Math.max(0, to));
      arrive();
      tell.slid(t);
    },
    /** Goes on to a frame by itself, from the finger's speed. */
    settle(/** @type {number} */ goal, velocity = 0) {
      if (reduced()) return this.seek(goal);
      cancelAnimationFrame(going);
      const path = spring({ from: t, to: goal, velocity, duration: 420 + Math.min(1600, Math.abs(goal - t) * 170), rest: 0.002 }), start = performance.now();
      const frame = (/** @type {number} */ time) => {
        const done = path.done(time - start);
        t = done ? goal : Math.min(last(), Math.max(0, path.at(time - start)));
        arrive();
        tell.slid(t);
        if (!done) going = requestAnimationFrame(frame);
      };
      going = requestAnimationFrame(frame);
    },
    redraw: fit,
  };
}
