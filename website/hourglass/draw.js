// @ts-check
// The picture, in four passes: which grains can be seen and how much light reaches each; those grains as small lit balls;
// the ground with the shadow; and the glass over both, each of its points sending the eye's ray on, bent as glass bends it.
// Everything is worked out in the glass's own frame, in bulb radii, so turning it turns only the eye and the light.

import { GRAINS } from "./schedule.js";
import { HALF, WGSL as SHAPE } from "./shape.js";

const VIEW = /* wgsl */ `
struct View { eye: vec4f, right: vec4f, up: vec4f, ahead: vec4f, wx: vec4f, wy: vec4f, wz: vec4f, light: vec4f, ground: vec4f, size: vec4f }
fn seen(p: vec3f, V: View) -> vec3f { let v = p - V.eye.xyz; return vec3f(dot(v, V.right.xyz), dot(v, V.up.xyz), dot(v, V.ahead.xyz)); }
fn world(d: vec3f, V: View) -> vec3f { return vec3f(dot(V.wx.xyz, d), dot(V.wy.xyz, d), dot(V.wz.xyz, d)); }
const NEAR = 1.; const FAR = 60.;`;

const CORNERS = /* wgsl */ `
@vertex fn corners(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4. - 1., f32(i >> 1u) * 4. - 1., 0., 1.); }`;

/**
 * @param {GPUDevice} gpu @param {GPUCanvasContext} canvas @param {GPUTextureFormat} format
 * @param {ReturnType<typeof import("./sand.js").createSand>} sand
 */
export function createDraw(gpu, canvas, format, sand) {
  const { STORAGE, INDIRECT, UNIFORM, COPY_DST } = GPUBufferUsage, { TEXTURE_BINDING, RENDER_ATTACHMENT } = GPUTextureUsage;
  const U = gpu.createBuffer({ size: 160, usage: UNIFORM | COPY_DST });
  const shown = gpu.createBuffer({ size: sand.N * 8, usage: STORAGE }), args = gpu.createBuffer({ size: 16, usage: STORAGE | INDIRECT | COPY_DST });
  const dims = `vec3f(${sand.R}., ${sand.NY}., ${sand.R}.)`, S = sand.S;
  // How wide a grain is: a million of them, packed as spheres pack when poured (0.6), fill what the sand fills.
  const grain = 1.12 * Math.cbrt((0.6 * 6) / Math.PI / (sand.full * (GRAINS / sand.N))) / S / 2;

  const show = gpu.createComputePipeline({ layout: "auto", compute: { module: gpu.createShaderModule({ code: VIEW + /* wgsl */ `
@group(0) @binding(0) var<uniform> V: View;
@group(0) @binding(1) var<storage, read> at: array<vec4f>;
@group(0) @binding(2) var flow: texture_3d<f32>;
@group(0) @binding(3) var linear: sampler;
@group(0) @binding(4) var<storage, read_write> shown: array<vec2u>;
@group(0) @binding(5) var<storage, read_write> args: array<atomic<u32>, 4>;
@group(0) @binding(6) var<storage, read> speed: array<vec4f>;
fn thick(p: vec3f) -> f32 { return textureSampleLevel(flow, linear, p / ${dims}, 0.).w; }
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= ${sand.N}u) { return; }
  let p = at[id.x].xyz; let eye = V.eye.xyz * ${S} + ${dims} * .5;
  let to = normalize(eye - p);
  if (speed[id.x].w == 1.) { if (V.eye.w == 1.) { return; } // (eye.w: the film leaves them out, its page has a strip for them) in the air: the thread has a bright side and a darker one, and is seen as an eye or a film sees what falls, drawn out by its speed
    let side = dot((p - ${dims} * .5) / 1.6, V.light.xyz - V.wy.xyz * dot(V.wy.xyz, V.light.xyz));
    let k = atomicAdd(&args[1], 1u); let lit = clamp(.62 + .5 * side, .2, 1.);
    shown[k] = vec2u(id.x, pack4x8unorm(vec4f(lit, .55 + .35 * lit, length(speed[id.x].xyz) / 8., 0.))); return;
  }
  if (thick(p + to * 2.) > .8 && thick(p + to * 3.2) > .8) { return; } // others stand in front
  var over = 0.; var last = .4;
  for (var k = 0; k < 6; k++) { let far = last * 1.75 + .5; over += min(thick(p + V.light.xyz * (last + far) * .5), 1.) * (far - last); last = far; }
  let up = vec3f(V.wy.xyz); // the sky, seen from down here
  let sky = min(thick(p + up * 1.2), 1.) + min(thick(p + up * 2.6), 1.) + min(thick(p + (up + to) * 1.6), 1.) + min(thick(p + to * 1.2), 1.);
  // Which way the sand's face looks here, towards where it's thin: a slope turned from the light is darker, so a hollow reads as one.
  let e = 2.8; let face = vec3f(thick(p - vec3f(e, 0., 0.)) - thick(p + vec3f(e, 0., 0.)), thick(p - vec3f(0., e, 0.)) - thick(p + vec3f(0., e, 0.)), thick(p - vec3f(0., 0., e)) - thick(p + vec3f(0., 0., e)));
  let slope = mix(1., clamp(.18 + 1.05 * dot(face, V.light.xyz) / max(length(face), .15), 0., 1.2), .8);
  let k = atomicAdd(&args[1], 1u);
  shown[k] = vec2u(id.x, pack4x8unorm(vec4f(exp(-over * .55) * slope, exp(-sky * .55), 0., 0.)));
}` }) } });

  const sandy = gpu.createShaderModule({ code: VIEW + /* wgsl */ `
@group(0) @binding(0) var<uniform> V: View;
@group(0) @binding(1) var<storage, read> at: array<vec4f>;
@group(0) @binding(2) var<storage, read> shown: array<vec2u>;
struct Ball { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) lit: vec4f, @location(2) @interpolate(flat) skin: vec3f, @location(3) @interpolate(flat) cut: vec4f, @location(4) @interpolate(flat) top: vec4f }
fn mixed(v: u32) -> u32 { let s = v * 747796405u + 2891336453u; let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u; return (w >> 22u) ^ w; }
@vertex fn ball(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> Ball {
  let which = shown[n]; let own = u32(at[which.x].w); let h = unpack4x8unorm(mixed(own)); let g = unpack4x8unorm(mixed(own + 7777777u));
  let v = seen((at[which.x].xyz - ${dims} * .5) / ${S}, V);
  let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2. - 1.; let wide = ${grain} * (.74 + .62 * h.w * h.w);
  let drawn = unpack4x8unorm(which.y); let blur = drawn.z * 8. * V.ground.w * ${0.5 / S}; // (ground.w: how long the film sees a falling grain, in steps)
  let along = normalize(vec2f(dot(V.wy.xyz, V.right.xyz), dot(V.wy.xyz, V.up.xyz)) + vec2f(0., 1e-6));
  let xy = v.xy + select(uv * wide, vec2f(along.y, -along.x) * uv.x * wide * .9 + along * uv.y * (wide + blur), blur > 0.);
  var o: Ball;
  o.clip = vec4f(xy.x * V.right.w, xy.y * V.up.w, (v.z - NEAR) / (FAR - NEAR) * v.z, v.z);
  o.uv = uv; o.lit = drawn;
  // No two alike: from burnt orange to honey, a few nearly clear, a few dark.
  o.skin = mix(vec3f(.62, .092, .003), vec3f(1., .37, .024), h.x);
  if (h.z > .955) { o.skin = vec3f(1., .60, .20); } else if (h.z < .05) { o.skin *= .45; }
  if (blur > 0.) { o.skin = mix(o.skin, vec3f(.86, .25, .016), .4 + .35 * V.ground.w); }
  let turned = g.x * 6.2832 * step(blur, 0.); o.cut = vec4f(cos(turned), sin(turned), .62 + .3 * g.y, .66 + .34 * g.z);
  o.top = vec4f(normalize(vec3f(h.y - .5, g.w - .5, .62)), .3 + .4 * g.y);
  return o;
}
@fragment fn face(b: Ball) -> @location(0) vec4f {
  // A broken crystal: six sides at its own widths, and a flat top leaning its own way.
  let q = vec2f(b.uv.x * b.cut.x + b.uv.y * b.cut.y, b.uv.y * b.cut.x - b.uv.x * b.cut.y);
  let e = vec3f(q.x / b.cut.z, dot(q, vec2f(.5, .866)) / b.cut.w, dot(q, vec2f(.5, -.866)) / .84); let far = abs(e);
  let edge = max(far.x, max(far.y, far.z)); if (edge > 1. || dot(q, q) > 1.) { discard; }
  var side = vec2f(sign(e.x), 0.);
  if (far.y >= edge) { side = vec2f(.5, .866) * sign(e.y); } else if (far.z >= edge) { side = vec2f(.5, -.866) * sign(e.z); }
  side = vec2f(side.x * b.cut.x - side.y * b.cut.y, side.x * b.cut.y + side.y * b.cut.x);
  let n = normalize(mix(b.top.xyz, vec3f(side * .8, .6), smoothstep(b.top.w, b.top.w + .22, edge)));
  let key = normalize(vec3f(-.52, .74, .42)); let lit = max(dot(n, key), 0.) * b.lit.x; // the light as the eye sees it: from the upper left, in front
  let sky = (.7 + .3 * n.y) * b.lit.y;
  let shine = pow(max(dot(n, normalize(key + vec3f(0., 0., 1.))), 0.), 60.) * .9 * b.lit.x;
  // Light that has been through its neighbours comes out redder, never grey.
  let deep = b.skin * b.skin * vec3f(.55, .5, .5);
  return vec4f(b.skin * (lit * 2.5 + sky * .75) + b.skin * .07 + deep * (.45 + .3 * b.lit.y) + vec3f(1., .86, .66) * shine, 1.);
}` });
  const balls = gpu.createRenderPipeline({ layout: "auto", vertex: { module: sandy }, fragment: { module: sandy, targets: [{ format: "rgba16float" }] }, primitive: { topology: "triangle-strip" }, depthStencil: { format: "depth32float", depthWriteEnabled: true, depthCompare: "less" } });

  const room = VIEW + SHAPE + CORNERS + /* wgsl */ `
@group(0) @binding(0) var<uniform> V: View;
@group(0) @binding(1) var walls: texture_2d<f32>;
@group(0) @binding(2) var linear: sampler;
// The studio round it, that only the glass sees: a tall window on each side, a little behind, so that they shine along the
// glass's edges and never over the number; both behind a cloth, so they fade towards their edges. A lamp above would lie as a pale dome on the lower glass's shoulder.
fn pane(d: vec3f, to: vec3f, across: vec3f, half: vec2f) -> f32 {
  let z = dot(d, to); if (z <= 0.) { return 0.; }
  let q = 1. - min(abs(vec2f(dot(d, across), dot(d, cross(to, across))) / z) / half, vec2f(1.));
  return smoothstep(0., .45, q.x) * smoothstep(0., .5, q.y);
}
fn room(d: vec3f) -> vec3f { let g = V.ground.xyz; return mix(g * .55, g * 1.25 + .05, smoothstep(-.5, .8, d.y)); }
/** What the glass mirrors of it. However squarely a window is met, it stays below white. */
fn studio(d: vec3f, much: f32) -> vec3f {
  let l = (vec3f(1., .98, .95) * 11. * pane(d, normalize(vec3f(-.92, .3, -.24)), normalize(vec3f(-.24, 0., .92)), vec2f(.2, .9))
    + vec3f(.9, .95, 1.) * 9. * pane(d, normalize(vec3f(.86, .2, -.3)), normalize(vec3f(.3, 0., .86)), vec2f(.16, 1.1))) * much;
  return room(d) * much + l / (1. + 1.1 * l);
}`;

  const floor = gpu.createShaderModule({ code: room + /* wgsl */ `
@group(0) @binding(3) var flow: texture_3d<f32>;
@fragment fn ground(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let q = (pos.xy / V.size.zw * 2. - 1.) * vec2f(1., -1.);
  let d = normalize(V.ahead.xyz + V.right.xyz * q.x / V.right.w + V.up.xyz * q.y / V.up.w);
  let g = V.ground.xyz;
  let down = dot(V.wy.xyz, d); let high = V.wy.w + dot(V.wy.xyz, V.eye.xyz); // the eye over the ground
  if (down > -.01) { return vec4f(g, 1.); }
  let p = V.eye.xyz + d * high / -down; // where this point of the ground is, in the glass's frame
  let side = -dot(p, V.light.xyz); let by = dot(p, p) - side * side; const REACH = 3.4; // does its light pass near the glass?
  if (by > REACH * REACH || side < 0.) { return vec4f(g, 1.); }
  var t = max(.02, side - sqrt(REACH * REACH - by)); var clear = 1.; var sand = 0.;
  for (var k = 0; k < 18; k++) {
    let s = p + V.light.xyz * t; let far = walls_at(s).y + max(0., length(s) - 2.7);
    clear = min(clear, .5 + .5 * far / (.05 + .16 * t));
    let step = clamp(abs(far) * .8, .14, .6);
    sand += min(textureSampleLevel(flow, linear, s * ${S} / ${dims} + .5, 0.).w, 1.) * step;
    t += step; if (t > 9.) { break; }
  }
  clear = smoothstep(0., 1., clamp(clear, 0., 1.));
  let near = exp(-max(walls_at(p).y, 0.) * 9.) * .5; // where it stands
  let shade = 1. - (1. - clear) * mix(.16, .62, 1. - exp(-sand * 2.4));
  let warm = mix(vec3f(1.), vec3f(1., .80, .62), (1. - clear) * .55);
  return vec4f(g * shade * warm * (1. - near * .7), 1.);
}` });
  const grounds = gpu.createRenderPipeline({ layout: "auto", vertex: { module: floor }, fragment: { module: floor, targets: [{ format: "rgba16float" }] } });

  const clear = gpu.createShaderModule({ code: room + /* wgsl */ `
@group(0) @binding(3) var behind: texture_2d<f32>;
@group(0) @binding(4) var sand: texture_2d<f32>;
@group(0) @binding(5) var flow: texture_3d<f32>;
@group(0) @binding(6) var letters: texture_2d<f32>;
fn place(p: vec3f) -> vec3f { let v = seen(p, V); return vec3f(vec2f(v.x * V.right.w, -v.y * V.up.w) / v.z * .5 + .5, v.z); }
fn back(uv: vec2f) -> vec3f { return textureSampleLevel(behind, linear, uv, 0.).rgb; }
fn grains(uv: vec2f) -> vec4f { return textureSampleLevel(sand, linear, uv, 0.); }
fn fresnel(c: f32) -> f32 { let k = 1. - clamp(c, 0., 1.); return .04 + .96 * k * k * k * k * k; }
fn shown(c: vec3f, pos: vec2f) -> vec4f {
  let x = c * 1.02; let soft = select(x, 1. - exp(-(x - .72) / .28) * .28, x > vec3f(.72)); // only the brightest bends
  let s = select(1.055 * pow(max(soft, vec3f(0.)), vec3f(1. / 2.4)) - .055, soft * 12.92, soft < vec3f(.0031308));
  return vec4f(s + (fract(52.9829189 * fract(dot(pos, vec2f(.06711056, .00583715)))) - .5) / 255., 1.);
}
/** What lies beyond the glass on the way out along d from p, split a little into its colours. */
fn beyond(p: vec3f, d: vec3f, straight: vec2f, ahead: vec3f) -> vec3f {
  let away = place(p + d * 2.4).xy - straight; let bent = 1. - clamp(dot(d, ahead), 0., 1.);
  let split = vec3f(back(straight + away * .9).r, back(straight + away).g, back(straight + away * 1.1).b);
  let out = world(d, V); let e = vec3f(.035, 0., -.035) * min(bent * 6., 1.);
  let around = vec3f(room(normalize(out + e.x)).r, room(out).g, room(normalize(out + e.z)).b);
  return mix(split, around, smoothstep(.05, .34, bent));
}
fn eyed(pos: vec2f) -> vec3f { let q = (pos / V.size.xy * 2. - 1.) * vec2f(1., -1.); return normalize(V.ahead.xyz + V.right.xyz * q.x / V.right.w + V.up.xyz * q.y / V.up.w); }
/** A ray's way into the glass: where it meets it, and from there through the wall to the hollow, or out at the other side of a solid part. */
struct Way { p: vec3f, n: vec3f, into: vec3f, way: f32, cover: f32, hollow: bool }
fn enter(d: vec3f) -> Way {
  let eye = V.eye.xyz; var o: Way;
  let mid = -dot(eye, d); let off = dot(eye, eye) - mid * mid; const REACH = ${(HALF + 0.3) ** 2};
  if (off > REACH) { return o; }
  let half = sqrt(REACH - off); var t = mid - half; let end = mid + half; let pixel = 2. / (V.size.y * V.up.w);
  var close = 1e9; var tc = t; var hit = false;
  for (var k = 0; k < 56; k++) {
    let w = walls_at(eye + d * t).y; let m = w / (t * pixel);
    if (m < close) { close = m; tc = t; }
    if (w < .0012) { hit = true; break; }
    t += w * .96; if (t > end) { break; }
  }
  if (!hit && close > 1.) { return o; }
  o.cover = select(1. - close, 1., hit); if (!hit) { t = tc; }
  o.p = eye + d * t; o.n = wall_normal(o.p, vec2f(0., 1.)); o.into = refract(d, o.n, 1. / 1.47);
  o.way = .012; var w = vec2f(0.);
  for (var k = 0; k < 26; k++) {
    w = walls_at(o.p + o.into * o.way);
    if (w.x < .002) { o.hollow = true; break; }
    if (w.y > -.001) { break; }
    o.way += max(min(w.x, -w.y), .006);
  }
  if (o.hollow) { o.way += w.x; } // (exactly on the wall: a step too far shows as steps in what is seen through it)
  return o;
}
fn across(a: vec3f, on: vec3f) -> f32 { // how far it is to the hollow's other side
  var far = .03; for (var k = 0; k < 24; k++) { let e = walls_at(a + on * far).x; if (e > -.002) { return far - e; } far += max(-e, .008); }
  return far;
}
/** Along the ray through the hollow until it's in the sand, then closer and closer to where it went in. (By how thick the sand
 *  lies there, which is smooth: by each grain's own depth, neighbouring rays all end on one edge and draw rods.) */
fn sandwards(a: vec3f, on: vec3f, far: f32) -> f32 {
  let gap = far / 11.; var reach = 0.; var step = gap;
  for (var k = 0; k < 17; k++) {
    let inside = textureSampleLevel(flow, linear, (a + on * reach) * ${S} / ${dims} + .5, 0.).w > .25;
    if (step == gap && !inside) { reach += gap; if (reach > far) { break; } continue; }
    step *= .5; reach = max(reach + select(step, -step, inside), 0.);
  }
  return reach;
}
@fragment fn glass(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let uv = pos.xy / V.size.xy; let base = back(uv); let d = eyed(pos.xy); let w = enter(d);
  if (w.cover == 0.) { return shown(base, pos.xy); }
  let p = w.p; let n = w.n; let into = w.into; let way = w.way; let cover = w.cover; let hollow = w.hollow;
  let f = fresnel(-dot(n, d)); let mirror = studio(world(reflect(d, n), V), f);
  var c = vec3f(0.); let a = p + into * way;
  if (hollow) {
    let m = wall_normal(a, vec2f(1., 0.)); // out of the hollow, towards the wall
    var on = refract(into, m, 1.47); let f2 = fresnel(-dot(into, m));
    if (dot(on, on) < .5) { c = studio(world(reflect(into, m), V), .9); } else {
      let far = across(a, on); let reach = sandwards(a, on, far); var to = min(reach, far);
      if (reach > far && p.y * V.wy.y < 0.) { to = clamp(-dot(a.xz, on.xz) / max(dot(on.xz, on.xz), 1e-4), 0., far); } // (past the heap: what may be there falls down the middle)
      var s = grains(place(a + on * to).xy);
      // (Between two grains of the sand's face the room would shine through: with more sand close behind, that is what's seen.)
      // Where the lower heap's slope meets the glass the ray only skims it, a little outside the grains, and a dark crease lay there: it's the sand just under.
      let behind_it = a + on * (reach + ${2.5 / S}); let met = a + on * reach;
      if (s.a < .5 && reach < far) {
        if (textureSampleLevel(flow, linear, behind_it * ${S} / ${dims} + .5, 0.).w > .6) { s = grains(place(behind_it).xy + vec2f(0., 5. / V.size.y)); }
        else if (dot(met, V.wy.xyz) < 0.) { s = grains(place(met - V.wy.xyz * smoothstep(-.35, -.2, walls_at(met).x) * smoothstep(.55, .7, length(met.xz)) * ${1.5 / S}).xy); }
      }
      let b = a + on * far; let m2 = wall_normal(b, vec2f(1., 0.)); let f3 = fresnel(dot(on, m2));
      var out = refract(on, -m2, 1. / 1.47); // the far wall, and out of it
      let n4 = wall_normal(b + out * .09, vec2f(0., 1.)); let last = refract(out, -n4, 1.47); if (dot(last, last) > .5) { out = last; }
      var rear = beyond(b, out, uv, d) * (1. - f3) + room(world(reflect(on, -m2), V)) * f3 * .8; // (its windows, upside down in a hollow mirror, read as smudges)
      // The number stands in the middle of the hollow, upright whatever the glass does: this ray meets it unless sand or a wall comes first.
      let plane = -dot(a, V.wz.xyz) / dot(on, V.wz.xyz);
      if (plane > 0. && plane < far && plane < reach) { rear = mix(rear, vec3f(V.wz.w), textureSampleLevel(letters, linear, place(a + on * plane).xy, 0.).r * V.ahead.w); }
      c = rear * (1. - s.a) + s.rgb;
      c = c * (1. - f2) + studio(world(reflect(into, m), V), f2 * .8);
    }
  } else {
    let m = wall_normal(a, vec2f(0., 1.)); var out = refract(into, -m, 1.47);
    if (dot(out, out) < .5) { out = reflect(into, -m); }
    c = beyond(a, out, uv, d);
  }
  c *= exp(-way * vec3f(.22, .10, .09)); // thick glass is a little green
  return shown(mix(base, c * (1. - f) + mirror, cover), pos.xy);
}` });
  const glass = gpu.createRenderPipeline({ layout: "auto", vertex: { module: clear }, fragment: { module: clear, targets: [{ format }] } });

  /** @param {GPUComputePipeline | GPURenderPipeline} pipeline @param {(GPUBuffer | GPUTexture | GPUSampler)[]} uses */
  const bind = (pipeline, uses) => gpu.createBindGroup({ layout: pipeline.getBindGroupLayout(0), entries: uses.map((u, binding) => ({ binding, resource: u instanceof GPUBuffer ? { buffer: u } : u instanceof GPUTexture ? u.createView() : u })) });
  const showing = bind(show, [U, sand.at, sand.flow, sand.linear, shown, args, sand.speed]), balling = bind(balls, [U, sand.at, shown]), grounding = bind(grounds, [U, sand.walls, sand.linear, sand.flow]);
  /** @type {GPUTexture[]} */ let sized = [];
  /** @type {GPUBindGroup} */ let glassing;
  const F = new Float32Array(40);

  let letters = gpu.createTexture({ size: [1, 1], format: "r8unorm", usage: TEXTURE_BINDING });
  return {
    /** @param {number} w @param {number} h @param {HTMLCanvasElement | OffscreenCanvas} written the number, white on black, at that size */
    resize(w, h, written) {
      letters.destroy(), letters = gpu.createTexture({ size: [w, h], format: "rgba8unorm", usage: TEXTURE_BINDING | RENDER_ATTACHMENT | GPUTextureUsage.COPY_DST });
      gpu.queue.copyExternalImageToTexture({ source: written }, { texture: letters }, [w, h]);
      for (const t of sized) t.destroy();
      const half = [Math.ceil(w / 4), Math.ceil(h / 4)], usage = TEXTURE_BINDING | RENDER_ATTACHMENT;
      sized = [gpu.createTexture({ size: half, format: "rgba16float", usage }), gpu.createTexture({ size: [w, h], format: "rgba16float", usage }), gpu.createTexture({ size: [w, h], format: "depth32float", usage: RENDER_ATTACHMENT })];
      glassing = bind(glass, [U, sand.walls, sand.linear, sized[0], sized[1], sand.flow, letters]);
      F.set([w, h, ...half], 36);
    },
    /**
     * @param {GPUCommandEncoder} commands
     * @param {{ eye: number[], right: number[], up: number[], ahead: number[], x: number[], y: number[], z: number[], light: number[], ground: number[] }} view each with its fourth number
     */
    draw(commands, view) {
      F.set([...view.eye, ...view.right, ...view.up, ...view.ahead, ...view.x, ...view.y, ...view.z, ...view.light, ...view.ground]);
      gpu.queue.writeBuffer(U, 0, F), gpu.queue.writeBuffer(args, 0, new Uint32Array([4, 0, 0, 0]));
      const [behind, grains, depth] = sized;
      const look = commands.beginComputePass();
      look.setPipeline(show), look.setBindGroup(0, showing), look.dispatchWorkgroups(Math.ceil(sand.N / 64)), look.end();
      let pass = commands.beginRenderPass({ colorAttachments: [{ view: behind.createView(), loadOp: "clear", storeOp: "store" }] });
      pass.setPipeline(grounds), pass.setBindGroup(0, grounding), pass.draw(3), pass.end();
      pass = commands.beginRenderPass({ colorAttachments: [{ view: grains.createView(), loadOp: "clear", storeOp: "store" }], depthStencilAttachment: { view: depth.createView(), depthClearValue: 1, depthLoadOp: "clear", depthStoreOp: "discard" } });
      pass.setPipeline(balls), pass.setBindGroup(0, balling), pass.drawIndirect(args, 0), pass.end();
      pass = commands.beginRenderPass({ colorAttachments: [{ view: canvas.getCurrentTexture().createView(), loadOp: "clear", storeOp: "store" }] });
      pass.setPipeline(glass), pass.setBindGroup(0, glassing), pass.draw(3), pass.end();
    },
  };
}
