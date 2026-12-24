// @ts-check
// The sand: every grain is a body with a place and a speed, in the glass's own frame, moved on the graphics chip.
// Each step the grains leave their weight and speed on a grid; the grid finds the push that keeps any cell from holding
// more than it can (sand pushes, never pulls) and the rub that comes with it (sand holds still on a slope up to an angle);
// the grains take their speed back from it, and those with nothing round them simply fly.
// What has left through the neck is sand no more but single grains: each falls by itself, off the grid and out of its count,
// until it meets the heap. (On the grid all grains of a cell share one speed, and the thread fell as a string of blocks.)
// After Zhu and Bridson 2005 and Narain, Golas and Lin 2010; the rub here is against the glass, not the neighbours.
// Lengths are cells, times are steps: a speed is cells a step.

import { INNER_HALF, NECK, TABLE, WGSL as SHAPE, read, table } from "./shape.js";

const STEEP = 0.62; // the slope sand rests at, tan 32°
export const FULL = 0.78; // how much of a bulb all the sand takes
const CORE = 0.2; // how the core that sinks widens with its height
const THREAD = 0.085; // half the thread's width, for the root of the grains that leave in a step
const KNOCK = 1.5; // how far sliding grains are knocked aside, for the way they go
const START = 0.55, SPREAD = 0.09, STEEPEST = 0.5; // how fast a grain leaves the neck, how fast the thread widens, how steep the heap's side must be for it to run on

/**
 * @param {GPUDevice} gpu
 * @param {{ grains: number, below: number, across: number, sweeps: number }} size
 */
export function createSand(gpu, { grains: N, below, across: R, sweeps }) {
  const S = R / 2 - 1.25, NY = 2 * Math.ceil(INNER_HALF * S + 1.25), cells = R * R * NY;
  const shape = table();

  // --- What never changes: the walls and what each cell can hold ---
  const wall = new Float32Array(cells * 4), flags = new Uint32Array(cells), cap = new Float32Array(cells);
  const near = /** @type {number[]} */ ([]); // the cells a grain can leave weight on
  let bulb = 0;
  for (let y = 0, c = 0; y < NY; y++) for (let z = 0; z < R; z++) for (let x = 0; x < R; x++, c++) {
    const px = (x + 0.5 - R / 2) / S, py = (y + 0.5 - NY / 2) / S, pz = (z + 0.5 - R / 2) / S, r = Math.hypot(px, pz), e = 0.02;
    const d = read(shape, r, py, 0) * S, dr = read(shape, r + e, py, 0) - read(shape, Math.abs(r - e), py, 0);
    const dy = (read(shape, r, Math.abs(py) + e, 0) - read(shape, r, Math.abs(Math.abs(py) - e), 0)) * Math.sign(py), n = Math.hypot(dr, dy) || 1;
    wall.set([(dr / n) * (px / (r || 1)), dy / n, (dr / n) * (pz / (r || 1)), d], c * 4);
    // (A little more than its share for a cell the wall cuts, or the few grains against the glass count as a crowd and hang there.)
    cap[c] = d > 1 ? 0 : Math.min(1, (d > 0 ? (1 - d) ** 2 / 2 : d > -1 ? 1 - (1 + d) ** 2 / 2 : 1) * 1.35 + (d > 0.6 ? 0 : 0.06));
    if (d < 2) near.push(c);
    if (y >= NY / 2) bulb += Math.min(1, Math.max(0, 0.5 - d));
  }
  const step = [1, R, R * R], open = (/** @type {number} */ c) => cap[c] > 0.04, lists = /** @type {number[][]} */ ([[], []]);
  for (let y = 0, c = 0; y < NY; y++) for (let z = 0; z < R; z++) for (let x = 0; x < R; x++, c++) {
    if (!open(c)) continue;
    const at = [x, z, y], top = [R - 1, R - 1, NY - 1];
    let f = 64;
    for (let a = 0; a < 3; a++) {
      if (at[a] < top[a] && open(c + step[a]) && !(a === 2 && y === NY / 2 - 1)) f |= 1 << (a * 2);
      if (at[a] > 0 && open(c - step[a]) && !(a === 2 && y === NY / 2)) f |= 2 << (a * 2);
    }
    flags[c] = f;
    lists[(x + y + z) & 1].push(c);
  }
  const full = N / (FULL * bulb); // grains in a full cell

  // --- The grains, where they rest: a heap below, level above, as a flip leaves it (a hollow raised its rim, and 4% looked like a fifth) ---
  const side = 1 / Math.cbrt(full), sites = /** @type {number[][]} */ ([[], []]), keys = /** @type {number[][]} */ ([[], []]);
  let seed = 7;
  const random = () => ((seed = Math.imul(seed ^ (seed >>> 15), 0x2c1b3c6d) + 0x9e3779b9 | 0) >>> 0) / 2 ** 32;
  const heap = STEEP * 0.75;
  for (let y = side / 2; y < NY / 2; y += side) for (let z = side / 2; z < R; z += side) for (let x = side / 2; x < R; x += side) {
    const p = [x, y, z].map((v) => v + (random() - 0.5) * side * 0.95), r = Math.hypot(p[0] - R / 2, p[2] - R / 2);
    if (p[1] < 0.3 || read(shape, r / S, p[1] / S, 0) * S > -0.3) continue;
    keys[0].push(-p[1] + heap * r), keys[1].push(p[1]);
    sites[0].push(p[0], NY / 2 - p[1], p[2]), sites[1].push(p[0], NY / 2 + p[1], p[2]);
  }
  const place = new Float32Array(N * 4);
  let n = 0;
  for (const [half, count] of [[0, below], [1, N - below]]) {
    const line = Float32Array.from(keys[half]).sort()[count] ?? Infinity;
    let left = count;
    for (let pass = 0; left > 0 && pass < 3; pass++) for (let i = 0; i < keys[half].length && left > 0; i++) if (pass || keys[half][i] < line) place.set(sites[half].slice(i * 3, i * 3 + 3), n++ * 4), left--;
  }

  for (let i = 0; i < N; i++) place[i * 4 + 3] = i; // its number, which its colour and size come from

  // --- On the chip ---
  const { STORAGE, COPY_DST, COPY_SRC, UNIFORM, MAP_READ } = GPUBufferUsage;
  /** @param {number | ArrayBufferView} data @param {number} [extra] */
  const buffer = (data, extra = 0) => {
    const b = gpu.createBuffer({ size: typeof data === "number" ? data : data.byteLength, usage: STORAGE | COPY_DST | extra });
    if (typeof data !== "number") gpu.queue.writeBuffer(b, 0, /** @type {BufferSource} */ (data));
    return b;
  };
  const at = buffer(place, COPY_SRC), speed = buffer(N * 16, COPY_SRC), grid = buffer(cells * 8), wallB = buffer(wall), flagB = buffer(flags), capB = buffer(cap);
  const mv = buffer(cells * 16), need = buffer(cells * 4), push = buffer(cells * 4), list = buffer(new Uint32Array(lists.flat())), nearB = buffer(new Uint32Array(near));
  const counts = buffer(new Int32Array([N - below, 0, 0, 0]), COPY_SRC);
  const U = gpu.createBuffer({ size: 96, usage: UNIFORM | COPY_DST });
  const flow = gpu.createTexture({ size: [R, NY, R], dimension: "3d", format: "rgba16float", usage: GPUTextureUsage.STORAGE_BINDING | GPUTextureUsage.TEXTURE_BINDING });
  const walls = gpu.createTexture({ size: [TABLE.w, TABLE.h], format: "rg16float", usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST });
  gpu.queue.writeTexture({ texture: walls }, new Float16Array(shape), { bytesPerRow: TABLE.w * 4 }, [TABLE.w, TABLE.h]);
  const linear = gpu.createSampler({ magFilter: "linear", minFilter: "linear" });

  const common = /* wgsl */ `
struct Step { pull: vec4f, turn: vec4f, twist: vec4f, down: vec4f, neck: vec4f, count: vec4u }
const N = ${N}u; const R = ${R}; const NY = ${NY}; const S = ${S}; const FULL = ${full}; const FIX = 512.; const SPEED = 128.;
const MID = vec3f(${R / 2}., ${NY / 2}., ${R / 2}.); const STEEP = ${STEEP};
fn cell(p: vec3i) -> u32 { return u32(p.x + R * (p.z + R * p.y)); }
fn spot(c: u32) -> vec3i { let i = i32(c); return vec3i(i % R, i / (R * R), (i / R) % R); }
fn hash(v: u32) -> u32 { let s = v * 747796405u + 2891336453u; let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u; return (w >> 22u) ^ w; }
fn rnd(v: u32) -> f32 { return f32(hash(v)) / 4294967296.; }`;

  /** One small program and all it reads. @param {string} code @param {(GPUBuffer | GPUTexture | GPUSampler)[]} uses */
  const program = (code, uses) => {
    const module = gpu.createShaderModule({ code: common + code });
    const pipeline = gpu.createComputePipeline({ layout: "auto", compute: { module } });
    const bind = gpu.createBindGroup({ layout: pipeline.getBindGroupLayout(0), entries: uses.map((u, binding) => ({ binding, resource: u instanceof GPUBuffer ? { buffer: u } : u instanceof GPUTexture ? u.createView() : u })) });
    return (/** @type {GPUComputePassEncoder} */ pass, /** @type {number} */ items) => { pass.setPipeline(pipeline); pass.setBindGroup(0, bind); pass.dispatchWorkgroups(Math.ceil(items / 64)); };
  };

  // A grain's weight and speed, shared out over the eight cells round it. In whole numbers, so that what is taken off again
  // later is exactly what was laid: the grid is kept, and only grains that move touch it. (While most of them move, taking
  // off and laying again costs more than starting over.) These writes are most of a step on the iPhone, so two numbers go in
  // each, and a grain that stays among the same cells writes only the difference. Sixteen bits are coarse for slow sand:
  // each grain rounds at a mark of its own, and over a cell's many grains that evens out.
  const lay = /* wgsl */ `
fn share(f: vec3f, v: vec3f, k: u32, number: f32) -> vec2i {
  let t = select(1. - f, f, (vec3u(k, k >> 1u, k >> 2u) & vec3u(1u)) == vec3u(1u)); let w = t.x * t.y * t.z;
  let h = hash(u32(number) * 8u + k); let m = vec3i(floor(w * v * SPEED + vec3f(vec3u(h, h >> 10u, h >> 20u) & vec3u(1023u)) / 1024.));
  return vec2i(i32(round(w * FIX)) + (m.x << 16u), m.y + (m.z << 16u));
}
fn add(o: u32, k: u32, much: vec2i) {
  let c = o + 2u * ((k & 1u) + ${R}u * ((k >> 2u) + ${R}u * ((k >> 1u) & 1u)));
  if (much.x != 0) { atomicAdd(&grid[c], much.x); }
  if (much.y != 0) { atomicAdd(&grid[c + 1u], much.y); }
}
fn first(p: vec3f) -> u32 { return cell(vec3i(floor(p - .5))) * 2u; }
fn lay(p: vec3f, v: vec3f, number: f32, way: i32) { for (var k = 0u; k < 8u; k++) { add(first(p), k, way * share(fract(p - .5), v, k, number)); } }
fn relay(was: vec3f, had: vec3f, p: vec3f, v: vec3f, number: f32) {
  if (first(was) != first(p)) { lay(was, had, number, -1); lay(p, v, number, 1); return; }
  for (var k = 0u; k < 8u; k++) { add(first(p), k, share(fract(p - .5), v, k, number) - share(fract(was - .5), had, k, number)); }
}`;
  const layAll = program(lay + /* wgsl */ `
@group(0) @binding(0) var<storage, read> at: array<vec4f>;
@group(0) @binding(1) var<storage, read> speed: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> grid: array<atomic<i32>>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) { if (id.x < N && speed[id.x].w == 0.) { lay(at[id.x].xyz, speed[id.x].xyz, at[id.x].w, 1); } }`, [at, speed, grid]);

  const pull = program(/* wgsl */ `
@group(0) @binding(0) var<uniform> U: Step;
@group(0) @binding(1) var<storage, read> grid: array<i32>;
@group(0) @binding(2) var<storage, read> wall: array<vec4f>;
@group(0) @binding(3) var<storage, read_write> mv: array<vec4f>;
@group(0) @binding(4) var<storage, read> near: array<u32>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= ${near.length}u) { return; } let c = near[id.x];
  let a = grid[c * 2u]; let b = grid[c * 2u + 1u]; let weight = a & 0xffff; let y = (b << 16u) >> 16u; let m = f32(weight);
  if (m < 1.) { mv[c] = vec4f(0.); return; }
  let r = vec3f(spot(c)) + .5 - MID;
  var u = vec3f(vec3i((a - weight) >> 16u, y, (b - y) >> 16u)) * (FIX / SPEED) / m;
  u += U.pull.xyz - cross(U.twist.xyz, r) - cross(U.turn.xyz, cross(U.turn.xyz, r)) - 2. * cross(U.turn.xyz, u);
  let w = wall[c];
  if (w.w > -1.) { // against the glass: no way through, and it slows what slides along it
    let into = dot(u, w.xyz);
    if (into > 0.) { u -= into * w.xyz; u *= max(0., 1. - .35 * into / max(length(u), 1e-6)); }
  }
  let d = m / (FIX * FULL);
  mv[c] = vec4f(u * d, d);
}`, [U, grid, wallB, mv, nearB]);

  const crowd = program(/* wgsl */ `
@group(0) @binding(0) var<storage, read> mv: array<vec4f>;
@group(0) @binding(1) var<storage, read> open: array<u32>;
@group(0) @binding(2) var<storage, read> cap: array<f32>;
@group(0) @binding(3) var<storage, read> list: array<u32>;
@group(0) @binding(4) var<storage, read_write> need: array<f32>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= ${lists[0].length + lists[1].length}u) { return; }
  let c = list[id.x]; let f = open[c]; let m = mv[c]; var out = 0.;
  if ((f & 1u) != 0u) { out += m.x + mv[c + 1u].x; }
  if ((f & 2u) != 0u) { out -= m.x + mv[c - 1u].x; }
  if ((f & 4u) != 0u) { out += m.z + mv[c + ${R}u].z; }
  if ((f & 8u) != 0u) { out -= m.z + mv[c - ${R}u].z; }
  if ((f & 16u) != 0u) { out += m.y + mv[c + ${R * R}u].y; }
  if ((f & 32u) != 0u) { out -= m.y + mv[c - ${R * R}u].y; }
  let over = m.w - 1.02 * cap[c];
  need[c] = select(over, min(over * .5, .6), over > 0.) - .5 * out;
}`, [mv, flagB, capB, list, need]);

  // (Each cell from its neighbours' latest, one colour of the chessboard and then the other, past the mark by half: a
  // plain average needs ten times the rounds.)
  const [red, black] = lists.map((l, k) => program(/* wgsl */ `
@group(0) @binding(0) var<storage, read> open: array<u32>;
@group(0) @binding(1) var<storage, read> list: array<u32>;
@group(0) @binding(2) var<storage, read> need: array<f32>;
@group(0) @binding(3) var<storage, read_write> push: array<f32>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= ${l.length}u) { return; }
  let c = list[id.x + ${k * lists[0].length}u]; let f = open[c]; let b = need[c]; let q = push[c]; var sum = 0.;
  if (q == 0. && b < -.5) { return; }
  if ((f & 1u) != 0u) { sum += push[c + 1u]; }
  if ((f & 2u) != 0u) { sum += push[c - 1u]; }
  if ((f & 4u) != 0u) { sum += push[c + ${R}u]; }
  if ((f & 8u) != 0u) { sum += push[c - ${R}u]; }
  if ((f & 16u) != 0u) { sum += push[c + ${R * R}u]; }
  if ((f & 32u) != 0u) { sum += push[c - ${R * R}u]; }
  push[c] = max(0., mix(q, (sum + b) / f32(max(countOneBits(f & 63u), 1u)), 1.6));
}`, [flagB, list, need, push]));

  const settle = program(/* wgsl */ `
@group(0) @binding(0) var<storage, read> mv: array<vec4f>;
@group(0) @binding(1) var<storage, read> open: array<u32>;
@group(0) @binding(2) var<storage, read> push: array<f32>;
@group(0) @binding(3) var flow: texture_storage_3d<rgba16float, write>;
@group(0) @binding(4) var<storage, read> cap: array<f32>;
@group(0) @binding(5) var<uniform> U: Step;
@group(0) @binding(6) var<storage, read> near: array<u32>;
@group(0) @binding(7) var<storage, read> wall: array<vec4f>;
fn part(f: u32, bit: u32, a: f32, b: f32, m: f32) -> f32 { return select(m, a - b, (f & bit) != 0u); }
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= ${near.length}u) { return; } let c = near[id.x];
  let m = mv[c]; let f = open[c]; let q = push[c]; var u = m.xyz;
  if ((f & 64u) != 0u && m.w > 0.) {
    var g = vec3f(0.);
    if (q > 0. || m.w > .5) {
      g = .5 * vec3f(part(f, 1u, push[c + 1u], q, m.x) + part(f, 2u, q, push[max(c, 1u) - 1u], m.x),
        part(f, 16u, push[c + ${R * R}u], q, m.y) + part(f, 32u, q, push[max(c, ${R * R}u) - ${R * R}u], m.y),
        part(f, 4u, push[c + ${R}u], q, m.z) + part(f, 8u, q, push[max(c, ${R}u) - ${R}u], m.z));
    }
    u -= g;
    // The rub, which makes it sand: what slides across the push is held by it, up to an angle. What the push itself moves,
    // out of a crowd, goes free.
    let hard = length(g); let out = -g / max(hard, 1e-7); let freed = min(.7 * m.w, max(0., dot(u, out) - .1 * hard)) * step(1.02, m.w / cap[c]);
    let rest = u - out * max(0., dot(u, out));
    u = out * freed + rest * max(0., 1. - STEEP * hard / max(length(rest), 1e-7));
  }
  // While it pours, the neck draws the sand in as a funnel does: as much passes at every height, so the wider it is, the
  // slower. (Drawn only at the hole, the sand above couldn't follow, and it fell in lumps.) It's drawn from a narrow core, right up
  // to the top, where the sides then slide into the hollow it leaves.
  let r = vec3f(spot(c)) + .5 - MID; let h = r.y * U.down.w;
  if (U.neck.y > 0. && h > -1. && h < 60. && m.w > 0.) {
    let out = length(r.xz); let wide = max(U.neck.x, min(U.neck.x + max(h, 0.) * ${CORE}, out - wall[c].w));
    let pull = smoothstep(wide + .6, wide - .4, out) * U.neck.y * pow(U.neck.x / wide, 2.) * smoothstep(1.2, .95, m.w);
    if (pull > 0.) { let inward = pull * select(0., ${CORE}, h > 0.) / wide; u = mix(u, vec3f(-inward * r.x, -U.down.w * pull, -inward * r.z) * m.w, step(-u.y * U.down.w, pull * m.w)); }
  }
  textureStore(flow, spot(c), vec4f(u, m.w));
}`, [mv, flagB, push, flow, capB, U, nearB, wallB]);

  const [moveKept, moveLoose] = [true, false].map((kept) => program(SHAPE + lay + /* wgsl */ `
const KEPT = ${kept};
@group(0) @binding(0) var<uniform> U: Step;
@group(0) @binding(1) var<storage, read_write> at: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> speed: array<vec4f>;
@group(0) @binding(3) var flow: texture_3d<f32>;
@group(0) @binding(4) var walls: texture_2d<f32>;
@group(0) @binding(5) var linear: sampler;
@group(0) @binding(6) var<storage, read_write> counts: array<atomic<i32>, 4>;
@group(0) @binding(7) var<storage, read_write> grid: array<atomic<i32>>;
fn around(p: vec3f) -> vec4f { return textureSampleLevel(flow, linear, p / vec3f(${R}., ${NY}., ${R}.), 0.); }
/** What a grain with nothing round it feels in a step: its weight, and the glass turning about it. */
fn weight(p: vec3f, v: vec3f) -> vec3f { let r = p - MID; return U.pull.xyz - cross(U.twist.xyz, r) - cross(U.turn.xyz, cross(U.turn.xyz, r)) - 2. * cross(U.turn.xyz, v); }
fn chance(i: u32, k: u32) -> f32 { return rnd(u32(at[i].w) * 5u + k + U.count.z); }
/** Out of the neck, close in the middle and fewer towards the thread's sides, at any moment of the step, so that they leave evenly; they start slowly, and as
 *  they gather speed they draw apart. */
fn leave(i: u32, was: vec3f, had: vec3f) {
  let t = chance(i, 0u); let turn = chance(i, 1u) * 6.2832; let out = min(.58 * sqrt(-2. * log(max(chance(i, 2u), 1e-6))), 1.35); let round = vec3f(cos(turn), 0., sin(turn));
  let g = dot(U.pull.xyz, U.down.xyz); let v = ${START} * (.9 + .2 * chance(i, 3u));
  if (KEPT) { lay(was, had, at[i].w, -1); }
  at[i] = vec4f(MID + round * out * U.neck.z + U.down.xyz * (v * t + .5 * g * t * t), at[i].w);
  speed[i] = vec4f(U.down.xyz * (v + g * t) + round * (chance(i, 4u) - .35) * ${SPREAD}, 1.);
  atomicAdd(&counts[1], i32((i & 15u) == 0u));
}
/** In the air, until it's among the others. There it runs on down the heap's side for as long as the side is steeper than sand
 *  lies: the peak alone can't take so many, and they'd stand up in a column. speed.w: 1 in the thread, 2 once it runs. (The sand it
 *  has just left, over the neck, doesn't count; and once the glass is turned it's a loose grain like any other, which the neck counts.) */
fn fall(i: u32) {
  var p = at[i].xyz; var v = speed[i].xyz + weight(p, speed[i].xyz); var air = speed[i].w;
  if (U.neck.y == 0. && U.down.w * U.down.y > -.94) { air = 0.; }
  let parts = clamp(ceil(length(v) * 1.5), 1., 8.);
  let heap = max(2., f32(atomicLoad(&counts[2])) / 256. - 1.5); // (it lands on the heap alone: on others still falling, each stopped the next, and the thread jammed)
  for (var k = 0.; k < parts && air > 0.; k += 1.) {
    let next = p + v / parts;
    if (dot(next - MID, U.down.xyz) > heap && around(next).w > .2 + .5 * chance(i, 3u)) { // (each at a depth of its own, or the heap grows in the grid's steps)
      let out = p.xz - MID.xz; let turn = chance(i, 1u) * 6.2832;
      let way = normalize(out + 1.5 * vec2f(cos(turn), sin(turn))); let on = way * (.5 + .7 * chance(i, 2u));
      let ahead = next + (2. + 3. * chance(i, 4u)) * (vec3f(way.x, 0., way.y) + U.down.xyz * ${STEEPEST} * (.8 + .4 * chance(i, 0u)));
      if (around(ahead).w > .45 || walls_at((ahead - MID) / S).x * S > -1. || around(p).w > .7) { air = 0.; v = vec3f(0.); break; }
      air = 2.;
      v = vec3f(on.x, 0., on.y) - U.down.xyz * .15 * chance(i, 3u); break;
    }
    p = next;
  }
  let b = (p - MID) / S; let d = walls_at(b).x * S + .25;
  if (d > 0.) { p -= d * wall_normal(b, vec2f(1., 0.)); v = vec3f(0.); air = 0.; }
  p = clamp(p, vec3f(1.), vec3f(${R - 1}., ${NY - 1}., ${R - 1}.));
  at[i] = vec4f(p, at[i].w); speed[i] = vec4f(v, air);
  if (KEPT && air == 0.) { lay(p, v, at[i].w, 1); }
  atomicAdd(&counts[1], i32((i & 15u) == 0u));
}
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {
  let i = id.x; if (i >= N) { return; }
  if (speed[i].w > 0.) { fall(i); return; }
  var p = at[i].xyz; let was = p; var v = speed[i].xyz; let dir = U.down.w; // the side that's up: 1 or -1
  let here = around(p); let foot = around(p + .6 * U.down.xyz);
  let free = v + weight(p, v);
  let packed = smoothstep(.3, .75, max(here.w, foot.w)); let had = v;
  v = mix(free, here.xyz / max(here.w, 1e-4), packed);
  // On the sand's face, where the side ahead is steeper than sand lies, it tumbles down it. (The grid holds a step of a cell or two up, and the rim stood in lumps.)
  var hop = vec3f(0.);
  if (U.neck.y > 0. && here.w < .9 && chance(i, 0u) < .3) {
    let turn = chance(i, 1u) * 6.2832; let way = vec3f(cos(turn), 0., sin(turn)); let ahead = p + way * 2.4 + 1.7 * U.down.xyz;
    if (around(ahead).w < .25 && walls_at((ahead - MID) / S).x * S < -.5 && around(p - 1.5 * U.down.xyz).w < .3) { hop = way * (.8 + .8 * chance(i, 2u)) + .7 * U.down.xyz; }
  }
  if (packed > .97 && dot(v, v) < .00001 && hop.y == 0.) { // at rest among others: nothing to do, and nothing to write
    if (any(had != vec3f(0.))) { if (KEPT) { relay(p, had, p, vec3f(0.), at[i].w); } speed[i] = vec4f(0.); }
    return;
  }
  let fast = length(v);
  if (fast > 8.) { v *= 8. / fast; }
  // Grains that slide knock each other about, the more the faster. (Else all of a cell go the same way, and the hollow's rim stands in clods. Not at the neck: loosened there, less of it comes through.)
  p += (vec3f(chance(i, 0u), chance(i, 1u), chance(i, 2u)) - .5) * min(fast * ${KNOCK}, .3) * packed * smoothstep(6., 14., abs(p.y - MID.y)) + hop;
  let parts = clamp(ceil(fast), 1., 7.);
  for (var k = 0.; k < parts; k += 1.) { // a fast grain is stopped by the heap where it meets it
    p += v / parts;
    if (k + 1. < parts) { let s = around(p); if (s.w > .6) { v = s.xyz / s.w; } }
  }
  let b = (p - MID) / S; let d = walls_at(b).x * S + .25;
  if (d > 0.) {
    let n = wall_normal(b, vec2f(1., 0.)); p -= d * n;
    let into = dot(v, n); if (into > 0.) { v -= n * into * 1.25; }
  }
  // Through the neck: only as many as the date allows, and only through the hole. (After the glass, which could push one past it.)
  let above = was.y > MID.y;
  if ((p.y > MID.y) != above) {
    var through = false;
    if (U.neck.y > 0. && above == (dir > 0.) && length(p.xz - MID.xz) < U.neck.x) {
      let left = atomicAdd(&counts[0], -i32(dir)); // counts[0]: grains in the half above y = 0, whichever way it is up
      if (dir > 0.) { through = left > i32(U.count.x); } else { through = left < i32(U.count.x); }
      if (!through) { atomicAdd(&counts[0], i32(dir)); }
    }
    if (through) { leave(i, was, had); return; }
    p.y = MID.y + select(-.02, .02, above); v.y = 0.;
  }
  p = clamp(p, vec3f(1.), vec3f(${R - 1}., ${NY - 1}., ${R - 1}.));
  if (KEPT) { relay(was, had, p, v, at[i].w); }
  at[i] = vec4f(p, at[i].w); speed[i] = vec4f(v, 0.);
  if ((i & 15u) == 0u && dot(p - was, p - was) > .0004) { atomicAdd(&counts[1], 1); }
}`, [U, at, speed, flow, walls, linear, counts, grid]));

  // Tumbled grains lie anywhere in memory and each is fetched from afar, which more than doubled a step on the iPhone. So now
  // and then they're put back in the order of where they are, by blocks of four cells a side: count, sum up, move over.
  const wideB = Math.ceil(R / 4), blocks = wideB * wideB * Math.ceil(NY / 4), tally = buffer(blocks * 4), at2 = buffer(N * 16, COPY_SRC), speed2 = buffer(N * 16, COPY_SRC);
  const blockOf = /* wgsl */ `fn block(p: vec3f) -> u32 { let b = vec3u(p / 4.); return b.x + ${wideB}u * (b.z + ${wideB}u * b.y); }`;
  const tallyUp = program(blockOf + /* wgsl */ `
@group(0) @binding(0) var<storage, read> at: array<vec4f>;
@group(0) @binding(1) var<storage, read_write> tally: array<atomic<u32>>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) { if (id.x < N) { atomicAdd(&tally[block(at[id.x].xyz)], 1u); } }`, [at, tally]);
  const sumUp = program(/* wgsl */ `
@group(0) @binding(0) var<storage, read_write> tally: array<u32>;
@compute @workgroup_size(1) fn main() { var sum = 0u; for (var i = 0u; i < ${blocks}u; i++) { let n = tally[i]; tally[i] = sum; sum += n; } }`, [tally]);
  const moveOver = program(blockOf + /* wgsl */ `
@group(0) @binding(0) var<storage, read> at: array<vec4f>;
@group(0) @binding(1) var<storage, read> speed: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> tally: array<atomic<u32>>;
@group(0) @binding(3) var<storage, read_write> at2: array<vec4f>;
@group(0) @binding(4) var<storage, read_write> speed2: array<vec4f>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= N) { return; }
  let to = atomicAdd(&tally[block(at[id.x].xyz)], 1u); at2[to] = at[id.x]; speed2[to] = speed[id.x];
}`, [at, speed, tally, at2, speed2]);

  // How far under the neck the heap's top is, in 256ths of a cell: where the thread of sand lands (thread.js).
  const findTop = program(/* wgsl */ `
@group(0) @binding(0) var<uniform> U: Step;
@group(0) @binding(1) var flow: texture_3d<f32>;
@group(0) @binding(2) var<storage, read_write> counts: array<i32, 4>;
@compute @workgroup_size(1) fn main() {
  var below = 1.; // up from inside the heap: what still falls above it doesn't count
  for (var k = ${NY / 2 - 6}; k > 0; k--) {
    let y = select(${NY / 2} + k, ${NY / 2 - 1} - k, U.down.w > 0.); let w = textureLoad(flow, vec3i(${R / 2}, y, ${R / 2}), 0).w;
    if (w < .5) { counts[2] = i32((f32(k) + .5 + (.5 - w) / max(below - w, .01)) * 256.); return; }
    below = w;
  }
}`, [U, flow, counts]);

  // The two layers of cells either side of the neck: the way between them is open only inside the hole.
  const layer = R * R, from = (NY / 2 - 1) * layer, neckFlags = flags.slice(from, from + 2 * layer);
  let hole = 0;
  /** @param {number} wide */
  function openNeck(wide) {
    if (Math.abs(wide - hole) < 0.05) return;
    hole = wide;
    for (let i = 0; i < layer; i++) {
      const on = Math.hypot((i % R) + 0.5 - R / 2, ((i / R) | 0) + 0.5 - R / 2) < wide && neckFlags[i] && neckFlags[i + layer];
      neckFlags[i] = on ? neckFlags[i] | 16 : neckFlags[i] & ~16, neckFlags[i + layer] = on ? neckFlags[i + layer] | 32 : neckFlags[i + layer] & ~32;
    }
    gpu.queue.writeBuffer(flagB, from * 4, neckFlags);
  }

  const all = lists[0].length + lists[1].length, said = gpu.createBuffer({ size: 16, usage: MAP_READ | COPY_DST });
  const uniform = new ArrayBuffer(96), F = new Float32Array(uniform), I = new Uint32Array(uniform);
  let reading = false, steps = 0, laid = false; // laid: the grid holds every grain as it is now
  const now = { above: N - below, moving: 1, top: 0, step: 0 }; // (top: the heap's, in bulb radii under the neck)

  return {
    N, S, R, NY, full, cap, at, speed, flow, walls, linear, now,
    /**
     * One step. Vectors are in the glass's frame: the pull (weight and shoves), the turning, the change of the turning.
     * @param {GPUCommandEncoder} commands @param {number[]} pullBy @param {number[]} turn @param {number[]} twist @param {number[]} down
     * @param {{ up: number, target: number, flow: number, speed: number }} neck which half is up, how many the date leaves in the half above y = 0, and how many may pass now
     */
    step(commands, pullBy, turn, twist, down, neck) {
      // As wide as lets that many through a step; the glass's own neck is the most.
      const speed = neck.flow ? neck.speed : 0, wide = neck.flow ? Math.min(NECK * S, Math.max(0.9, Math.sqrt(neck.flow / (Math.PI * full * speed * 0.55)))) : 0;
      openNeck(wide);
      F.set([...pullBy, 0, ...turn, 0, ...twist, 0, ...down, neck.up, wide, speed, Math.max(0.5, THREAD * Math.sqrt(neck.flow)), 0]);
      I.set([neck.target, 0, ++steps * 7919, 0], 20);
      const next = gpu.createBuffer({ size: 96, usage: GPUBufferUsage.COPY_SRC, mappedAtCreation: true });
      new Uint8Array(next.getMappedRange()).set(new Uint8Array(uniform)), next.unmap();
      commands.copyBufferToBuffer(next, 0, U, 0, 96);
      commands.clearBuffer(counts, 4, 4);
      let pass;
      if (!laid) commands.clearBuffer(grid), pass = commands.beginComputePass(), layAll(pass, N), pass.end();
      laid = now.moving * 16 < N / 4;
      pass = commands.beginComputePass();
      pull(pass, near.length), crowd(pass, all);
      for (let k = 0; k < sweeps; k++) red(pass, lists[0].length), black(pass, lists[1].length);
      settle(pass, near.length), pass.end();
      pass = commands.beginComputePass();
      (laid ? moveKept : moveLoose)(pass, N), findTop(pass, 1), pass.end();
    },
    /** Puts the grains in the order of where they are. @param {GPUCommandEncoder} commands */
    tidy(commands) {
      commands.clearBuffer(tally);
      const pass = commands.beginComputePass();
      tallyUp(pass, N), sumUp(pass, 1), moveOver(pass, N), pass.end();
      commands.copyBufferToBuffer(at2, 0, at, 0, N * 16), commands.copyBufferToBuffer(speed2, 0, speed, 0, N * 16);
    },
    /** Asks the chip how many are above and how many move; the answer comes a few frames later. @param {GPUCommandEncoder} commands */
    ask(commands) {
      if (reading) return;
      reading = true;
      commands.copyBufferToBuffer(counts, 0, said, 0, 16);
      const of = steps;
      queueMicrotask(async () => {
        await said.mapAsync(GPUMapMode.READ);
        const [above, moving, top] = new Int32Array(said.getMappedRange());
        Object.assign(now, { above, moving, top: top / 256 / S, step: of });
        said.unmap(), reading = false;
      });
    },
  };
}
