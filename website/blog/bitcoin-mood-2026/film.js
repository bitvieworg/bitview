// @ts-check
// Bitcoin's 2026, a marble for every day: each falls into the glass of its day's mood. The marbles really fall and pile up (fall), and are drawn in the light of a window (room).
// A picture depends on its second alone. The film on X is the same year with the same glasses, path traced.
const FACE = "Strong, Arial, sans-serif", YEAR = 2026, POUR = .6, POURED = 9.4, LAND = .55, END = 14;
/** The moods from best to worst, as the glasses stand: each one's number in the series, its name, its color (OKLCH). */
const MOODS = /** @type {[number, string, number[]][]} */ ([[0, "Optimism", [.72, .19, 150]], [3, "Hope", [.72, .13, 195]], [1, "Calm", [.80, .17, 122]], [6, "Relief", [.62, .17, 262]], [4, "Doubt", [.60, .02, 250]], [2, "Anxiety", [.84, .16, 88]], [5, "Worry", [.74, .18, 55]], [7, "Apathy", [.68, .20, 350]], [8, "Fear", [.57, .23, 27]]]);
/** How far apart the glasses stand, how high they are, how far the glass is from their middle: in marbles. */
const PITCH = 4.02, TALL = 22, WIDE = 1.7;

/** @param {OffscreenCanvasRenderingContext2D | CanvasRenderingContext2D} c four wide and five high @param {(id: string) => Promise<number[]>} read a served series by day, from 2009 */
export async function film(c, read) {
  const W = 1080, H = 1350, INK = "#1b1512", first = (Date.UTC(YEAR, 0, 1) - Date.UTC(2009, 0, 1)) / 864e5;
  const glass = (await read("mobile_pendulum_mood")).slice(first, first + (Date.UTC(YEAR + 1, 0, 1) - Date.UTC(YEAR, 0, 1)) / 864e5).map((m) => MOODS.findIndex(([n]) => n === m)), days = MOODS.map((_, k) => glass.filter((g) => g === k).length);
  await new FontFace("Strong", "url(/assets/home/fonts/strong.woff2)").load().then((face) => /** @type {any} */ (globalThis.document ?? self).fonts.add(face), reportError);
  const born = glass.map((_, i) => POUR + (POURED - POUR) * i / glass.length), places = fall(glass, born), ease = (/** @type {number} */ x) => { x = Math.max(0, Math.min(1, x)); return x * x * (3 - 2 * x); };
  let paint = room(glass);
  if (!paint) return null;
  const say = (/** @type {string} */ text, /** @type {number} */ size, /** @type {number} */ y, /** @type {number} */ shown) => { if (shown <= 0) return; c.globalAlpha = shown; c.font = `${size}px ${FACE}`; c.fillStyle = INK; if (54 + c.measureText(text).width > W) throw new Error(`"${text}" runs out of the picture`); c.fillText(text, 54, y); };
  const count = (/** @type {number} */ n) => `${n} day${n === 1 ? "" : "s"}`, full = POURED + LAND;
  return {
    seconds: END,
    draw: (t) => {
      const k = c.canvas.width / W; c.setTransform(k, 0, 0, k, 0, 0); c.globalAlpha = 1; c.textAlign = "left";
      const seen = paint?.(t, places) ?? (paint = room(glass))?.(t, places); // (a graphics card that dropped the room is asked for another)
      if (!seen) return;
      c.drawImage(seen, 0, 0, W, H);
      // What it is and the month, while the year falls in; then what came of it, the worst mood and the best.
      const asked = 1 - ease((t - full + .15) / .2), month = asked * ease((t - POUR + .1) / .2);
      say(`Bitcoin’s mood in ${YEAR}`, 86, 150, asked); say("A marble for every day", 60, 228, asked);
      say(new Date(Date.UTC(YEAR, 0, 1 + Math.max(0, born.findLastIndex((b) => t >= b)))).toLocaleDateString("en-US", { month: "long", timeZone: "UTC" }), 86, 342, month);
      say(`${count(days[8])} of Fear,`, 112, 178, ease((t - full - .05) / .3)); say(`${count(days[0])} of Optimism`, 112, 296, ease((t - full - 1.25) / .3));
      c.globalAlpha = 1;
    },
  };
}

/** The marbles as they fall, bounce and pile up, worked out as far as they're asked for. A marble is 1 across and a glass stands on z = 0. @param {number[]} glass each one's @param {number[]} born when it falls */
function fall(glass, born) {
  const n = glass.length, R = WIDE - .5, G = 140, A_SECOND = 60, STEPS = 10, h = 1 / A_SECOND / STEPS, /** @type {Float32Array[]} */ at = [];
  let seed = 7; const dice = () => (seed = (seed * 1664525 + 1013904223) % 4294967296) / 4294967296;
  const piles = MOODS.map((_, k) => { const ids = [...glass.keys()].filter((i) => glass[i] === k), m = ids.length * 3; return { ids, live: 0, p: new Float64Array(m), was: new Float64Array(m), v: new Float64Array(m), near: /** @type {number[]} */ ([]) }; });
  const step = (/** @type {typeof piles[0]} */ g, /** @type {number} */ s) => {
    const { ids, p, was, v } = g;
    while (g.live < ids.length && born[ids[g.live]] <= s * h) { const a = dice() * 2 * Math.PI, r = .75 * Math.sqrt(dice()), i = g.live++ * 3; p.set([r * Math.cos(a), r * Math.sin(a), 38], i); v.set([dice() - .5, dice() - .5, -34], i); }
    const all = g.live * 3; for (let i = 0; i < all; i++) { if (i % 3 === 2) v[i] -= G * h; was[i] = p[i]; p[i] += v[i] * h; }
    // Who can touch whom until the next look.
    if (s % 3 === 0) { g.near = []; for (let i = 3; i < all; i += 3) for (let j = 0; j < i; j += 3) if (Math.abs(p[i + 2] - p[j + 2]) < 1.8 && Math.hypot(p[i] - p[j], p[i + 1] - p[j + 1]) < 1.8) g.near.push(i, j); }
    for (let round = 0; round < 2; round++) {
      for (let e = 0; e < g.near.length; e += 2) { const i = g.near[e], j = g.near[e + 1], a = p[i] - p[j], b = p[i + 1] - p[j + 1], c = p[i + 2] - p[j + 2], q = a * a + b * b + c * c; if (q >= 1 || !q) continue; const r = Math.sqrt(q), d = (1 - r) / r / 2; p[i] += a * d; p[i + 1] += b * d; p[i + 2] += c * d; p[j] -= a * d; p[j + 1] -= b * d; p[j + 2] -= c * d; }
      for (let i = 0; i < all; i += 3) { const r = Math.hypot(p[i], p[i + 1]); if (r > R) { p[i] *= R / r; p[i + 1] *= R / r; } if (p[i + 2] < .5) p[i + 2] = .5; }
    }
    // What stopped it takes its speed, and rubs.
    for (let i = 0; i < all; i += 3) { let hit = 0; for (let j = i; j < i + 3; j++) { const now = (p[j] - was[j]) / h; hit += Math.abs(now - v[j]); v[j] = now; } if (hit > 1e-3) for (let j = i; j < i + 3; j++) v[j] *= .986; }
  };
  /** Where each is at a second: x, y, z, and not a number before it falls. */
  return (/** @type {number} */ t) => {
    const f = Math.max(0, t * A_SECOND), a = Math.floor(f), b = a + 1;
    while (at.length <= b) { const from = (at.length - 1) * STEPS, now = new Float32Array(n * 3).fill(NaN); for (const g of piles) { if (at.length) for (let s = 0; s < STEPS; s++) step(g, from + s); for (let i = 0; i < g.live; i++) now.set(g.p.subarray(i * 3, i * 3 + 3), g.ids[i] * 3); } at.push(now); }
    return at[a].map((v, i) => v + (at[b][i] - v) * (f - a));
  };
}

/** The room: nine glasses on a block, a window at the left. A picture is the mean of PASSES, each with one light and its shadows, at a moment of its own and a part of a point aside: soft shade, movement and smooth edges are one thing. Null without WebGL, as in Lockdown Mode. @param {number[]} glass */
function room(glass) {
  const canvas = new OffscreenCanvas(1080, 1350), g = canvas.getContext("webgl2", { antialias: false, alpha: false });
  if (!g || !(g.getExtension("EXT_color_buffer_half_float") ?? g.getExtension("EXT_color_buffer_float"))) return null;
  const n = glass.length, MAP = 1024, REACH = 27, DEEP = 6.6, X = (/** @type {number} */ k) => (k - 4) * PITCH, HX = 4 * PITCH + 2.35, HY = 2.75;
  /** @typedef {number[]} V */
  const dot = (/** @type {V} */ a, /** @type {V} */ b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], norm = (/** @type {V} */ a) => a.map((v) => v / Math.hypot(...a)), cross = (/** @type {V} */ a, /** @type {V} */ b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  /** OKLCH as linear red, green and blue. */ const color = (/** @type {V} */ [l, c, h]) => { const a = c * Math.cos(h * Math.PI / 180), b = c * Math.sin(h * Math.PI / 180), p = (l + .3963377774 * a + .2158037573 * b) ** 3, q = (l - .1055613458 * a - .0638541728 * b) ** 3, r = (l - .0894841775 * a - 1.291485548 * b) ** 3; return [4.0767416621 * p - 3.3077115913 * q + .2309699292 * r, -1.2684380046 * p + 2.6097574011 * q - .3413193965 * r, -.0041960863 * p - .7034186147 * q + 1.707614701 * r].map((v) => Math.max(0, v)); };
  // The lights: the sun, the window, the pale side at the right, and the room from all around. Each: where from, its color, how soft.
  const LIGHTS = /** @type {[V, V, number][]} */ ([]), turn = (/** @type {number} */ i) => i * 2.39996;
  for (let i = 0; i < 4; i++) LIGHTS.push([norm([-.62 + .035 * Math.cos(turn(i)), -.72 + .035 * Math.sin(turn(i)), .66]), [1.02, .90, .74], .012]);
  for (let i = 0; i < 4; i++) LIGHTS.push([norm([-46, -30 + 5 * i, 6 + 11 * i]), [.50, .485, .46], .05]);
  for (let i = 0; i < 2; i++) LIGHTS.push([norm([50, -34, 2 + 22 * i]), [.26, .275, .30], .06]);
  for (let i = 0; i < 6; i++) { const z = .28 + .68 * (i + .5) / 6, r = Math.sqrt(1 - z * z); LIGHTS.push([[r * Math.cos(turn(i)), r * Math.sin(turn(i)), z], [.34, .345, .352], .07]); }
  const PASSES = LIGHTS.length;
  const HEAD = `#version 300 es\nprecision highp float; precision highp sampler2DShadow;\nuniform vec3 eye, R, U, F; uniform vec2 K, off; uniform vec3 L, A, B, shine; uniform float soft; const float HX = ${HX.toFixed(3)}, HY = ${HY.toFixed(3)}, DEEP = ${DEEP.toFixed(3)}, TALL = ${TALL.toFixed(3)}, REACH = ${REACH.toFixed(1)};\n`;
  const SEEN = `vec4 seen(vec3 p) { vec3 d = p - eye; float z = dot(d, F); return vec4(vec2(dot(d, R), dot(d, U)) * K + off * z, (2. * (z - 60.) / 160. - 1.) * z, z); } vec4 lit(vec3 p) { p.z -= 7.; return vec4(dot(p, A) / REACH, dot(p, B) / REACH, -dot(p, L) / 60., 1); }\n`;
  const LIGHT = `uniform sampler2DShadow map; uniform vec2 S; uniform float pass;
float dice(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
vec3 ray() { vec2 q = (gl_FragCoord.xy / S * 2. - 1. - off) / K; return F + q.x * R + q.y * U; }
void deep(float z) { gl_FragDepth = (z - 60.) / 160.; }
/** How much of this pass's light comes to a place: four looks at its shadow, turned from point to point. */
float free(vec3 p, vec3 n) {
  if (dot(n, L) <= 0.) return 0.; p += n * (.05 + soft * .8); p.z -= 7.; vec3 q = vec3(dot(p, A) / REACH, dot(p, B) / REACH, -dot(p, L) / 60.) * .5 + .5; if (max(abs(q.x - .5), abs(q.y - .5)) > .495) return 1.;
  float a = 6.283 * fract(dice(gl_FragCoord.xy) + pass * .618), s = 0.; for (int i = 0; i < 4; i++) { float b = a + float(i) * 2.4; s += texture(map, vec3(q.xy + soft * .28 * sqrt((float(i) + .5) / 4.) * vec2(cos(b), sin(b)), q.z - .0006)); } return s / 4.;
}
/** What a shining thing sees of the room that way: the window's two panes, the pale side, the walls. */
float pane(vec3 d, vec3 m, vec2 half_) { m = normalize(m); vec3 a = normalize(cross(vec3(0, 0, 1), m)), b = cross(m, a); float z = dot(d, m); if (z < .1) return 0.; vec2 q = abs(vec2(dot(d, a), dot(d, b)) / z) / half_; return smoothstep(1.06, .94, q.x) * smoothstep(1.06, .94, q.y); }
vec3 around(vec3 d) { vec3 c = mix(vec3(.40, .37, .34), vec3(.80, .80, .79), smoothstep(-.4, .7, d.z)); c += vec3(6.5, 6.1, 5.6) * (pane(d, vec3(-46, -30, 22), vec2(.11, .40)) + pane(d, vec3(-46, -17, 22), vec2(.11, .40))); return c + vec3(1.7, 1.85, 2.1) * pane(d, vec3(50, -34, 14), vec2(.06, .38)); }
float bare(float c) { return .04 + .96 * pow(1. - clamp(c, 0., 1.), 5.); }
`;
  const make = (/** @type {string} */ vertex, /** @type {string} */ fragment) => {
    const p = /** @type {WebGLProgram} */ (g.createProgram()); for (const [kind, text] of /** @type {[number, string][]} */ ([[g.VERTEX_SHADER, HEAD + SEEN + vertex], [g.FRAGMENT_SHADER, HEAD + fragment]])) { const s = /** @type {WebGLShader} */ (g.createShader(kind)); g.shaderSource(s, text); g.compileShader(s); g.attachShader(p, s); if (!g.getShaderParameter(s, g.COMPILE_STATUS) && !g.isContextLost()) throw new Error(String(g.getShaderInfoLog(s))); }
    g.bindAttribLocation(p, 0, "at"); g.bindAttribLocation(p, 1, "tint"); g.linkProgram(p); if (!g.getProgramParameter(p, g.LINK_STATUS) && !g.isContextLost()) throw new Error(String(g.getProgramInfoLog(p))); g.useProgram(p); const where = /** @type {Record<string, WebGLUniformLocation | null>} */ ({}); for (const u of ["eye", "R", "U", "F", "K", "off", "L", "A", "B", "shine", "soft", "S", "pass", "back"]) where[u] = g.getUniformLocation(p, u); g.uniform1i(g.getUniformLocation(p, "map"), 0); g.uniform1i(g.getUniformLocation(p, "names"), 1); g.uniform1i(g.getUniformLocation(p, "sum"), 2); return { p, where };
  };
  const WHOLE = "void main() { gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4. - 1., 0, 1); }", CORNER = "vec2 q = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.;";
  // The marbles: a square each, on which the ball is worked out; and the same as the light sees them.
  const balls = make(`in vec3 at, tint; out vec3 mid, own; void main() { ${CORNER} mid = at; own = tint; gl_Position = !isnan(at.x) ?seen(at + (q.x * R + q.y * U) * .53) : vec4(2, 2, 2, 1); }`, `${LIGHT} in vec3 mid, own; out vec4 o; void main() {
  vec3 d = ray(), m = eye - mid; float a = dot(d, d), b = dot(m, d), h = b * b - a * (dot(m, m) - .25); if (h < 0.) discard; float s = (-b - sqrt(h)) / a; deep(s); vec3 p = eye + d * s, n = (p - mid) * 2., v = -normalize(d); float f = free(p, n);
  vec3 c = own * (shine * f * (.12 + .88 * max(0., dot(n, L))) + own * .16 + .03) + .012; float r = min(.32, bare(dot(n, v))); o = vec4(c * (1. - r) + r * around(reflect(-v, n)) * mix(.35, 1.25, f), 1); }`);
  const ballShade = make(`in vec3 at; out vec2 k; void main() { ${CORNER} k = q; gl_Position = !isnan(at.x) ?lit(at + (q.x * A + q.y * B) * .5) : vec4(2, 2, 2, 1); }`, `in vec2 k; void main() { float r = dot(k, k); if (r > 1.) discard; gl_FragDepth = gl_FragCoord.z - sqrt(1. - r) * .5 / 120.; }`);
  // The block with the moods' names, the floor and the wall behind, which go over into each other.
  const place = make(WHOLE, `${LIGHT} uniform sampler2D names; out vec4 o; void main() {
  vec3 d = ray(), n, base = vec3(.86, .85, .825), H = vec3(HX, HY, DEEP / 2.), m = eye + vec3(0, 0, DEEP / 2.), a = (-sign(d) * H - m) / d, b = (sign(d) * H - m) / d; float s = max(a.x, max(a.y, a.z)), e = min(b.x, min(b.y, b.z)), coat = 0.;
  if (s < e) { vec3 p = m + d * s, i = max(vec3(0), abs(p) - H + .28); n = normalize(sign(p) * (i + 1e-4) * step(vec3(1e-3), i + vec3(equal(vec3(s), a)))); coat = 1.; if (n.y < -.5) { vec4 ink = texture(names, vec2(p.x / HX * .5 + .5, .5 - p.z / DEEP)); base = mix(base, ink.rgb, ink.a); } }
  else { float z = (-DEEP - eye.z) / d.z, y = (13. - eye.y) / d.y; vec3 p = eye + d * z; base = vec3(.80, .80, .785); if (d.z < 0. && p.y < 4.) { s = z; n = vec3(0, 0, 1); } else { vec2 c = vec2(4., -DEEP + 9.), q = eye.yz - c; float A2 = dot(d.yz, d.yz), B2 = dot(q, d.yz); s = (-B2 + sqrt(max(0., B2 * B2 - A2 * (dot(q, q) - 81.)))) / A2; p = eye + d * s; if (p.z > c.y) { s = y; n = vec3(0, -1, 0); } else n = vec3(0, (c - p.yz) / 9.); } }
  vec3 p = eye + d * s; deep(min(s, 219.)); float f = free(p, n); vec3 c = base * (shine * f * max(0., dot(n, L)) + .10); float r = coat * .25 * bare(dot(n, -normalize(d))); o = vec4(c + r * around(reflect(normalize(d), n)), 1); }`);
  const blockShade = make(`void main() { int f = gl_VertexID / 6, i = gl_VertexID % 6; vec2 q = vec2(i == 1 || i == 2 || i == 4 ? 1. : -1., i == 2 || i == 4 || i == 5 ? 1. : -1.); float s = f < 3 ? 1. : -1.; vec3 p = f % 3 == 0 ? vec3(s, q) : f % 3 == 1 ? vec3(q.x, s, q.y) : vec3(q, s); gl_Position = lit(p * (vec3(HX, HY, DEEP / 2.) - .06) - vec3(0, 0, DEEP / 2.)); }`, `void main() {}`);
  // A glass: its far side, then its near side, thin at the middle and dark where one looks along it.
  const glasses = make(`out float mid; void main() { ${CORNER} mid = (float(gl_InstanceID) - 4.) * ${PITCH}; gl_Position = seen(vec3(mid, 0, TALL / 2.) + q.x * R * 1.9 + q.y * vec3(0, 0, 1) * (TALL / 2. + .9)); }`, `${LIGHT} uniform float back; in float mid; out vec4 o; const float RO = ${(WIDE + .13).toFixed(2)}; void main() {
  vec3 d = ray(); vec2 m = eye.xy - vec2(mid, 0); float a = dot(d.xy, d.xy), b = dot(m, d.xy), h = b * b - a * (dot(m, m) - RO * RO); if (h < 0.) discard; float s = (-b + back * sqrt(h)) / a; vec3 p = eye + d * s; if (p.z < 0. || p.z > TALL) discard; deep(s);
  vec3 n = vec3((p.xy - vec2(mid, 0)) / RO, 0), v = -normalize(d); if (back > 0.) n = -n; float c = clamp(dot(n, v), 0., 1.), edge = smoothstep(.36, .10, c), lip = smoothstep(.17, .08, abs(p.z - TALL + .10)), foot_ = smoothstep(.22, .0, p.z), r = bare(c) * .55; vec3 e = around(reflect(-v, n));
  vec3 rim = mix(vec3(.16, .13, .11), vec3(.80, .79, .76), smoothstep(-.2, .9, n.x * -back) * .8); float side = n.x * -back, streak = .30 * smoothstep(.10, .0, abs(side + .62)) * step(back, 0.) + .16 * smoothstep(.05, .0, abs(side - .74)) * step(back, 0.); float dark = max(edge * .62, lip * (.42 + .4 * edge)) + foot_ * .10, light = min(.6, r * max(e.r - .7, 0.) * .34); o = vec4(rim * dark + e / max(e.r, 1.) * 1.05 * light, dark + light + .012 + streak) + vec4(vec3(1.05) * streak, 0); }`);
  const last = make(WHOLE, `uniform sampler2D sum; uniform vec2 S; out vec4 o; void main() { vec3 c = texture(sum, gl_FragCoord.xy / S).rgb * vec3(1.14, 1.16, 1.165); float x = min(c.r, min(c.g, c.b)), off_ = x < .08 ? x - 6.25 * x * x : .04; c -= off_; float p = max(c.r, max(c.g, c.b)); if (p > .76) { float q = 1. - .0576 / (p - .52); c *= q / p; c = mix(vec3(q), c, 1. / (.15 * (p - q) + 1.)); } o = vec4(mix(12.92 * c, 1.055 * pow(max(c, 0.), vec3(1. / 2.4)) - .055, step(.0031308, c)), 1); }`);
  // The names, as a picture on the block's front: each under its glass in its color, darker.
  const sign = new OffscreenCanvas(2048, Math.round(2048 * DEEP / HX / 2)), w = /** @type {OffscreenCanvasRenderingContext2D} */ (sign.getContext("2d")), unit = 1024 / HX; w.font = `${1.56 * unit}px ${FACE}`; w.textAlign = "center";
  MOODS.forEach(([, name, [, c, h]], k) => { const wide = w.measureText(name).width / 2 / unit, x = Math.max(.7 - HX + wide, Math.min(HX - .7 - wide, X(k))); w.fillStyle = `oklch(.56 ${Math.min(c, .15)} ${h})`; w.fillText(name, (x + HX) * unit, (k % 2 ? 2.15 : 4.15) * unit); if (k % 2 === 0) w.fillRect((X(k) + HX - .035) * unit, .55 * unit, .07 * unit, 2.2 * unit); });
  const texture = (/** @type {number} */ unit_, /** @type {number} */ near) => { g.activeTexture(g.TEXTURE0 + unit_); const t = g.createTexture(); g.bindTexture(g.TEXTURE_2D, t); for (const [k, v] of [[g.TEXTURE_MIN_FILTER, near], [g.TEXTURE_MAG_FILTER, g.LINEAR], [g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE]]) g.texParameteri(g.TEXTURE_2D, k, v); return t; };
  texture(1, g.LINEAR_MIPMAP_LINEAR); g.texImage2D(g.TEXTURE_2D, 0, g.SRGB8_ALPHA8, g.RGBA, g.UNSIGNED_BYTE, sign); g.generateMipmap(g.TEXTURE_2D);
  const map = texture(0, g.LINEAR); g.texImage2D(g.TEXTURE_2D, 0, g.DEPTH_COMPONENT24, MAP, MAP, 0, g.DEPTH_COMPONENT, g.UNSIGNED_INT, null); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_COMPARE_MODE, g.COMPARE_REF_TO_TEXTURE);
  const dark = g.createFramebuffer(); g.bindFramebuffer(g.FRAMEBUFFER, dark); g.framebufferTexture2D(g.FRAMEBUFFER, g.DEPTH_ATTACHMENT, g.TEXTURE_2D, map, 0);
  const one = g.createFramebuffer(), all = g.createFramebuffer(), sheet = texture(3, g.NEAREST), depth = g.createRenderbuffer(), sum = texture(2, g.NEAREST), copy = make(WHOLE, `uniform sampler2D sheet; uniform vec2 S; out vec4 o; void main() { o = vec4(texture(sheet, gl_FragCoord.xy / S).rgb, 1) / ${PASSES}.; }`); g.uniform1i(g.getUniformLocation(copy.p, "sheet"), 3);
  const size = (/** @type {number} */ wide) => { canvas.width = wide; canvas.height = wide * 1.25; for (const [unit_, t, to] of /** @type {const} */ ([[3, sheet, one], [2, sum, all]])) { g.activeTexture(g.TEXTURE0 + unit_); g.bindTexture(g.TEXTURE_2D, t); g.texImage2D(g.TEXTURE_2D, 0, g.RGBA16F, wide, wide * 1.25, 0, g.RGBA, g.HALF_FLOAT, null); g.bindFramebuffer(g.FRAMEBUFFER, to); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, t, 0); } g.bindRenderbuffer(g.RENDERBUFFER, depth); g.renderbufferStorage(g.RENDERBUFFER, g.DEPTH_COMPONENT24, wide, wide * 1.25); g.bindFramebuffer(g.FRAMEBUFFER, one); g.framebufferRenderbuffer(g.FRAMEBUFFER, g.DEPTH_ATTACHMENT, g.RENDERBUFFER, depth); };
  size(1080);
  const where = g.createBuffer(), tints = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, tints); g.bufferData(g.ARRAY_BUFFER, new Float32Array(glass.flatMap((k) => color(MOODS[k][2]))), g.STATIC_DRAW); g.vertexAttribPointer(1, 3, g.FLOAT, false, 0, 0); g.vertexAttribDivisor(1, 1); g.enableVertexAttribArray(1);
  g.bindBuffer(g.ARRAY_BUFFER, where); g.vertexAttribPointer(0, 3, g.FLOAT, false, 0, 0); g.vertexAttribDivisor(0, 1); g.enableVertexAttribArray(0);
  let before = 0, gap = 0, slow = false; // (how far the film goes from picture to picture, over the last ten or so)
  return (/** @type {number} */ t, /** @type {(t: number) => Float32Array} */ places) => {
    if (g.isContextLost()) return null;
    // Half as wide while it plays on a device that can't keep up; the last picture, which stays, is always whole.
    const step = t - before; before = t; if (step > 0 && step < .2) slow ||= (gap += (step - gap) / 10) > .04;
    const wide = slow && t < END ? 540 : 1080; if (canvas.width !== wide) size(wide);
    const S = [canvas.width, canvas.height], sway = .045 * Math.sin(2 * Math.PI * t / END), up = 20 * Math.PI / 180, F = [-Math.sin(sway) * Math.cos(up), Math.cos(sway) * Math.cos(up), -Math.sin(up)], eye = F.map((v, i) => [0, 0, 12.6][i] - 110 * v), R = norm(cross(F, [0, 0, 1])), U = cross(R, F), k = 110 / 19.7;
    const use = (/** @type {ReturnType<typeof make>} */ { p, where: u }, /** @type {number} */ i) => { g.useProgram(p); const [L, shine, soft] = LIGHTS[i], A = norm(cross([.1, .2, 1], L)); for (const [name, v] of /** @type {[string, V][]} */ ([["eye", eye], ["R", R], ["U", U], ["F", F], ["L", L], ["A", A], ["B", cross(L, A)], ["shine", shine.map((v) => v * PASSES / 4)]])) g.uniform3fv(u[name], v); g.uniform2f(u.K, k, k * .8); g.uniform2f(u.off, ((i * .7549 + .5) % 1 - .5) * 2 / S[0], ((i * .5698 + .5) % 1 - .5) * 2 / S[1]); g.uniform1f(u.soft, soft); g.uniform1f(u.pass, i); g.uniform2fv(u.S, S); };
    for (let i = 0; i < PASSES; i++) {
      // (the lights take turns through the moment the picture lasts)
      const p = places(Math.max(0, Math.min(END, t + ((i * 7 % PASSES + .5) / PASSES - .5) / 60))); for (let j = 0; j < n; j++) p[j * 3] += X(glass[j]); g.bufferData(g.ARRAY_BUFFER, p, g.STREAM_DRAW);
      g.disable(g.BLEND); g.enable(g.DEPTH_TEST); g.depthMask(true); g.bindFramebuffer(g.FRAMEBUFFER, dark); g.viewport(0, 0, MAP, MAP); g.clear(g.DEPTH_BUFFER_BIT); use(blockShade, i); g.drawArrays(g.TRIANGLES, 0, 36); use(ballShade, i); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, n);
      g.bindFramebuffer(g.FRAMEBUFFER, one); g.viewport(0, 0, S[0], S[1]); g.clear(g.DEPTH_BUFFER_BIT); use(balls, i); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, n); use(place, i); g.drawArrays(g.TRIANGLES, 0, 3);
      g.enable(g.BLEND); g.depthMask(false); g.blendFunc(g.ONE, g.ONE_MINUS_SRC_ALPHA); use(glasses, i); for (const side of [1, -1]) { g.uniform1f(glasses.where.back, side); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, MOODS.length); }
      g.bindFramebuffer(g.FRAMEBUFFER, all); g.disable(g.DEPTH_TEST); if (!i) { g.clearColor(0, 0, 0, 0); g.clear(g.COLOR_BUFFER_BIT); } g.blendFunc(g.ONE, g.ONE); g.useProgram(copy.p); g.uniform2fv(copy.where.S, S); g.drawArrays(g.TRIANGLES, 0, 3);
    }
    g.disable(g.BLEND); g.bindFramebuffer(g.FRAMEBUFFER, null); g.useProgram(last.p); g.uniform2fv(last.where.S, S); g.drawArrays(g.TRIANGLES, 0, 3); return canvas;
  };
}
