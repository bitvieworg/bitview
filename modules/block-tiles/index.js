// @ts-check
// A block as a wall of its payments: each a tile as large as its share of the block, every two touching, nothing lost between
// them, the first at the bottom, the surface flat at the block's fullness. Two steps. A rough wall is laid as a mason would:
// always on the lowest stretch of the surface, a short course of tiles alike, each about square, looking a little ahead in the
// order for one that fits; where a course lies over two stretches they give a little, so nothing stays open. Then every line
// between tiles moves until each tile has exactly its area. When a few payments change, the wall is kept and only they go or come.

/** Its lines, `x` from the left and `y` from the bottom, in shares of the block's side: line 0 is the wall or the floor, line 1 the
 * other wall or the surface. `left`, `right`, `bottom`, `top`: each tile's lines. `uneven`: how far from square it was when laid.
 * @typedef {{ x: Float64Array, y: Float64Array, left: Int32Array, right: Int32Array, bottom: Int32Array, top: Int32Array, sizes: number[], uneven: number }} Wall */
/** A line of the rough wall that tiles stand on: its height, and how far down and up it may still go.
 * @typedef {{ id: number, y: number, low: number, high: number }} Line */
/** A stretch of the surface: its walls (lines of x), where they are, what it lies on, and whether a wall begins on it, so that
 * nothing below holds it. @typedef {{ l: number, r: number, x0: number, x1: number, on: Line, freeL: boolean, freeR: boolean }} Stretch */

const COURSE = 6; // the most tiles in a course: more make long lines across the block
const ALIKE = 1.2; // the most a course's tiles differ, side by side
const AHEAD = [14, 20, 28]; // how many in the order are looked at for one that fits (while none does, twice as many): the first, then the next when a tile came out long
const LONG = 1.4; // from here on it's long: about 1.5 to 1 for the largest, 4 to 1 for most
const FIT = 0.05; // how good a new one's place must be: the larger it is, the better
const NEAR = 400; // how far from its place in the order a new one is put, at most
const GIVE = 0.3; // the most a line moves for a course, in heights of any tile on it
// What a place costs, beside how far from square its tiles come out:
const STEP = 4; // a floor that isn't level
const SLOT = 0.6; // a slot left beside it that no tile fits
const WAIT = 0.02; // (less) each time a tile was passed over
const LARGE = 0.03; // (less) the larger a tile: once it sits well it goes first
const POOR = 0.7; // from here on another is looked for

const PIECE = 30; // the most work at a time, in ms: then the page has its turn (without a compiler, as in Lockdown Mode, a wall takes 0.1 s and more)

const { abs, exp, log, max, min, sqrt } = Math;
let began = 0; // when this piece of work began, whichever walls are laid in it: a page may ask for a dozen at once
const due = () => {
  if (!began) { began = performance.now(); setTimeout(() => (began = 0)); }
  return performance.now() - began > PIECE;
};
const turn = () => new Promise((go) => setTimeout(go));

/** The wall of a block's payments, in their order. @param {number[]} sizes each one's share of the block, 1 in all at most @returns {Promise<Wall>} */
export async function layTiles(sizes) {
  const sides = sizes.map(sqrt), usual = Float64Array.from(sides).sort()[sizes.length >> 1];
  let best = /** @type {Wall | null} */ (null), least = Infinity;
  for (const ahead of AHEAD) {
    const wall = await laid(sizes, sides, usual, ahead), worst = sides.reduce((most, side, i) => max(most, abs(stretch(wall, i)) * counts(side / usual)), 0);
    if (worst < least) { best = wall; least = worst; }
    if (worst < LONG) break;
  }
  return /** @type {Wall} */ (best);
}
/** How much a tile's shape counts: the larger, the more it's seen. @param {number} times as large as most, by its side */
const counts = (times) => 1 + max(0, log(times));

/** One wall. @param {number[]} sizes @param {number[]} sides @param {number} usual the middle one's side @param {number} least how many are looked at @returns {Promise<Wall>} */
async function laid(sizes, sides, usual, least) {
  const n = sizes.length, full = sum(sizes);
  // (A handful of payments in an empty block stand side by side in its corner, as large as anywhere.)
  const wide = min(1, full / usual), high = full / wide;
  // Each starts where its middle comes to lie at its own place in the order.
  const starts = new Float64Array(n);
  for (let i = 0, sum = 0; i < n; sum += sizes[i++]) starts[i] = max(0, min(high - sides[i], (sum + sizes[i] / 2) / wide - sides[i] / 2));
  const order = Array.from(sizes, (_, i) => i).sort((i, j) => starts[i] - starts[j] || i - j);

  const x = [0, wide], lines = /** @type {Line[]} */ ([{ id: 0, y: 0, low: 0, high: 0 }, { id: 1, y: high, low: 0, high: 0 }]), became = [0, 1];
  const [left, right, bottom, top] = Array.from({ length: 4 }, () => new Int32Array(n).fill(-1)); // -1: not laid yet
  let surface = /** @type {Stretch[]} */ ([{ l: 0, r: 1, x0: 0, x1: wide, on: lines[0], freeL: false, freeR: false }]);
  const queue = /** @type {number[]} */ ([]), waited = new Uint16Array(n), course = new Int32Array(COURSE), widths = new Float64Array(COURSE + 1), areas = new Float64Array(COURSE + 1);
  let next = 0;

  for (let ahead = least; next < n || queue.length; ) {
    if (due()) await turn();
    while (queue.length < ahead && next < n) queue.push(order[next++]);
    let lowest = 0;
    for (let s = 1; s < surface.length; s++) if (surface[s].on.y < surface[lowest].on.y) lowest = s;
    const room = surface[lowest].x1 - surface[lowest].x0;
    let still = Infinity;
    if (next === n) { still = 0; for (const i of queue) still += sides[i]; }
    let cost = Infinity, from = lowest, to = lowest, { x0, x1 } = surface[lowest], tiles = /** @type {number[]} */ ([]);
    if (still < room) {
      // The last ones don't fill it: one course across, or, few, each beside one like it.
      if (still < 0.6 * room && surface.length > 1) break;
      tiles = queue.map((_, q) => q);
    } else for (let q = 0; q < queue.length && (q === 0 || x.length > 2); q++) { // (the very first lies in the corner)
      const side = sides[queue[q]];
      let known = false;
      for (let p = 0; p < q && !known; p++) known = abs(sides[queue[p]] / side - 1) < 0.02;
      if (known) continue;
      let k = 0;
      for (let p = q; p < queue.length && k < COURSE; p++) {
        const i = queue[p], ratio = sides[i] / side;
        if (ratio > ALIKE || ratio * ALIKE < 1) continue;
        course[k++] = p; widths[k] = widths[k - 1] + sides[i]; areas[k] = areas[k - 1] + sizes[i];
      }
      const eager = waited[queue[q]] * WAIT + LARGE * log(side / usual), shape = counts(side / usual), narrow = min(side, usual) * 0.6;
      // Every run of stretches around the lowest that can be made one floor: its width, and its height summed, once and squared.
      let w0 = 0, h0 = 0, s0 = 0, low0 = -Infinity, high0 = Infinity;
      for (let p = lowest; p >= 0; p--) {
        const a = surface[p], wa = a.x1 - a.x0;
        w0 += wa; h0 += wa * a.on.y; s0 += wa * a.on.y ** 2; low0 = max(low0, a.on.low); high0 = min(high0, a.on.high);
        if (low0 > high0) break;
        let w = w0, h = h0, s = s0, low = low0, up = high0;
        for (let r = lowest; r < surface.length; r++) {
          const b = surface[r];
          if (r > lowest) { const wb = b.x1 - b.x0; w += wb; h += wb * b.on.y; s += wb * b.on.y ** 2; low = max(low, b.on.low); up = min(up, b.on.high); }
          if (low > up || b.x0 - a.x1 > widths[k] * 1.4) break;
          const floor = min(up, max(low, h / w)), rough = max(0, s - 2 * floor * h + floor * floor * w);
          /** The first `m` of the course from `l` to `r1`, `slot` left beside it. @param {number} l @param {number} r1 @param {number} m @param {number} slot */
          const weigh = (l, r1, m, slot) => {
            const width = r1 - l, height = areas[m] / width, over = floor + height - high, gap = slot / usual;
            const c = shape * log(width / m / height) ** 2 + (STEP * rough) / width / height ** 2 - eager + (over > side * 0.02 ? (4 * over) / side : 0)
              + (slot > still - widths[m] + usual / 2 ? 1 : 0) + (slot && l > a.x0 ? 0.01 : 0)
              + (slot ? SLOT * (gap < 1 ? 2 - 2 * gap : gap < 1.4 ? gap - 1 : gap < 2 ? 1.2 - 0.6 * gap : 0) : 0);
            if (c < cost) { cost = c; from = p; to = r; x0 = l; x1 = r1; tiles = Array.from(course.subarray(0, m)); }
          };
          const all = b.x1 - a.x0, m = max(1, min(k, Math.round(all / side)));
          if (p === r || (all > side * m * 0.55 && all < side * m * 1.8)) weigh(a.x0, b.x1, m, 0);
          for (let m = 1; m <= k; m++) {
            const r1 = a.x0 + widths[m], l = b.x1 - widths[m];
            if (r1 > b.x0 + narrow * 0.3 && r1 < b.x1 - narrow) weigh(a.x0, r1, m, b.x1 - r1);
            if (l < a.x1 - narrow * 0.3 && l > a.x0 + narrow) weigh(l, b.x1, m, l - a.x0);
          }
        }
      }
    }
    if (cost > POOR && cost < Infinity && next < n && ahead < 200) { ahead *= 2; continue; }
    ahead = least;

    // The stretches under it become one floor.
    const at = surface[from];
    if (to > from) {
      let w = 0, h = 0, low = -Infinity, up = Infinity, on = at.on;
      const under = surface.slice(from, to + 1), last = under[to - from], gone = new Set(under.map((e) => e.on));
      for (const e of under) { const we = e.x1 - e.x0; w += we; h += we * e.on.y; low = max(low, e.on.low); up = min(up, e.on.high); if (e.on.id === 0) on = e.on; }
      gone.delete(on);
      for (const line of gone) became[line.id] = on.id;
      on.y = min(up, max(low, h / w)); on.low = low; on.high = up;
      at.r = last.r; at.x1 = last.x1; at.freeR = last.freeR; at.on = on;
      surface.splice(from + 1, to - from);
      for (const e of surface) if (gone.has(e.on)) e.on = on;
    }
    let area = 0;
    for (const q of tiles) area += sizes[queue[q]];
    const on = at.on, height = area / (x1 - x0), y = on.y + height, give = GIVE * height, above = { id: lines.length, y, low: y - give, high: y + give };
    lines.push(above); became.push(above.id);
    on.low = max(on.low, on.y - give); on.high = min(on.high, on.y + give);
    const l = x0 === at.x0 ? at.l : x.push(x0) - 1, r = x1 === at.x1 ? at.r : x.push(x1) - 1;
    for (let k = 0, wall = l, edge = x0; k < tiles.length; k++) {
      const i = queue[tiles[k]];
      left[i] = wall; bottom[i] = on.id; top[i] = above.id;
      right[i] = wall = k === tiles.length - 1 ? r : x.push((edge += sizes[i] / height)) - 1;
    }
    const parts = [{ l, r, x0, x1, on: above, freeL: false, freeR: false }];
    if (l !== at.l) parts.unshift({ l: at.l, r: l, x0: at.x0, x1: x0, on, freeL: at.freeL, freeR: true });
    if (r !== at.r) parts.push({ l: r, r: at.r, x0: x1, x1: at.x1, on, freeL: true, freeR: at.freeR });
    surface.splice(from, 1, ...parts);
    for (let q = 0; q < tiles[0]; q++) waited[queue[q]]++;
    for (let k = tiles.length - 1; k >= 0; k--) queue.splice(tiles[k], 1);
  }

  // A stretch left beside the last courses goes to the tile next to it. All others end at the surface.
  const same = x.map((_, k) => k), root = (/** @type {number[]} */ of, /** @type {number} */ k) => { while (of[k] !== k) k = of[k]; return k; };
  let peak = 0;
  for (const e of surface) {
    if (e.freeL) same[root(same, e.l)] = root(same, e.r);
    else if (e.freeR) same[root(same, e.r)] = root(same, e.l);
    else { became[e.on.id] = 1; peak = max(peak, e.on.y); }
  }
  for (let i = 0; i < n; i++) if (left[i] >= 0) { left[i] = root(same, left[i]); right[i] = root(same, right[i]); bottom[i] = root(became, bottom[i]); top[i] = root(became, top[i]); }
  const y = lines.map((line) => (line.y * high) / peak);
  y[1] = high;
  let wall = /** @type {Wall} */ ({ x: Float64Array.from(x), y: Float64Array.from(y), left, right, bottom, top, sizes, uneven: 0 });
  if (queue.length) {
    const open = opened(wall), tile = left.map((line, i) => (line < 0 ? -1 : i));
    for (const i of queue.sort((i, j) => i - j)) join(open, tile, i, sizes, Infinity);
    wall = closed(open, tile, sizes);
  }
  if (!(await settle(wall))) throw Error(`block-tiles: ${n} payments, ${full} of a block, didn't settle`);
  wall.uneven = uneven(wall);
  return wall;
}

/** The same wall after a few payments went and came: each that stays keeps its neighbours. Null when it's better laid anew: too many
 * changed, or a large one came. @param {Wall} wall @param {Int32Array} was where each payment was in it, -1 for a new one @param {number[]} sizes @returns {Promise<Wall | null>} */
export async function followTiles(wall, was, sizes) {
  const come = /** @type {number[]} */ ([]), stays = new Uint8Array(wall.sizes.length);
  was.forEach((i, now) => { if (i < 0) come.push(now); else stays[i] = 1; });
  if (come.length > was.length / 10) return null;
  const open = opened(wall), { sides, on } = open;
  // One goes where it lies alone along one side of a line: the tiles across the line widen over it.
  for (let i = 0; i < stays.length; i++) {
    if (stays[i]) continue;
    if (due()) await turn();
    let best = -1, least = Infinity;
    for (let e = 0; e < 4; e++) {
      const line = sides[e][i], across = on[e ^ 1][line];
      if (line < 2 || on[e][line].length > 1) continue;
      let cost = 0;
      for (const j of across) cost += (e < 2 ? 1 : -1) * stretch(open, j) + abs(log(open.sizes[j] / open.sizes[i])) / 2;
      if (cost / across.length < least) { least = cost / across.length; best = e; }
    }
    if (best < 0) return null;
    const line = sides[best][i], far = sides[best ^ 1][i];
    for (const j of on[best ^ 1][line]) { sides[best ^ 1][j] = far; on[best ^ 1][far].push(j); }
    for (let e = 0; e < 4; e++) leave(on[e][sides[e][i]], i);
  }
  const tile = Int32Array.from(was), grown = sum(sizes) / sum(wall.sizes);
  for (const i of come) {
    if (due()) await turn();
    if (!join(open, tile, i, sizes, min(1.2, FIT / sqrt(sizes[i])))) return null;
  }
  const next = closed(open, tile, sizes);
  for (let k = 0; k < next.y.length; k++) next.y[k] *= grown;
  next.uneven = wall.uneven;
  return (await settle(next)) && uneven(next) < wall.uneven + 0.12 ? next : null;
}

/** A wall as tiles go and come: `sides`, its `left`, `right`, `bottom` and `top` in this order; `on`, the tiles that have each line there.
 * @typedef {{ x: number[], y: number[], left: number[], right: number[], bottom: number[], top: number[], sides: number[][], on: number[][][], sizes: number[] }} Open */
/** @param {Wall} wall @returns {Open} */
function opened({ x, y, left, right, bottom, top, sizes }) {
  const sides = [left, right, bottom, top].map((side) => Array.from(side)), on = [x, x, y, y].map((v) => Array.from(v, () => /** @type {number[]} */ ([])));
  sides.forEach((side, e) => side.forEach((line, i) => line >= 0 && on[e][line].push(i)));
  return { x: Array.from(x), y: Array.from(y), left: sides[0], right: sides[1], bottom: sides[2], top: sides[3], sides, on, sizes: sizes.slice() };
}
/** @param {Open} open @param {Int32Array} tile which of its tiles each payment is @param {number[]} sizes @returns {Wall} */
const closed = ({ x, y, sides }, tile, sizes) => {
  const [left, right, bottom, top] = sides.map((side) => Int32Array.from(tile, (i) => side[i]));
  return { x: Float64Array.from(x), y: Float64Array.from(y), left, right, bottom, top, sizes, uneven: 0 };
};
const leave = (/** @type {number[]} */ list, /** @type {number} */ i) => { list[list.indexOf(i)] = list[list.length - 1]; list.pop(); };

/** Puts payment `i` beside or above a tile like it, near its place in the order. False when each costs more than `most`.
 * @param {Open} open @param {Int32Array} tile @param {number} i @param {number[]} sizes @param {number} most */
function join(open, tile, i, sizes, most) {
  const { x, y, sides, on, sizes: known } = open;
  let best = -1, least = most, above = false;
  for (let near = max(0, i - NEAR); near < min(tile.length, i + NEAR); near++) {
    const j = tile[near];
    if (j < 0) continue;
    const cost = abs(log(sizes[near] / sizes[i])) / 2 + abs(near - i) / NEAR / 4;
    if (cost >= least) continue;
    const long = stretch(open, j);
    let row = 0, stack = 0; // how many share its course, or its tower: they all make room
    for (const k of on[2][sides[2][j]]) if (sides[3][k] === sides[3][j]) row++;
    for (const k of on[0][sides[0][j]]) if (sides[1][k] === sides[1][j]) stack++;
    const across = cost + abs(long + 2 * log(row / (row + 1))), up = cost + abs(long - 2 * log(stack / (stack + 1)));
    if (min(across, up) < least) { least = min(across, up); best = j; above = up < across; }
  }
  if (best < 0) return false;
  const e = above ? 2 : 0, v = above ? y : x, own = (tile[i] = known.push(sizes[i]) - 1), line = v.push((v[sides[e][best]] + v[sides[e + 1][best]]) / 2) - 1;
  on[e].push([own]); on[e + 1].push([best]);
  leave(on[e + 1][sides[e + 1][best]], best);
  for (let s = 0; s < 4; s++) { sides[s][own] = sides[s][best]; if (s !== e) on[s][sides[s][own]].push(own); }
  sides[e][own] = sides[e + 1][best] = line;
  return true;
}
const sum = (/** @type {number[]} */ all) => all.reduce((s, a) => s + a, 0);
/** How long a tile is: the log of its width in heights. @param {Wall | Open} wall @param {number} i */
const stretch = ({ x, y, left, right, bottom, top }, i) => log((x[right[i]] - x[left[i]]) / (y[top[i]] - y[bottom[i]]));
/** How much longer one way than the other its tiles are, by their share of it: 1 when all are square. @param {Wall} wall */
const uneven = (wall) => exp(wall.sizes.reduce((s, a, i) => s + a * abs(stretch(wall, i)), 0) / sum(wall.sizes));

/** Moves the lines until each tile has its area. For any wall there is one such place of its lines, and it's where the sum of
 * area × log(width) is at its most for the lines of x, and by itself that of area × log(height) for those of y (at the most, the heights
 * on both sides of a line add up to its length). Both are concave: Newton's method finds it in 3 to 5 steps. False when it doesn't.
 * @param {Wall} wall */
const settle = async (wall) => (await spread(wall.x, wall.left, wall.right, wall.sizes)) && spread(wall.y, wall.bottom, wall.top, wall.sizes);
/** @param {Float64Array} v the lines' places, moved; 0 and 1 stay @param {Int32Array} low @param {Int32Array} high @param {number[]} sizes */
async function spread(v, low, high, sizes) {
  const n = sizes.length, order = new Int32Array(v.length).fill(-1), near = /** @type {number[][]} */ (Array.from(v, () => []));
  for (let i = 0; i < n; i++) { const a = low[i], b = high[i]; if (a > 1 && b > 1 && !near[a].includes(b)) { near[a].push(b); near[b].push(a); } }
  // The equations are solved from the line with the fewest neighbours on, so that hardly any come in between.
  const piles = /** @type {number[][]} */ ([]), pile = (/** @type {number} */ k) => (piles[near[k].length] ??= []).push(k);
  const used = new Uint8Array(v.length);
  for (let i = 0; i < n; i++) used[low[i]] = used[high[i]] = 1;
  let m = 0;
  for (let k = 2; k < v.length; k++) if (used[k]) { pile(k); m++; }
  const line = new Int32Array(m), from = new Int32Array(m + 1), met = /** @type {number[]} */ ([]);
  for (let few = 0, k = 0; k < m; ) {
    const l = piles[few]?.pop();
    if (l === undefined) { few++; continue; }
    if (order[l] >= 0 || near[l].length !== few) continue;
    order[l] = k; line[k++] = l;
    for (const a of near[l]) {
      const its = near[a];
      its[its.indexOf(l)] = its[its.length - 1]; its.pop();
      for (const b of near[l]) if (a !== b && !its.includes(b)) its.push(b);
      pile(a); met.push(a); few = min(few, its.length);
    }
    from[k] = met.length;
  }
  const column = Int32Array.from(met, (l) => order[l]);
  for (let k = 0; k < m; k++) column.subarray(from[k], from[k + 1]).sort();
  const cell = (/** @type {number} */ a, /** @type {number} */ b) => { let z = from[a]; while (column[z] !== b) z++; return z; };
  const p = Int32Array.from(low, (l) => order[l]), q = Int32Array.from(high, (l) => order[l]), shared = Int32Array.from(p, (a, i) => (a < 0 || q[i] < 0 ? -1 : cell(min(a, q[i]), max(a, q[i]))));
  const own = new Float64Array(m), others = new Float64Array(column.length), move = new Float64Array(m);
  for (let step = 0; step < 40; step++) {
    if (due()) await turn();
    own.fill(0); others.fill(0); move.fill(0);
    for (let i = 0; i < n; i++) {
      const width = v[high[i]] - v[low[i]], push = sizes[i] / width, stiff = push / width;
      if (p[i] >= 0) { own[p[i]] += stiff; move[p[i]] -= push; }
      if (q[i] >= 0) { own[q[i]] += stiff; move[q[i]] += push; }
      if (shared[i] >= 0) others[shared[i]] -= stiff;
    }
    for (let k = 0; k < m; k++) for (let z = from[k], end = from[k + 1]; z < end; z++) {
      const a = column[z], u = others[z] / own[k];
      own[a] -= u * others[z]; move[a] -= u * move[k];
      for (let y = z + 1; y < end; y++) others[cell(a, column[y])] -= u * others[y];
    }
    for (let k = m - 1; k >= 0; k--) { let t = move[k]; for (let z = from[k]; z < from[k + 1]; z++) t -= others[z] * move[column[z]]; move[k] = t / own[k]; }
    let most = 0;
    for (let i = 0; i < n; i++) most = max(most, abs(((q[i] < 0 ? 0 : move[q[i]]) - (p[i] < 0 ? 0 : move[p[i]])) / (v[high[i]] - v[low[i]])));
    // (Never so far that a tile turns inside out.)
    const part = most > 0.3 ? 1 / (1 + most) : 1;
    for (let k = 0; k < m; k++) v[line[k]] += part * move[k];
    if (most < 0.01) return true; // (each area is now within some ten-thousandths)
  }
  return false;
}
