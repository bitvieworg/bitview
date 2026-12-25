# Strikes the coins of /patina/: one relief (rim, teeth, sign), lit from the top left, at five ages and in gold. They come out byte for byte.
#   uv run --python 3.13 --with numpy --with scipy --with pillow python strike.py website/patina/coins
# Ages: 0 days old, 1 a month, 2 a year, 3 five years, 4 fifteen. Colours follow photographs of real copper: tone darkens the open
# field first and leaves fresh copper beside the relief; green begins in the recesses; what stands highest is rubbed bright.
import re, sys, os, numpy as np
from concurrent.futures import ProcessPoolExecutor
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter as blur, distance_transform_edt as edt, zoom
OUT, N = sys.argv[1], 640
S = N * 2; R = S * 0.47                      # drawn at twice the size; the coin's radius
TURNS = [-0.16, 0.34, -0.62, 1.1]
SIGN = "M-242 -500H-138V-361Q-105 -361 -76 -362Q-47 -364 -28 -364V-500H76V-355Q141 -340 178 -312Q215 -284 230 -250Q245 -216 245 -184Q245 -136 208 -95Q171 -53 127 -31Q177 -17 219 10Q262 36 287 76Q312 116 312 171Q312 214 290 258Q267 301 216 335Q166 369 82 381V500H-21V387Q-60 387 -87 386Q-114 386 -138 384V500H-242V383Q-268 384 -290 386Q-311 387 -311 387L-312 383Q-306 336 -303 277Q-299 218 -299 153V-130Q-299 -195 -303 -253Q-306 -310 -312 -360L-311 -364Q-311 -364 -290 -362Q-268 -361 -242 -360ZM-136 -251V-49H-46Q27 -49 50 -79Q73 -108 73 -171Q73 -247 46 -275Q19 -303 -31 -303Q-77 -303 -99 -297Q-121 -292 -129 -281Q-136 -270 -136 -251ZM-136 12V271Q-136 300 -116 313Q-95 326 -36 326Q42 326 76 309Q110 292 118 262Q127 232 127 194Q127 152 116 110Q106 69 73 40Q40 12 -28 12Z"

def outlines():
    all_, p, x, y = [], [], 0, 0
    for c, a in re.findall(r"([MHVQLZ])([^MHVQLZ]*)", SIGN):
        v = [float(n) for n in a.split()]
        if c == "Z": all_.append(p); continue
        if c == "M": p = []; x, y = v
        elif c == "H": x = v[0]
        elif c == "V": y = v[0]
        elif c == "L": x, y = v
        elif c == "Q":
            x0, y0 = x, y
            for t in np.linspace(0, 1, 17)[1:-1]: p.append(((1-t)**2*x0+2*t*(1-t)*v[0]+t*t*v[2], (1-t)**2*y0+2*t*(1-t)*v[1]+t*t*v[3]))
            x, y = v[2:]
        p.append((x, y))
    return all_

def smooth(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
yy, xx = np.mgrid[0:S, 0:S].astype(np.float32); xx = (xx + 0.5 - S / 2) / R; yy = (yy + 0.5 - S / 2) / R
rr = np.hypot(xx, yy); th = np.arctan2(yy, xx)

def noise(seed, *scales):
    g = np.random.default_rng(seed); out = 0
    for cells, much in scales: a = zoom(g.standard_normal((cells + 3, cells + 3)), S / cells, order=3)[:S, :S]; out = out + much * a
    return (out / np.sqrt(sum(m * m for _, m in scales))).astype(np.float32)

def relief(turn, wear):
    """Heights, 1 = the coin's radius. wear 0 to 1 rounds the strike off."""
    c, s, k = np.cos(turn), np.sin(turn), R * 2 * 1.12 / 1000
    mask = np.zeros((S * 2, S * 2), bool)
    for p in outlines():
        im = Image.new("L", (S * 2, S * 2)); ImageDraw.Draw(im).polygon([(S + k * (x * c - y * s), S + k * (x * s + y * c)) for x, y in p], fill=255); mask ^= np.asarray(im) > 0
    d = (edt(mask) - edt(~mask))[::2, ::2].astype(np.float32) / (2 * R)
    w = 0.034; t = np.clip(d / w, 0, 1); sign = 0.030 * np.sqrt(np.clip(1 - (1 - t) ** 2, 0, 1)) + 0.004 * smooth(w, 0.09, d)
    teeth = 84; a = ((th - turn) * teeth / (2 * np.pi)) % 1 - 0.5; rx = a * 2 * np.pi * 0.888 / teeth; ry = rr - 0.888
    tooth = 0.020 * np.sqrt(np.clip(1 - (rx / 0.0285) ** 2 - (ry / 0.040) ** 2, 0, 1))
    rim = 0.036 * smooth(0.915, 0.945, rr) * (1 - 0.75 * smooth(0.972, 1.0, rr) ** 1.5)
    line = 0.007 * np.exp(-((rr - 0.815) / 0.0065) ** 2)
    h = np.maximum(sign, np.maximum(tooth, rim)) + line + 0.010 * rr ** 2 * (rr < 0.93)
    return blur(h, R * (0.0035 + 0.006 * wear)).astype(np.float32), blur(np.maximum(sign, np.maximum(tooth, rim)), R * 0.004)

L = np.array
def rgb(h): v = L([int(h[i:i + 2], 16) for i in (1, 3, 5)]) / 255; return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)
def mix(a, b, t): return a * (1 - t[..., None]) + b * t[..., None]
#         field       beside the relief  rubbed high   green        how much green, metal shine, roughness, wear, pits
AGES = {
  "0":    ("#ea7a48", "#f7905c", "#ffbd98", "#000000", 0.00, 1.00, 0.24, 0.00, 0.10),
  "1":    ("#a9532f", "#e07f49", "#d98a5e", "#000000", 0.00, 0.82, 0.30, 0.10, 0.25),
  "2":    ("#5e3927", "#b05f35", "#a8714f", "#4a6a58", 0.10, 0.60, 0.36, 0.25, 0.50),
  "3":    ("#453022", "#4c8062", "#ab7847", "#37664a", 0.52, 0.56, 0.32, 0.38, 0.70),
  "4":    ("#1f4a34", "#5f9c7c", "#8f8048", "#256044", 1.00, 0.62, 0.30, 0.45, 0.80),
  "gold": ("#ffac22", "#ff9f1c", "#ffdc8a", "#000000", 0.00, 1.00, 0.22, 0.00, 0.05),
}
# Where light comes from: direction, colour, strength, how wide the lamp is.
LAMPS = [((-0.55, -0.72, 0.75), (1.0, 0.97, 0.92), 2.5, 0.20), ((0.75, 0.55, 0.60), (0.80, 0.90, 1.0), 0.55, 0.25), ((-0.05, -0.35, 1.0), (1, 1, 1), 0.42, 0.45)]

def strike(job):
    name, turn_i = job; field, beside, high, green, much, shine, rough, wear, pits = AGES[name]; turn = 0 if name == "gold" else TURNS[turn_i]
    h, raised = relief(turn, wear)
    c, s = np.cos(turn), np.sin(turn); g = np.random.default_rng(11 + turn_i)
    fine = noise(3 + turn_i, (S // 5, 1.0), (S // 12, 0.8)); patch = noise(21 + turn_i, (5, 1.0), (11, 0.7), (26, 0.45), (60, 0.25)); grain = noise(41 + turn_i, (40, 0.6), (110, 0.8), (240, 0.7))
    # Pits and knocks: more with age.
    dents = np.clip(noise(61 + turn_i, (70, 1.0), (130, 0.7)) - 1.75, 0, 1.2) * 0.0035 * pits
    marks = np.zeros((S, S), np.float32); im = Image.new("L", (S, S)); dr = ImageDraw.Draw(im)
    for _ in range(int(26 * (0.4 + wear))):
        x, y, a, l = g.uniform(0, S), g.uniform(0, S), g.uniform(0, 3.14), g.uniform(0.03, 0.16) * R; dr.line([(x, y), (x + l * np.cos(a), y + l * np.sin(a))], fill=int(g.uniform(50, 190)), width=2)
    marks = blur(np.asarray(im, np.float32) / 255, 1.0) * 0.0016
    h = h + fine * 0.00024 * (0.10 + pits) - dents - marks
    gy, gx = np.gradient(h * R * 1.55); nz = 1 / np.sqrt(1 + gx * gx + gy * gy); nx, ny = -gx * nz, -gy * nz
    # The dish of the whole coin catches the lamp unevenly, as a photograph shows it.
    nx = nx + xx * 0.17; ny = ny + yy * 0.17
    hollow = np.clip((blur(h, R * 0.030) - h) / 0.009, 0, 1); deep = np.clip((blur(h, R * 0.012) - h) / 0.0045, 0, 1); near = np.clip(blur(raised, R * 0.022) / 0.010, 0, 1) * (1 - smooth(0.006, 0.016, raised))
    top = smooth(0.020, 0.034, raised) * (0.55 + 0.45 * smooth(-1, 1, grain))
    col = np.broadcast_to(rgb(field), (S, S, 3)).copy()
    col = mix(col, rgb(beside), np.clip(near * 0.75 + hollow * 0.35 + 0.10 * patch * (0.3 + wear), 0, 1))
    if much:
        spread = smooth(1.0 - 2.0 * much, 2.3 - 2.0 * much, 0.34 * patch + 1.5 * near + 0.7 * hollow + 0.10 * grain + 0.5 * smooth(0.45, 0.85, rr))
        col = mix(col, mix(np.broadcast_to(rgb(green), (S, S, 3)), rgb(beside), np.clip(near * 0.62 + 0.05 * grain + 0.07 * patch, 0, 1)), spread * (0.92 if much > 0.3 else 0.6))
        shine_map = shine * (1 - 0.45 * spread)
    else: shine_map = np.full((S, S), shine, np.float32)
    rub = top * (0.35 + 0.5 * wear if wear else 0.08)
    col = mix(col, rgb(high), rub); shine_map = shine_map + rub * 0.25 * (1 - shine)
    col = col * (1 + 0.075 * (0.4 + wear) * patch + 0.05 * pits * grain)[..., None]
    # The tone runs a little warmer and cooler across a coin that has aged.
    warm = noise(81 + turn_i, (4, 1.0), (8, 0.5)) * 0.06 * wear; col = col * np.stack([1 + warm, np.ones_like(warm), 1 - warm], -1)
    # Light: a wide sky from the top left, three lamps, and shade in the hollows and behind what stands up.
    up = np.clip(0.5 + 0.5 * (nz * 0.55 - nx * 0.42 - ny * 0.62), 0, 1)
    shade = np.zeros((S, S), np.float32)
    for k in range(1, 9):
        d = k * 0.010 * R; dx, dy = int(round(-d * 0.61)), int(round(-d * 0.79)); shade = np.maximum(shade, np.roll(h, (-dy, -dx), (0, 1)) - h - k * 0.010 * 0.62)
    lit = 1 - 0.80 * smooth(0, 0.008, blur(shade, 2.0)); dull = np.clip(1 - 0.72 * deep - 0.30 * hollow, 0.12, 1)
    # Metal mirrors a bright window at the top left and a dark room elsewhere; what has gone dull shows its own colour instead.
    face = -nx * 0.55 - ny * 0.72; room = 0.10 + 1.05 * smooth(-0.16, 0.42, face) + 0.16 * smooth(0.25, 0.75, -face)
    own = 0.16 + 0.62 * up ** 2.2
    out = col * (own * (1 - 0.8 * shine_map) + room * 0.8 * shine_map)[..., None] * dull[..., None]
    # The mint's fresh lustre: two soft beams that turn with the light, on a coin that still has it.
    rays = blur(np.random.default_rng(5).standard_normal((1, 2048)).astype(np.float32), (0, 0.9), mode="wrap")[0]; rays /= rays.std()
    flow = 1 + 0.13 * np.interp((th + np.pi) / (2 * np.pi) * 2047, np.arange(2048), rays).astype(np.float32) * smooth(0.1, 0.4, rr) * (raised < 0.004)
    beam = np.exp(-(((th + 2.2 + np.pi) % np.pi - np.pi / 2) / 0.36) ** 2) * smooth(0.05, 0.45, rr) * (raised < 0.004) * 0.42 * shine ** 3
    beam = blur(beam.astype(np.float32), R * 0.012) * flow; out = out * (1 + (flow - 1) * 0.35 * shine ** 2)[..., None]
    for (lx, ly, lz), tint, power, wide in LAMPS:
        n = np.sqrt(lx * lx + ly * ly + lz * lz); lx, ly, lz = lx / n, ly / n, lz / n; hx, hy, hz = lx, ly, lz + 1; m = np.sqrt(hx * hx + hy * hy + hz * hz)
        dot = np.clip(nx * lx + ny * ly + nz * lz, 0, 1); half = np.clip((nx * hx + ny * hy + nz * hz) / m, 0, 1); a2 = np.clip((rough + wide) ** 2, 0.02, 1) ** 2
        spec = a2 / (np.pi * ((half * half) * (a2 - 1) + 1) ** 2); hold = lit if power > 1 else 1
        out += (col ** 0.88) * (dot * (0.25 - 0.13 * shine_map) * power * hold * dull)[..., None] * L(tint)
        out += (col ** 0.62 * (0.35 + 0.65 * shine_map)[..., None]) * (np.minimum(spec, 6) * dot * 0.24 * power * hold * (0.18 + 0.82 * shine_map))[..., None] * L(tint)
    out += (col ** 0.7) * beam[..., None]
    # New metal has deeper darks and hotter lights than old.
    if shine == 1: out = out * (np.clip(out, 1e-4, None) / 0.42) ** 0.22 * (1.55 if name == "gold" else 1.16)
    x = np.clip(out, 0, None); x = x * (1 + x / 5.5) / (1 + x * 0.62)                      # soft in the lights, as film is
    x = np.where(x <= 0.0031308, x * 12.92, 1.055 * np.clip(x, 1e-9, None) ** (1 / 2.4) - 0.055)
    alpha = np.clip((1.0 - rr) * R / 1.6 + 0.5, 0, 1)
    px = (np.clip(np.dstack([x, alpha]), 0, 1) * 255 + 0.5).astype(np.uint8)
    im = Image.fromarray(px, "RGBA"); im = Image.fromarray((np.asarray(im.convert("RGBa").resize((N, N), Image.LANCZOS)))  , "RGBa").convert("RGBA")
    return im

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True); jobs = [(a, t) for a in AGES for t in range(1 if a == "gold" else len(TURNS))]
    with ProcessPoolExecutor(4) as pool: struck = dict(zip(jobs, pool.map(strike, jobs)))
    # The turns of an age beside each other; the freshest and gold at full size, the rest half as large.
    for a in AGES:
        n = N if a in ("0", "gold") else N // 2; turns = [im for (age, _), im in struck.items() if age == a]; row = Image.new("RGBA", (n * len(turns), n))
        for i, im in enumerate(turns): row.paste(im.convert("RGBa").resize((n, n), Image.LANCZOS).convert("RGBA"), (i * n, 0))
        row.save(f"{OUT}/{a}.webp", quality=72, method=6, alpha_quality=80)
