// @ts-check
// What home.mjs must know of Home's posters (assets/home/posters/NAME-SHAPE.webp) to lay them out: how large each is, its own ground where it begins and ends, and all of it 16 points across, which stands in its place
// until it is there. Measured once and kept in home-pictures.json, by what is in the file: a poster drawn anew is measured, and its small copies (posters/small/) made, at the next run by itself. So are the numbers of the ten (posters/ten/).
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { crc32, deflateSync, inflateSync } from "node:zlib";

/** @typedef {{ of: string, width: number, height: number, top: number[], foot: number[], tiny: string }} Measured `of`: the file's hash; `tiny` is empty for a drawing, which is as light as that itself */
/** @typedef {{ poster: string, front: string }} Made a number: the hash of the picture it stands in, and of what is in front there */
/** @typedef {Awaited<ReturnType<typeof postersIn>>} Posters */
const FACTS = join(import.meta.dir, "home-pictures.json");
/** How wide a small copy is: what a card asks of the sharpest phone; and the second one of a wider picture: the largest phone's whole width, 440 points at three to a point. (At those points quality 68 can't be told from the picture itself, and most weigh half as much or less.) */
const SMALL = 640, LARGER = 1320;
/** And how wide in the row of ten, the first row a newcomer sees: there each KB is 5 to 10 ms of the first screen on a slow line. */
const LIGHT = 480;
/** The numbers 1 to 10 in the letters of the page's sign (N.webp: Archivo at weight 900, width 75), and what stands in front in an app's tall picture (APP.webp: 480 by 720, cut out by macOS's Vision or by its colours), alpha alone. */
const TEN = join(import.meta.dir, "home-ten");
const hash = (/** @type {Uint8Array} */ bytes) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex").slice(0, 12);

/** A picture's points, `deep` bytes each. (By way of a PNG, unpacked here: Bun.Image gives no bare points.) @param {Bun.Image} image */
async function points(image) {
  const png = Buffer.from(await image.png({ compressionLevel: 1 }).bytes()), packed = [], deep = { 2: 3, 6: 4 }[png[25]] ?? 0, width = png.readUInt32BE(16), height = png.readUInt32BE(20), wide = width * deep;
  if (!deep || png[24] !== 8) throw new Error(`a picture's points couldn't be read: a PNG of ${png[24]} bits, kind ${png[25]}`);
  for (let at = 8; at < png.length; at += 12 + png.readUInt32BE(at)) if (png.toString("latin1", at + 4, at + 8) === "IDAT") packed.push(png.subarray(at + 8, at + 8 + png.readUInt32BE(at)));
  const raw = inflateSync(Buffer.concat(packed)), data = new Uint8Array(wide * height);
  for (let y = 0; y < height; y++) {
    const from = y * (wide + 1), filter = raw[from], row = y * wide;
    for (let x = 0; x < wide; x++) {
      const left = x < deep ? 0 : data[row + x - deep], up = y ? data[row + x - wide] : 0, corner = x < deep || !y ? 0 : data[row + x - wide - deep], a = Math.abs(up - corner), b = Math.abs(left - corner), c = Math.abs(left + up - 2 * corner);
      data[row + x] = raw[from + 1 + x] + [0, left, up, (left + up) >> 1, a <= b && a <= c ? left : b <= c ? up : corner][filter];
    }
  }
  return { data, width, height, deep };
}
/** The mean colour of so many rows of a picture. @param {Awaited<ReturnType<typeof points>>} of @param {number} from @param {number} to */
function mean({ data, width, deep }, from, to) {
  const sum = [0, 0, 0];
  for (let i = from * width * deep; i < to * width * deep; i += deep) for (let k = 0; k < 3; k++) sum[k] += data[i + k];
  return sum.map((all) => Math.round(all / width / (to - from)));
}
/** One colour, as clear as `alpha` says at each point, as a PNG. @param {number} width @param {number} height @param {number[]} ink @param {(x: number, y: number) => number} alpha 0 to 1 */
function png(width, height, ink, alpha) {
  const raw = Buffer.alloc((width * 4 + 1) * height), head = Buffer.alloc(13);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) raw.set([...ink, Math.round(alpha(x, y) * 255)], y * (width * 4 + 1) + 1 + x * 4);
  head.writeUInt32BE(width, 0); head.writeUInt32BE(height, 4); head.set([8, 6], 8);
  const part = (/** @type {string} */ kind, /** @type {Buffer} */ data) => { const all = Buffer.concat([Buffer.alloc(4), Buffer.from(kind), data, Buffer.alloc(4)]); all.writeUInt32BE(data.length, 0); all.writeUInt32BE(crc32(all.subarray(4, -4)), all.length - 4); return all; };
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), part("IHDR", head), part("IDAT", deflateSync(raw)), part("IEND", Buffer.alloc(0))]);
}

/** @param {string} file @param {Uint8Array} bytes @returns {Promise<Measured>} */
async function measure(file, bytes) {
  if (file.endsWith(".svg")) {
    // (A drawing of ours: its box, and the ground it begins with, its first colour.)
    const text = new TextDecoder().decode(bytes), [, width, height] = /viewBox="0 0 (\d+) (\d+)"/.exec(text) ?? [], ground = /fill="#(\w+)"/.exec(text)?.[1]?.replace(/^(.)(.)(.)$/, "$1$1$2$2$3$3");
    if (!ground) throw new Error(`assets/home/${file}: no viewBox from 0 0, or no ground (its first fill="#…")`);
    const colour = [0, 2, 4].map((i) => parseInt(ground.slice(i, i + 2), 16));
    return { of: hash(bytes), width: Number(width), height: Number(height), top: colour, foot: colour, tiny: "" };
  }
  const its = await points(new Bun.Image(bytes)), { width, height } = its;
  const tiny = await new Bun.Image(bytes).resize(16, Math.max(1, Math.round((16 * height) / width))).webp({ quality: 60 }).toBase64();
  return { of: hash(bytes), width, height, top: mean(its, 0, Math.round(height * 0.02)), foot: mean(its, Math.round(height * 0.96), height), tiny };
}

/** @param {string} home assets/home/ @param {boolean} check nothing is written: what would be is said @param {(what: string) => void} wrong */
export async function postersIn(home, check, wrong) {
  const { numbers: had = {}, made: before = {}, ...was } = /** @type {Record<string, Measured> & { numbers?: Record<string, Made>, made?: Record<string, string[]> }} */ (existsSync(FACTS) ? JSON.parse(readFileSync(FACTS, "utf8")) : {}), facts = /** @type {Record<string, Measured>} */ ({}), asked = /** @type {Map<string, { from: string, wide: number }>} */ (new Map());
  const now = /** @type {Record<string, Made>} */ ({}), cuts = /** @type {{ name: string, of: string, make: () => Promise<Uint8Array> }[]} */ ([]);
  const list = (/** @type {string} */ folder) => (existsSync(join(home, folder)) ? readdirSync(join(home, folder)) : []).filter((name) => /-(tall|square|broad|wide)(-dark|-light)?\.(webp|svg)$/.test(name)).map((name) => `${folder}/${name}`);
  const large = list("posters"), named = new Set(large.map((file) => file.slice(8)));
  // (One that is there small alone, and not made here, only "Go back to" shows, and it is its own source.)
  const alone = new Set(list("posters/small").filter((file) => !named.has(file.slice(14)) && !before[file]));
  await Promise.all([...large, ...alone].sort().map(async (file) => {
    const bytes = readFileSync(join(home, file)), name = file.replace("small/", ""), known = /** @type {Measured | undefined} */ (was[name]);
    if (known) facts[name] = known; // (in their order)
    if (known?.of === hash(bytes)) return;
    if (check) wrong(`assets/home/${file} is new since it was measured (scripts/home-pictures.json): run bun scripts/home.mjs`);
    facts[name] = await measure(name, bytes);
  }));
  const at = (/** @type {string} */ file) => (alone.has(file.replace("posters/", "posters/small/")) ? file.replace("posters/", "posters/small/") : file);
  const of = (/** @type {string} */ file) => {
    if (!facts[file]) throw new Error(`assets/home/${file}: no such picture`);
    const { tiny, ...its } = facts[file];
    return { ...its, tiny: tiny && `data:image/webp;base64,${tiny}`, small: at(file) !== file, bytes: statSync(join(home, at(file))).size };
  };
  /** A small copy's address. (A drawing is one at any size.) */
  const small = (/** @type {string} */ file, wide = SMALL) => {
    if (file.endsWith(".svg")) return `/assets/home/${file}`;
    const name = file.replace("posters/", "posters/small/").replace(".webp", wide === SMALL ? ".webp" : `-${wide}.webp`);
    if (name !== at(file)) asked.set(name, { from: at(file), wide });
    return `/assets/home/${name}`;
  };
  return {
    has: (/** @type {string} */ file) => file in facts,
    /** Its file: a drawing where there is one. */
    file: (/** @type {string} */ name) => `posters/${name}${facts[`posters/${name}.svg`] ? ".svg" : ".webp"}`,
    of, small,
    light: (/** @type {string} */ file) => small(file, LIGHT),
    /** The number of one of the ten, as it stands in its app's tall picture with what is in front there cut from it already, an address for each ink. (Plain pictures: cut by a mask in the page, Safari on an iPhone drew some without their tops after Back.)
     * @param {string} app @param {number} n @param {{ place: { x: number, y: number, w: number, h: number }, at: number[], ink: string[] }} how where the picture lies in the card, in parts of it; where the number stands, in hundredths; its inks */
    numbers(app, n, { place, at: [left, top, high], ink }) {
      const [digits, front] = [`${n}.webp`, `${app}.webp`].map((file) => { if (!existsSync(join(TEN, file))) throw new Error(`scripts/home-ten/${file}: no such file`); return readFileSync(join(TEN, file)); }), W = LIGHT, H = LIGHT * 1.5;
      const of = hash(Buffer.from(JSON.stringify([hash(digits), hash(front), place, left, top, high, ink]))), it = { poster: (facts[`posters/${app}-tall.webp`] ?? facts[`posters/${app}-tall-dark.webp`]).of, front: hash(front) }, was = had[app];
      // (What is in front was cut from the picture that stood there then.)
      if (was && was.poster !== it.poster && was.front === it.front) wrong(`posters/${app}-tall is drawn anew, and its number (scripts/home-ten/${app}.webp) is still cut by the old one: cut out what stands in front in it, or, where that is the same, take ${app} out of "numbers" in scripts/home-pictures.json`), (it.poster = was.poster);
      now[app] = it;
      return ink.map((colour, k) => {
        const name = `posters/ten/${app}${k ? "-day" : ""}.webp`, x0 = Math.round((left / 100) * W), y0 = Math.round((top / 100) * H);
        cuts.push({ name, of, make: async () => {
          const its = await new Bun.Image(digits).metadata(), a = await points(new Bun.Image(digits).resize(Math.round((its.width * high * H) / 100 / its.height), Math.round((high * H) / 100))), b = await points(new Bun.Image(front).resize(Math.round(place.w * W), Math.round(place.h * H)));
          const over = (/** @type {number} */ x, /** @type {number} */ y) => (x < 0 || y < 0 || x >= b.width || y >= b.height ? 0 : b.data[(y * b.width + x) * 4 + 3] / 255), [dx, dy] = [x0 - Math.round(place.x * W), y0 - Math.round(place.y * H)];
          return new Bun.Image(png(a.width, a.height, [1, 3, 5].map((i) => parseInt(colour.slice(i, i + 2), 16)), (x, y) => (a.data[(y * a.width + x) * 4 + 3] / 255) * (1 - over(x + dx, y + dy)))).webp({ quality: 80 }).bytes();
        } });
        return `/assets/home/${name}`;
      });
    },
    /** Every size a picture is there in. @param {string} file */
    srcset(file) {
      if (file.endsWith(".svg")) return small(file);
      const { width } = of(file), sizes = [[small(file), Math.min(SMALL, width)], ...(width > LARGER ? [[small(file, LARGER), LARGER]] : []), ...(width > SMALL && at(file) === file ? [[`/assets/home/${file}`, width]] : [])];
      return sizes.map(([address, wide]) => `${address} ${wide}w`).join(", ");
    },
    /** What was asked for is made, and what was measured kept. */
    async keep() {
      const copies = [...asked].map(([name, { from, wide }]) => {
        const its = facts[from.replace("small/", "")], quality = its.width <= wide ? 86 : wide === LIGHT ? 70 : wide === LARGER ? 68 : 82;
        return { name, of: `${its.of} ${wide} ${quality}`, make: () => { const image = new Bun.Image(readFileSync(join(home, from))); return (its.width > wide ? image.resize(wide) : image).webp({ quality }).bytes(); } };
      });
      // (Each is known by what it was made of and by what is in it: one swapped or damaged is made again too.)
      const made = /** @type {Record<string, string[]>} */ ({});
      for (const { name, of, make } of [...copies, ...cuts]) {
        const file = join(home, name), is = existsSync(file) && hash(readFileSync(file));
        if (is && before[name]?.[0] === of && before[name][1] === is) { made[name] = before[name]; continue; }
        if (check) { wrong(`assets/home/${name}: not what home.mjs made of its picture as it is now: run bun scripts/home.mjs`); continue; }
        const bytes = await make();
        await Bun.write(file, bytes);
        made[name] = [of, hash(bytes)];
        console.log(`assets/home/${name} made`);
      }
      const text = `{\n"numbers": ${JSON.stringify(now)},\n"made": {\n${Object.entries(made).map(([name, its]) => `${JSON.stringify(name)}: ${JSON.stringify(its)}`).join(",\n")}\n},\n${Object.entries(facts).sort(([a], [b]) => (a < b ? -1 : 1)).map(([name, it]) => `${JSON.stringify(name)}: ${JSON.stringify(it)}`).join(",\n")}\n}\n`;
      if (!check && (!existsSync(FACTS) || readFileSync(FACTS, "utf8") !== text)) writeFileSync(FACTS, text), console.log("scripts/home-pictures.json written");
    },
  };
}
