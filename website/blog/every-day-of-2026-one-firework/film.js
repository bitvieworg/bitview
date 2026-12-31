// @ts-check
// The post's film: every day of 2026 as a firework, drawn on the reader's own device. plan.js says who bursts when, look.js what to draw at a second; this carries that out in WebGL2 and writes the words.
import { plan } from "./plan.js"; import { PROGRAMS, STARS_WIDE, TARGETS, frame, newYear } from "./look.js";
const W = 1080, H = 1440, HEAD = "#version 300 es\nprecision highp float; precision highp int; precision highp sampler2D;\n";

/** The room it is drawn in, or null where there is no WebGL2 (Lockdown Mode). @param {Float32Array} stars */
function room(stars) {
  const canvas = new OffscreenCanvas(W, H), g = canvas.getContext("webgl2", { alpha: false, antialias: false }); if (!g || !(g.getExtension("EXT_color_buffer_float") ?? g.getExtension("EXT_color_buffer_half_float"))) return null;
  const drawn = Object.fromEntries(Object.entries(PROGRAMS).map(([name, [v, f]]) => {
    const p = g.createProgram(); for (const [kind, text] of /** @type {const} */ ([[g.VERTEX_SHADER, v], [g.FRAGMENT_SHADER, f]])) { const s = /** @type {WebGLShader} */ (g.createShader(kind)); g.shaderSource(s, HEAD + text); g.compileShader(s); g.attachShader(p, s); } g.linkProgram(p); return [name, p];
  })), told = Object.fromEntries(Object.entries(drawn).map(([name, p]) => {
    if (!g.getProgramParameter(p, g.LINK_STATUS) && !g.isContextLost()) throw new Error(`${name}: ${g.getProgramInfoLog(p)} ${(g.getAttachedShaders(p) ?? []).map((s) => g.getShaderInfoLog(s)).join(" ")}`);
    return [name, new Map(Array.from({ length: g.getProgramParameter(p, g.ACTIVE_UNIFORMS) ?? 0 }, (_, i) => { const u = /** @type {WebGLActiveInfo} */ (g.getActiveUniform(p, i)); return [u.name.replace("[0]", ""), { type: u.type, at: g.getUniformLocation(p, u.name) }]; }))];
  }));
  /** @param {number} w @param {number} h @param {number} inside @param {number} near @param {Float32Array | null} [data] */
  const sheet = (w, h, inside, near, data = null) => { const s = g.createTexture(); g.bindTexture(g.TEXTURE_2D, s); if (data) g.texImage2D(g.TEXTURE_2D, 0, inside, w, h, 0, g.RG, g.FLOAT, data); else g.texStorage2D(g.TEXTURE_2D, 1, inside, w, h); for (const q of [g.TEXTURE_MIN_FILTER, g.TEXTURE_MAG_FILTER]) g.texParameteri(g.TEXTURE_2D, q, near); for (const q of [g.TEXTURE_WRAP_S, g.TEXTURE_WRAP_T]) g.texParameteri(g.TEXTURE_2D, q, g.CLAMP_TO_EDGE); return s; };
  g.activeTexture(g.TEXTURE0);
  /** @type {Record<string, WebGLTexture>} */ const sheets = { stars: sheet(STARS_WIDE, stars.length / 2 / STARS_WIDE, g.RG32F, g.NEAREST, stars), words: sheet(1, 1, g.RGBA8, g.NEAREST) }; // (the words are the page's own letters, over it)
  /** @type {Record<string, { f: WebGLFramebuffer, w: number, h: number }>} */ const into = {}; let wide = 0;
  const size = (/** @type {number} */ to) => { wide = canvas.width = to; canvas.height = Math.round(to * H / W); for (const [k, by] of Object.entries(TARGETS)) { if (into[k]) { g.deleteFramebuffer(into[k].f); g.deleteTexture(sheets[k]); } const w = Math.round(to / by), h = Math.round(canvas.height / by), f = g.createFramebuffer(); sheets[k] = sheet(w, h, g.RGBA16F, g.LINEAR); g.bindFramebuffer(g.FRAMEBUFFER, f); g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, sheets[k], 0); into[k] = { f, w, h }; } };
  g.bindVertexArray(g.createVertexArray()); g.clearColor(0, 0, 0, 0);
  /** @param {import("./look.js").Pass[]} passes @param {number} to how wide */
  return (passes, to) => {
    if (g.isContextLost()) return null; if (to !== wide) size(to);
    for (const q of passes) {
      const { f, w, h } = into[q.into] ?? { f: null, w: canvas.width, h: canvas.height }; g.bindFramebuffer(g.FRAMEBUFFER, f); g.viewport(0, 0, w, h); if (q.clear || !q.program) { g.clear(g.COLOR_BUFFER_BIT); continue; }
      if (q.blend) g.enable(g.BLEND), g.blendFunc(g.ONE, q.blend === "add" ? g.ONE : g.ONE_MINUS_SRC_ALPHA); else g.disable(g.BLEND);
      const its = told[q.program]; g.useProgram(drawn[q.program]);
      for (const [k, v] of Object.entries(q.set ?? {})) { const u = its.get(k); if (!u) continue; if (u.type === g.INT) g.uniform1i(u.at, /** @type {number} */ (v)); else if (u.type === g.FLOAT) g.uniform1f(u.at, /** @type {number} */ (v)); else g[u.type === g.FLOAT_VEC2 ? "uniform2fv" : "uniform3fv"](u.at, /** @type {number[]} */ (v)); }
      Object.entries(q.from ?? {}).forEach(([k, name], i) => { const u = its.get(k); g.activeTexture(g.TEXTURE0 + i); g.bindTexture(g.TEXTURE_2D, sheets[name]); if (u) g.uniform1i(u.at, i); }); g.activeTexture(g.TEXTURE0);
      g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, q.vertices ?? 4, q.instances ?? 1);
    }
    return canvas;
  };
}

/** Bitview's sign, and the box it fills. */
const SIGN = "M-0.6299 -0.3674L-0.6267 -0.3841L-0.6172 -0.4011L-0.6012 -0.4188L-0.5788 -0.4373L-0.5501 -0.4571L-0.5149 -0.4784L-0.1922 -0.6647L-0.1553 -0.6850L-0.1211 -0.7016L-0.0890 -0.7145L-0.0585 -0.7237L-0.0290 -0.7293L-0.0000 -0.7311L0.0290 -0.7293L0.0585 -0.7237L0.0890 -0.7145L0.1211 -0.7016L0.1553 -0.6850L0.1922 -0.6647L0.5149 -0.4784L0.5501 -0.4571L0.5788 -0.4373L0.6012 -0.4188L0.6172 -0.4011L0.6267 -0.3841L0.6299 -0.3674L0.6299 0.3674L0.6267 0.3841L0.6172 0.4011L0.6012 0.4188L0.5788 0.4373L0.5501 0.4571L0.5149 0.4784L0.1922 0.6647L0.1553 0.6850L0.1211 0.7016L0.0890 0.7145L0.0585 0.7237L0.0290 0.7293L0.0000 0.7311L-0.0290 0.7293L-0.0585 0.7237L-0.0890 0.7145L-0.1211 0.7016L-0.1553 0.6850L-0.1922 0.6647L-0.5149 0.4784L-0.5501 0.4571L-0.5788 0.4373L-0.6012 0.4188L-0.6172 0.4011L-0.6267 0.3841L-0.6299 0.3674ZM0.0209 -0.6291L0.0423 -0.6251L0.0644 -0.6184L0.0876 -0.6090L0.1123 -0.5970L0.1390 -0.5824L0.4420 -0.4074L0.4545 -0.3979L0.4640 -0.3854L0.4700 -0.3709L0.4721 -0.3554L0.4700 -0.3399L0.4640 -0.3254L0.4545 -0.3129L0.4420 -0.3034L0.1390 -0.1284L0.1123 -0.1138L0.0876 -0.1017L0.0644 -0.0924L0.0423 -0.0857L0.0209 -0.0817L0.0000 -0.0804L0.0000 -0.0804L-0.0000 -0.0804L-0.0209 -0.0817L-0.0423 -0.0857L-0.0644 -0.0924L-0.0876 -0.1017L-0.1123 -0.1138L-0.1390 -0.1284L-0.4420 -0.3034L-0.4545 -0.3129L-0.4640 -0.3254L-0.4700 -0.3399L-0.4721 -0.3554L-0.4700 -0.3709L-0.4640 -0.3854L-0.4545 -0.3979L-0.4420 -0.4074L-0.1390 -0.5824L-0.1123 -0.5970L-0.0876 -0.6090L-0.0644 -0.6184L-0.0423 -0.6251Z", BOX = [-0.6299, -0.7311, 0.6299, 0.7311];

/** @param {OffscreenCanvasRenderingContext2D | CanvasRenderingContext2D} c four wide and five high: the film's picture without its top 30 and lowest 60 lines @param {(id: string) => Promise<number[]>} read a served series by day, from 2009 */
export async function film(c, read) {
  const from = (Date.UTC(2026, 0, 1) - Date.UTC(2009, 0, 1)) / 864e5, sent = (await read("transfer_volume")).slice(from, from + 365).map(Number); if (sent.length !== 365 || !sent.every((v) => v > 0)) throw new Error(`${sent.length} days of 2026`);
  await new FontFace("Strong", "url(/assets/home/fonts/strong.woff2)").load().then((face) => /** @type {any} */ (globalThis.document ?? self).fonts.add(face), reportError);
  const p = plan(sent), stars = newYear(p.count[364]), sign = new Path2D(SIGN); let night = room(stars); if (!night) return null;
  night(frame(p, p.end - 1, sent).passes, Math.min(W, c.canvas.width)); // (a graphics chip readies a program at its first use, and the last sparks' own took an eighth of a second in the middle of the film)
  return {
    seconds: p.end, sound: (/** @type {number} */ rate) => new Promise((done, fail) => { const w = new Worker(import.meta.resolve("./sound.js"), { type: "module" }); w.onmessage = ({ data }) => { done(data); w.terminate(); }; w.onerror = (e) => { fail(new Error(`the sound: ${e.message}`)); w.terminate(); }; w.postMessage({ plan: p, rate }); }),
    draw: (/** @type {number} */ t) => {
      // (The very end is a moment before it: the sound and the last sparks have settled. A graphics card that dropped the room, as for a tab left for long, is asked for another.)
      const { passes, words } = frame(p, Math.min(t, p.end - 1 / 60), sent), k = c.canvas.width / W, to = Math.min(W, c.canvas.width), seen = night?.(passes, to) ?? (night = room(stars))?.(passes, to); if (!seen) return;
      c.setTransform(k, 0, 0, k, 0, -30 * k); c.drawImage(seen, 0, 0, W, H); c.fillStyle = "#fff2dc";
      for (const { text, x, y, size, align, on } of words) {
        c.globalAlpha = on; c.textAlign = align; c.font = `${size}px Strong, Arial, sans-serif`; if (text !== "Bitview") { c.fillText(text, x, y); continue; }
        const [left, top, right, foot] = BOX, high = size * .98, s = high / (foot - top), mark = (right - left) * s, wide = c.measureText(text).width, at = x - (mark + size * .26 + wide) / 2; c.textAlign = "left"; c.fillText(text, at + mark + size * .26, y); c.save(); c.translate(at - left * s, y - size * .345 - high / 2 - top * s); c.scale(s, s); c.fill(sign, "evenodd"); c.restore();
      }
      c.globalAlpha = 1;
    },
  };
}
