// @ts-check
// How the fireworks are drawn: a night over a river. frame(p, t) is a plain list of what to draw at second t; film.js (WebGL2) and record.py (this Mac's graphics chip) only carry it out.
// Nothing is simulated step by step: a spark's place comes from its number and its age alone, so any second can be drawn by itself.
import { SHAPES, WATER, dice } from "./plan.js";
/** @typedef {import("./plan.js").Shell} Shell */
/** @typedef {ReturnType<typeof import("./plan.js").plan>} Plan */
/** @typedef {{ into: string, clear?: boolean, program?: string, blend?: "add" | "over", vertices?: number, instances?: number, set?: Record<string, number | number[]>, from?: Record<string, string> }} Pass */

/** What is drawn into, and how many times smaller than the picture. */
export const TARGETS = { smoke: 2, sky: 1, b1: 2, b2: 4, b3: 8, b4: 16, b5: 32, b6: 64 };
export const STARS_WIDE = 256;
/** A month's color. A shell's heart has the next month's, and one that already wears the next month's has its own month's for a heart. */
const MONTH = [[1, .76, .46], [.50, .20, 1], [.12, 1, .34], [1, .22, .46], [.06, .85, .85], [1, .78, .14], [1, .08, .05], [.62, .84, 1], [1, .14, .70], [1, .52, .08], [.12, .30, 1], [1, .50, .11], [1, .90, .74]];
/** @param {Shell} s @returns {[number[], number[]]} its color, its heart's */
const colors = (s) => s.day === 0 ? [MONTH[0], [1, .46, .09]] : s.next ? [MONTH[(s.month + 1) % 12], MONTH[s.month]] : [MONTH[s.month], MONTH[s.month + 1]];
const NOISE = `uint bits(uvec2 q) { q = 1103515245u * ((q >> 1u) ^ q.yx); uint n = 1103515245u * (q.x ^ (q.y >> 3u)); return n ^ (n >> 16); } float n1(vec2 p) { return float(bits(uvec2(ivec2(p) + 65536)) >> 8) / 16777216.; }
float slope(vec2 i, vec2 f) { float a = n1(i) * 6.2832; return dot(vec2(cos(a), sin(a)), f); }
float n2(vec2 p) { vec2 i = floor(p), f = p - i, u = f * f * f * (f * (f * 6. - 15.) + 10.); return .5 + .72 * mix(mix(slope(i, f), slope(i + vec2(1, 0), f - vec2(1, 0)), u.x), mix(slope(i + vec2(0, 1), f - vec2(0, 1)), slope(i + 1., f - 1.), u.x), u.y); }`;
/** The way of a star: thrown out, held by the air, pulled down, carried by the wind; the last day's hang, and come to rest as the new year. */
const STAR = `uniform float t, k, life, trail, reach, wide, settle, heart; uniform vec2 at; uniform int n, seed, shape; uniform vec3 A, B; uniform highp sampler2D stars;
const vec2 WIND = vec2(44., 0.);
uint mixed(uint x) { x ^= x >> 16; x *= 0x7feb352du; x ^= x >> 15; x *= 0x846ca68bu; return x ^ (x >> 16); } float r(int i, int s) { return float(mixed(uint(i) * 1664525u + uint(s) * 7919u + uint(seed) * 104729u) >> 8) / 16777216.; }
vec3 ball(float i, float n) { float z = 1. - 2. * (i + .5) / n, a = i * 2.39996323; return vec3(sqrt(1. - z * z) * vec2(cos(a), sin(a)), z); }
mat3 turned(vec3 a) { vec3 c = cos(a), s = sin(a); return mat3(c.y*c.z, c.y*s.z, -s.y, s.x*s.y*c.z-c.x*s.z, s.x*s.y*s.z+c.x*c.z, s.x*c.y, c.x*s.y*c.z+s.x*s.z, c.x*s.y*s.z-s.x*c.z, c.x*c.y); }
struct Star { vec3 go, then; float life, splits; bool heart; };
Star star(int i) {
  Star q; vec3 d, off = vec3(r(i, 2), r(i, 3), r(i, 4)) - .5; float fast = .93 + .14 * r(i, 1); q.heart = false; q.then = vec3(0.); q.splits = 99.;
  if (shape == ${at("palm")}) { d = ball(mod(float(i), 15.), 15.) + .10 * off; fast = .35 + .7 * sqrt(r(i, 5)); }
  else if (shape == ${at("ring")} && r(i, 6) > .34) { float a = float(i) * 2.39996323; d = vec3(cos(a), sin(a), .04 * off.x); }
  else if (shape == ${at("crossette")}) { int p = i / 8; float a = 1.5708 * float((i / 2) % 4) + 6.2832 * r(p, 30); d = ball(float(p), ceil(float(n) / 8.)); vec3 u = normalize(cross(d, vec3(.31, .87, .39))), w = cross(d, u); fast = .74 + .1 * r(p, 31) + .05 * float(i % 2); q.then = (cos(a) * u + sin(a) * w) * reach * k * (.40 + .13 * float(i % 2)); q.splits = life * (.24 + .05 * r(p, 32)); }
  else { d = ball(float(i), float(n)) + .05 * off; q.heart = shape == ${at("ring")} || ((shape == ${at("chrysanthemum")} || shape == ${at("peony")}) && r(i, 6) < heart); if (q.heart) fast *= shape == ${at("ring")} ? .42 : .5 + .5 * (heart - .27); if (shape == ${at("willow")}) fast *= .72 + .36 * r(i, 5); }
  vec3 way = vec3(r(0, 90), r(0, 91), r(0, 92)); mat3 m = turned(shape == ${at("ring")} ? (way - .5) * vec3(1.9, 1.9, 6.) : way * 6.2832); // (a ring never edge on: a stick)
  q.go = m * d * fast * reach * k; q.then = m * q.then; q.life = life * (.72 + .42 * r(i, 8)) * (q.heart ? .85 : 1.); return q;
}
vec2 place(Star q, float a, int i, out float near) {
  float e = (1. - exp(-k * a)) / k, late = max(0., a - q.splits); vec3 go = q.go * e + q.then * (1. - exp(-k * late)) / k; near = 1. + go.z / 2600.; vec2 p = at + (go.xy + (vec2(0., settle > 0. ? 120. : 300.) / k + WIND) * (a - e)) * near; if (settle == 0.) return p;
  vec2 to = texelFetch(stars, ivec2(i % ${STARS_WIDE}, i / ${STARS_WIDE}), 0).xy; float s = clamp((a - settle * (1. + .32 * r(i, 20))) / (settle * .72), 0., 1.); s = s * s * s * (s * (s * 6. - 15.) + 10.); return mix(p, to, s) + vec2(1., .4) * sin(s * 3.14159) * 70. * (r(i, 21) - .5);
}`;
const FULL = `out vec2 uv; void main() { uv = vec2(gl_VertexID % 2, gl_VertexID / 2); gl_Position = vec4(uv * 2. - 1., 0., 1.); }`, PLACE = `gl_Position = vec4(xy.x / 540. - 1., 1. - xy.y / 720., 0., 1.);`;
/** Vertex and fragment shader of each, without the version line, which is the player's. @type {Record<string, [string, string]>} */
export const PROGRAMS = {
  trail: [`${STAR} uniform int joints; out vec3 hue; out float edge;
void main() {
  int i = gl_InstanceID; Star q = star(i); float s = float(gl_VertexID / 2) / float(joints), born = .014 * r(i, 11), ends = settle > 0. ? 1e3 : q.life, tail = trail * (.8 + .4 * r(i, 12)), a = clamp(t - s * tail, born, ends); edge = float(gl_VertexID % 2) * 2. - 1.; hue = vec3(0.); gl_Position = vec4(9.);
  if (t < born || t - tail >= ends) return; // (all of a trail or none: one corner left out pulls it across the sky)
  float near, near2, old = settle > 0. ? min(.55, a / q.life) : a / ends; vec2 p = place(q, a, i, near), v = place(q, a + .004, i, near2) - p, xy = p + vec2(-v.y, v.x) / max(length(v), 1e-4) * edge * wide * near * mix(1., .45, s); ${PLACE}
  vec3 own = q.heart ? B : A; hue = mix(mix(vec3(1., .88, .70), own, smoothstep(0., .09, old)), vec3(.55, .16, .04), smoothstep(.62, 1., old) * .8);
  float glow = exp(-2.2 * s) * (1. - smoothstep(.55, 1., old)) * (.42 + 1.5 * exp(-14. * s)) * mix(.35, 1., smoothstep(0., .12, old)) * mix(.62, 1., smoothstep(90., 330., reach)); // (a small shell's sparks lie closer)
  if (shape == ${at("palm")}) glow *= mix(.28, .9, smoothstep(.12, .6, old)); else if (shape == ${at("ring")}) glow *= mix(.55, 1., smoothstep(.1, .5, old)); // (their sparks fly in bundles, too bright while they are close together)
  if (shape == ${at("willow")}) glow *= .55 + .9 * step(.45, r(i * 61 + int(a * 34.), 13));
  if (shape == ${at("crackle")} && t > q.life * .5) glow *= s < .1 ? 5. * step(.80, r(i * 61 + int(t * 24.), 14)) : .5; else if (old > .7) glow *= .35 + 1.3 * r(i * 61 + int(t * 30.), 14);
  if (settle > 0.) glow = mix(glow, .0, smoothstep(settle * 1.7, settle * 2.1, t));
  hue *= glow;
}`, `in vec3 hue; in float edge; out vec4 o; void main() { o = vec4(hue * exp(-3.2 * edge * edge), 1.); }`],
  ember: [`${STAR} out vec3 hue; out vec2 q_;
void main() { int i = gl_InstanceID; Star q = star(i); float near, on = smoothstep(settle * .9, settle * 1.8, t); q_ = vec2(gl_VertexID % 2, gl_VertexID / 2) * 2. - 1.; vec2 xy = place(q, t, i, near) + q_ * wide * (.75 + .5 * r(i, 24)); ${PLACE} hue = mix(q.heart ? B : A, vec3(1., .56, .16), .5) * on * (.62 + .55 * r(i, 23) + .5 * pow(.5 + .5 * sin(t * (2.2 + 3. * r(i, 22)) + 6.2832 * r(i, 15)), 6.)); }`, `in vec3 hue; in vec2 q_; out vec4 o; void main() { float d = dot(q_, q_); o = vec4(hue * (1.9 * exp(-16. * d) + .30 * exp(-4. * d)) * smoothstep(1., .6, d), 1.); }`],
  rise: [`uniform vec2 foot, top; uniform float up, tail, lean, wide; out float s; void main() { s = float(gl_VertexID / 2) / 27.; s *= s; float p = clamp(up - s * tail, 0., .985), e = 1. - pow(1. - p, 2.2); vec2 xy = vec2(mix(foot.x, top.x, pow(e, 1.3)) + 5. * sin(p * 9. + lean) * (1. - p) + (float(gl_VertexID % 2) * 2. - 1.) * wide * (1. - .8 * s), mix(foot.y, top.y, e)); ${PLACE} }`, `in float s; uniform float on; out vec4 o; void main() { o = vec4(vec3(1.9, 1.05, .30) * (exp(-4. * s) + 3. * exp(-40. * s)) * smoothstep(1., .7, s) * (1. - s * .3 * sin(s * 90.)) * on, 1.); }`],
  flash: [`uniform vec2 c; uniform float w; out vec2 q_; void main() { q_ = vec2(gl_VertexID % 2, gl_VertexID / 2) * 2. - 1.; vec2 xy = c + q_ * w; ${PLACE} }`, `in vec2 q_; uniform vec3 color; out vec4 o; void main() { o = vec4(color * pow(max(0., 1. - length(q_)), 3.), 0.); }`],
  smoke: [`uniform vec2 c; uniform float w; out vec2 q_, xy; void main() { q_ = vec2(gl_VertexID % 2, gl_VertexID / 2) * 2. - 1.; xy = c + q_ * w; ${PLACE} }`, `in vec2 q_, xy; uniform float dense, drift; uniform vec3 light[12], color[12]; out vec4 o; ${NOISE}
void main() { float d = length(q_); if (d > 1.) discard; vec2 p = q_ * 1.7 + drift, bent = p + .55 * vec2(n2(p * 1.3 + 7.), n2(p * 1.3 + 31.)); float thick = .55 * n2(bent * 1.4) + .27 * n2(bent * 3.1 + 9.) + .13 * n2(bent * 6.7 + 4.) + .05 * n2(bent * 14. + 2.), body = smoothstep(1., .0, d) * smoothstep(.30, .80, thick + .24 * (1. - d)) * dense;
  vec3 l = vec3(.004, .005, .009); for (int i = 0; i < 12; i++) { vec2 v = (light[i].xy - xy) / light[i].z; l += color[i] / (1. + 6. * dot(v, v)); } o = vec4(l * body, body); }`],
  down: [FULL, `in vec2 uv; uniform sampler2D a; uniform vec2 px; out vec4 o; void main() { o = (texture(a, uv + px * vec2(-1, -1)) + texture(a, uv + px * vec2(1, -1)) + texture(a, uv + px * vec2(-1, 1)) + texture(a, uv + px)) * .125 + texture(a, uv) * .5; }`],
  night: [FULL, `in vec2 uv; uniform sampler2D sky, smoke, words, b1, b2, b3, b4, b5, b6; uniform float t, says; out vec4 o; const float WATER = ${WATER}.; ${NOISE}
vec3 night(vec2 u) { vec4 s = texture(smoke, u); return mix(vec3(.0006, .0010, .0040), vec3(.0050, .0065, .0170), pow(clamp(1. - u.y, 0., 1.), 1.8)) * (1. - s.a) + s.rgb + texture(sky, u).rgb * (1. - .35 * s.a) + texture(b1, u).rgb * .10 + texture(b2, u).rgb * .11 + texture(b3, u).rgb * .09 + texture(b4, u).rgb * .065 + texture(b5, u).rgb * .05 + texture(b6, u).rgb * .03; }
void main() {
  float y = (1. - uv.y) * 1440., land = WATER - 5. - 22. * n2(vec2(uv.x * 7., 3.)) - 9. * n2(vec2(uv.x * 31., 5.)) - 4. * n2(vec2(uv.x * 110., 9.)); vec3 c;
  if (y < land) c = night(uv); else if (y < WATER) c = vec3(.0014, .0018, .0036) + .035 * texture(b5, vec2(uv.x, 1. - (land - 40.) / 1440.)).rgb;
  else { float down = y - WATER, z = 1. / (down + 16.); c = vec3(0.); for (int i = 0; i < 9; i++) { float f = float(i), wave = n2(vec2(uv.x * 1080. * z * 2.0 + f * 3.1, 1100. * z + t * 1.1 + f * .7)) - .5; c += min(night(vec2(uv.x + wave * (.012 + .030 * down / 310.), 1. - (WATER - 8. - down * (1.75 + f * .055) + wave * (14. + .16 * down)) / 1440.)), vec3(5.)); } c = c / 9. * vec3(.58, .64, .74) * mix(1., .55, down / 310.) * mix(1., mix(.28, 1., smoothstep(70., 130., down - 56. * max(0., says - 1.))), min(says, 1.)); }
  float m = max(c.r, max(c.g, c.b)); c = mix(c, vec3(m), .40 * smoothstep(2.4, 11., m)); c = pow(1. - exp(-1.5 * c), vec3(1. / 2.2)); c += (n1(gl_FragCoord.xy) + n1(gl_FragCoord.yx + 71.) - 1.) / 210.; vec4 w = texture(words, vec2(uv.x, 1. - uv.y)); o = vec4(mix(c, w.rgb, w.a), 1.); }`],
};
function at(/** @type {string} */ name) { return SHAPES.findIndex(([q]) => q === name); }

/** Where the last day's sparks come to rest: 2027 in strokes several stars wide. @param {number} n @returns {Float32Array} pairs, STARS_WIDE to a row */
export function newYear(n) {
  const arc = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ rx, /** @type {number} */ ry, /** @type {number} */ a, /** @type {number} */ b) => Array.from({ length: 41 }, (_, i) => { const q = (a + (b - a) * i / 40) * Math.PI / 180; return [x + rx * Math.cos(q), y + ry * Math.sin(q)]; });
  const two = [...arc(50, 47, 42, 45, 195, 392), [6, 200], [98, 200]], zero = arc(50, 101, 43, 99, -90, 270), seven = [[4, 4], [97, 4], [38, 200]], size = 1.8, gap = 124 * size, left = 540 - 1.5 * gap - 51 * size, roll = dice(27), lines = [two, zero, two, seven].map((g, j) => g.map(([x, y]) => [left + j * gap + x * size, 575 + y * size]));
  const long = lines.map((l) => l.slice(1).reduce((m, q, i) => m + Math.hypot(q[0] - l[i][0], q[1] - l[i][1]), 0)), all = long.reduce((a, b) => a + b), out = new Float32Array(Math.ceil(n / STARS_WIDE) * STARS_WIDE * 2), order = Array.from({ length: n }, (_, i) => i); for (let i = n - 1; i > 0; i--) { const j = Math.floor(roll() * (i + 1)); [order[i], order[j]] = [order[j], order[i]]; }
  for (let i = 0; i < n; i++) { let far = (i + .5) / n * all, g = 0; while (far > long[g]) far -= long[g++]; const l = lines[g]; let k = 0, step = 0; while (k < l.length - 2 && far > (step = Math.hypot(l[k + 1][0] - l[k][0], l[k + 1][1] - l[k][1]))) { far -= step; k++; } const [ax, ay] = l[k], [bx, by] = l[k + 1], q = Math.hypot(bx - ax, by - ay) || 1, off = ((i * .618034) % 1 - .5) * 46, u = Math.min(1, far / q); out[order[i] * 2] = ax + (bx - ax) * u - (by - ay) / q * off; out[order[i] * 2 + 1] = ay + (by - ay) * u + (bx - ax) / q * off; }
  return out;
}

const MONTHS = "January February March April May June July August September October November December".split(" ");
/** @param {Plan} p @param {number} t @param {number[]} sent @returns {{ passes: Pass[], words: { text: string, x: number, y: number, size: number, align: "left" | "right" | "center", on: number }[] }} */
export function frame(p, t, sent) {
  const last = p.count.length - 1, big = p.at[p.biggest], live = p.shells.filter((s) => t >= s.t && t < s.t + s.life * 1.2 + (s.reach > 200 ? 2.4 : 1.5) || (s.day === last && t >= s.t)), nearness = (/** @type {Shell} */ s) => Math.min(1, s.reach / 330);
  /** @type {Pass[]} */ const passes = [{ into: "smoke", clear: true }];
  // each burst lights the smoke around it, its own and its neighbors'
  const lights = live.filter((s) => t < s.t + s.life).map((s) => { const a = t - s.t, on = nearness(s) * (1 - Math.exp(-a * 30)) * (1.0 * Math.exp(-a * 9) + .62 * Math.max(0, 1 - a / s.life) ** 1.3); return { on, light: [s.x, s.y, s.reach * 1.05], color: colors(s)[0].map((c) => c * on * .75) }; }).sort((a, b) => b.on - a.on).slice(0, 12); if (t > p.at[last] + 2.2) for (const x of [250, 540, 830]) lights.unshift({ on: 1, light: [x, 740, 330], color: [.20, .085, .02].map((c) => c * Math.min(1, (t - p.at[last] - 2.2) / 1.2)) }); lights.splice(12);
  while (lights.length < 12) lights.push({ on: 0, light: [0, 0, 1], color: [0, 0, 0] });
  const light = lights.flatMap((q) => q.light), color = lights.flatMap((q) => q.color);
  for (const s of live) { const a = t - s.t, roll = dice(s.seed), all = s.day === last ? 11 : s.life * 1.2 + (s.reach > 200 ? 2.4 : 1.5); for (let j = 0; j < (s.reach > 200 ? 7 : 4); j++) { const way = roll() * 6.2832, q = (.1 + .6 * roll()) * (1 - Math.exp(-2.4 * a)) * s.reach, drift = roll() * 50; const dense = .46 * Math.min(1, a * 4) * Math.max(0, 1 - a / all) ** 1.4; if (dense > .004) passes.push({ into: "smoke", program: "smoke", blend: "over", vertices: 4, set: { c: [s.x + Math.cos(way) * q + (s.day === last ? 8 : 48) * a, s.y + Math.sin(way) * q * .8 + 8 * a], w: s.reach * (.26 + .36 * Math.sqrt(a)), dense, drift: drift + .10 * a, light, color } }); } }
  passes.push({ into: "sky", clear: true });
  for (const s of p.shells) if (s.rise && t > s.t - s.rise && t < s.t + .2) passes.push({ into: "sky", program: "rise", blend: "add", vertices: 56, set: { foot: [s.x + 60 * Math.sin(s.seed * 2.4), WATER - 6], top: [s.x, s.y], up: (t - s.t + s.rise) / s.rise, tail: (.016 + .52 * (s.reach / 500) ** 4) / s.rise, wide: 1.4 + s.reach / 130, lean: s.seed, on: Math.min(1, 1 - (t - s.t) / .2) } });
  // a great one lights the air on its way up
  for (const s of p.shells) if (s.reach > 400 && s.rise && t > s.t - s.rise && t < s.t) { const e = 1 - (1 - Math.min(.985, (t - s.t + s.rise) / s.rise)) ** 2.2, x = s.x + 60 * Math.sin(s.seed * 2.4); passes.push({ into: "sky", program: "flash", blend: "add", vertices: 4, set: { c: [x + (s.x - x) * e ** 1.3, WATER - 6 + (s.y - WATER + 6) * e], w: 340, color: [.10, .048, .015] } }); }
  for (const s of live) {
    const a = t - s.t, stays = s.day === last, [A, B] = colors(s), settle = stays ? 1.55 : 0, set = { t: a, k: s.k, life: s.life, trail: s.trail, reach: s.reach, shape: s.shape, at: [s.x, s.y], n: s.n, seed: s.seed, A, B, settle, heart: s.day ? .27 : .46 };
    if (a < .35) passes.push({ into: "sky", program: "flash", blend: "add", vertices: 4, set: { c: [s.x, s.y], w: s.reach * (.22 + .63 * Math.min(1, a / .09)), color: A.map((c) => (.12 + .88 * c) * 1.3 * nearness(s) * (1 - Math.exp(-a * 60)) * Math.exp(-a * 15)) } });
    if (stays ? a < settle * 2.1 : a < s.life * 1.2 + s.trail) { const joints = s.reach > 200 ? 16 : 10; passes.push({ into: "sky", program: "trail", blend: "add", vertices: 2 * joints + 2, instances: s.n, set: { ...set, joints, wide: .95 + 1.45 * Math.min(1, s.reach / 420) }, from: { stars: "stars" } }); }
    if (stays && a > settle * .9) passes.push({ into: "sky", program: "ember", blend: "add", vertices: 4, instances: s.n, set: { ...set, wide: 17 }, from: { stars: "stars" } });
  }
  /** @type {[string, string, number][]} */ const chain = [["sky", "b1", 1], ["b1", "b2", 2], ["b2", "b3", 4], ["b3", "b4", 8], ["b4", "b5", 16], ["b5", "b6", 32]]; for (const [a, into, by] of chain) passes.push({ into, program: "down", vertices: 4, set: { px: [by / 1080, by / 1440] }, from: { a } });
  const done = t - p.at[last] - 3.1, rule = Math.min(1, (p.at[p.biggest - 1] + 1.2 - t) / .5), words = []; // (rule: the two lines of what is counted)
  passes.push({ into: "screen", program: "night", vertices: 4, set: { t: t + 10, says: Math.max(0, Math.min(1, 1 - done / .5)) + Math.max(0, rule, t >= big && t < p.at[p.biggest + 1] ? 1 : 0) }, from: { sky: "sky", smoke: "smoke", words: "words", b1: "b1", b2: "b2", b3: "b3", b4: "b4", b5: "b5", b6: "b6" } });
  const day = Math.max(0, p.at.findLastIndex((v) => v <= t)), d = new Date(Date.UTC(2026, 0, 1 + day)), left = /** @type {const} */ ("left"), right = /** @type {const} */ ("right"), center = /** @type {const} */ ("center");
  if (t < p.over) words.push({ text: `${MONTHS[d.getUTCMonth()]} ${d.getUTCDate()}`, x: 64, y: 1200, size: 46, align: left, on: Math.min(1, (p.over - t) / .4) });
  // What is counted stands there all year, until the dark before the biggest day.
  if (rule > 0) ["1 firework = 1 day", "1 spark = 1,000 bitcoin sent"].forEach((text, i) => words.push({ text, x: 1016, y: 1200 + 54 * i, size: 46, align: right, on: rule })), words.push({ text: "2026", x: 64, y: 1254, size: 46, align: left, on: rule }); else if (t >= big && t < p.at[p.biggest + 1]) words.push({ text: `${Math.round(sent[p.biggest]).toLocaleString("en-US")} bitcoin sent`, x: 1016, y: 1200, size: 46, align: right, on: 1 }, { text: `${p.times} times an ordinary day`, x: 1016, y: 1246, size: 34, align: right, on: 1 });
  if (done > 0) words.push({ text: "Happy New Year", x: 540, y: 470, size: 92, align: center, on: Math.min(1, done / .5) }); if (done > .5) words.push({ text: "Bitview", x: 540, y: 262, size: 54, align: center, on: Math.min(1, (done - .5) / .5) });
  return { passes, words };
}
