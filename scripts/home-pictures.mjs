// @ts-check
// What home.mjs must know of Home's posters (assets/home/posters/NAME-SHAPE.webp) to lay them out: how large each is, its own ground where it begins and ends, and all of it 16 points across, which stands in its place
// until it is there. Measured once and kept in home-pictures.json, by what is in the file: a poster drawn anew is measured, and its small copies (posters/small/) made, at the next run by itself.
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inflateSync } from "node:zlib";

/** @typedef {{ of: string, width: number, height: number, top: number[], foot: number[], tiny: string }} Measured `of`: the file's hash */
/** @typedef {Awaited<ReturnType<typeof postersIn>>} Posters */
const FACTS = join(import.meta.dir, "home-pictures.json");
/** How wide a small copy is: what a card asks of the sharpest phone; and a second one beside a picture that is `FROM` wide. */
const SMALL = 640, LARGER = 1280, FROM = 1600;
const hash = (/** @type {Uint8Array} */ bytes) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex").slice(0, 12);

/** The mean colour of a picture's highest part and of its lowest. (By way of a PNG, unpacked here: Bun.Image gives no bare points, and made one point wide it misses the mean by up to twenty.)
 * @param {Uint8Array} bytes @param {number} height @param {number} top @param {number} foot parts of the height */
async function ends(bytes, height, top, foot) {
  const png = Buffer.from(await new Bun.Image(bytes).png({ compressionLevel: 1 }).bytes()), data = [], deep = { 2: 3, 6: 4 }[png[25]], wide = png.readUInt32BE(16) * (deep ?? 0);
  if (!deep || png[24] !== 8) throw new Error(`a picture's points couldn't be read: a PNG of ${png[24]} bits, kind ${png[25]}`);
  for (let at = 8; at < png.length; at += 12 + png.readUInt32BE(at)) if (png.toString("latin1", at + 4, at + 8) === "IDAT") data.push(png.subarray(at + 8, at + 8 + png.readUInt32BE(at)));
  const raw = inflateSync(Buffer.concat(data)), sums = [[0, 0, 0], [0, 0, 0]], rows = [Math.round(height * top), height - Math.round(height * (1 - foot))];
  let above = new Uint8Array(wide), row = new Uint8Array(wide);
  for (let y = 0; y < height; y++, [above, row] = [row, above]) {
    const from = y * (wide + 1), filter = raw[from], sum = y < rows[0] ? sums[0] : y >= height - rows[1] ? sums[1] : null;
    for (let x = 0; x < wide; x++) {
      const left = x < deep ? 0 : row[x - deep], up = above[x], corner = x < deep ? 0 : above[x - deep], a = Math.abs(up - corner), b = Math.abs(left - corner), c = Math.abs(left + up - 2 * corner);
      row[x] = raw[from + 1 + x] + [0, left, up, (left + up) >> 1, a <= b && a <= c ? left : b <= c ? up : corner][filter];
      if (sum && x % deep < 3) sum[x % deep] += row[x];
    }
  }
  return sums.map((sum, i) => sum.map((all) => Math.round((all * deep) / wide / rows[i])));
}

/** @param {Uint8Array} bytes @returns {Promise<Measured>} */
async function measure(bytes) {
  const { width, height } = await new Bun.Image(bytes).metadata(), [top, foot] = await ends(bytes, height, 0.02, 0.04);
  const tiny = await new Bun.Image(bytes).resize(16, Math.max(1, Math.round((16 * height) / width))).webp({ quality: 60 }).toBase64();
  return { of: hash(bytes), width, height, top, foot, tiny };
}

/** @param {string} home assets/home/ @param {boolean} check nothing is written: what would be is said @param {(what: string) => void} wrong */
export async function postersIn(home, check, wrong) {
  /** @type {Record<string, Measured>} */
  const was = existsSync(FACTS) ? JSON.parse(readFileSync(FACTS, "utf8")) : {}, facts = /** @type {typeof was} */ ({}), changed = new Set(), asked = /** @type {Map<string, { from: string, wide: number }>} */ (new Map());
  const list = (/** @type {string} */ folder) => (existsSync(join(home, folder)) ? readdirSync(join(home, folder)) : []).filter((name) => /-(tall|square|broad|wide)(-dark|-light)?\.webp$/.test(name)).map((name) => `${folder}/${name}`);
  const large = list("posters"), named = new Set(large.map((file) => file.slice(8)));
  // (One that is there small alone, only "Go back to" shows, and it is its own source.)
  const alone = new Set(list("posters/small").filter((file) => !named.has(file.slice(14))));
  await Promise.all([...large, ...alone].sort().map(async (file) => {
    const bytes = readFileSync(join(home, file)), name = file.replace("small/", ""), known = was[name];
    facts[name] = known; // (in their order)
    if (known?.of === hash(bytes)) return;
    changed.add(name);
    if (check) wrong(`assets/home/${file} is new since it was measured (scripts/home-pictures.json): run bun scripts/home.mjs`);
    facts[name] = await measure(bytes);
  }));
  const at = (/** @type {string} */ file) => (alone.has(file.replace("posters/", "posters/small/")) ? file.replace("posters/", "posters/small/") : file);
  const of = (/** @type {string} */ file) => {
    if (!facts[file]) throw new Error(`assets/home/${file}: no such picture`);
    const { tiny, ...its } = facts[file];
    return { ...its, tiny: `data:image/webp;base64,${tiny}`, small: at(file) !== file, bytes: statSync(join(home, at(file))).size };
  };
  /** A small copy's address. */
  const small = (/** @type {string} */ file, wide = SMALL) => {
    const name = file.replace("posters/", "posters/small/").replace(".webp", wide === SMALL ? ".webp" : `-${wide}.webp`);
    if (at(file) === file) asked.set(name, { from: file, wide });
    return `/assets/home/${name}`;
  };
  return {
    has: (/** @type {string} */ file) => file in facts,
    of, small,
    /** Every size a picture is there in. @param {string} file */
    srcset(file) {
      const { width } = of(file), sizes = [[small(file), Math.min(SMALL, width)], ...(width > FROM ? [[small(file, LARGER), LARGER]] : []), ...(width > SMALL && at(file) === file ? [[`/assets/home/${file}`, width]] : [])];
      return sizes.map(([address, wide]) => `${address} ${wide}w`).join(", ");
    },
    /** What was asked for is made, and what was measured kept. */
    async keep() {
      for (const [name, { from, wide }] of asked) {
        if (existsSync(join(home, name)) && !changed.has(from)) continue;
        if (check) { wrong(`assets/home/${name}: no copy of ${from} as it is now: run bun scripts/home.mjs`); continue; }
        const image = new Bun.Image(readFileSync(join(home, from))), { width } = of(from);
        await Bun.write(join(home, name), await (width > wide ? image.resize(wide).webp({ quality: 82 }) : image.webp({ quality: 86 })).bytes());
        console.log(`assets/home/${name} made`);
      }
      const now = `{\n${Object.entries(facts).sort(([a], [b]) => (a < b ? -1 : 1)).map(([name, it]) => `${JSON.stringify(name)}: ${JSON.stringify(it)}`).join(",\n")}\n}\n`;
      if (!check && (!existsSync(FACTS) || readFileSync(FACTS, "utf8") !== now)) writeFileSync(FACTS, now), console.log("scripts/home-pictures.json written");
    },
  };
}
