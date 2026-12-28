// Draws /settled/'s pictures at the server's total, and writes the page with them:
//   bun scripts/settled/draw.mjs            all, with the last block's figures: once the total has passed a trillion, some 18 times a year
//   bun scripts/settled/draw.mjs WORD       those whose name holds WORD, with the figures the page has
// It draws the picture of the next trillion too, which the page shows by itself from the moment the total is there. So there is no hurry: any day before the trillion after that.
// One after another on this computer, some 2 hours; EACH="command" puts that before each picture's own command, twelve at a time (a queue of other computers: it is sent the folder scripts/settled and the cameras, and brings back out/).
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { $ } from "bun";
import { get } from "../own-server.mjs";

const HERE = import.meta.dir, SITE = join(HERE, "../../website"), WORDS = join(SITE, "settled/words.js"), [word = ""] = process.argv.slice(2);
if (!word) {
  const all = await get("/api/series/bulk?index=height&start=-1&series=transfer_volume_cumulative_usd,transfer_volume_usd,fees_cumulative_usd,market_cap"), [total, added, fees, worth] = all.map((/** @type {{ data: number[] }} */ { data }) => Math.round(data[0]));
  const day = new Date().toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" }), text = await Bun.file(WORDS).text(), line = `export const drawn = { block: ${all[0].end - 1}, day: "${day}", total: ${total}, added: ${added}, fees: ${fees}, worth: ${worth} };`;
  if (![total, added, fees, worth].every(Number.isFinite) || !/^export const drawn = .*$/m.test(text)) throw new Error("the server gave no figures, or words.js has no line for them");
  await Bun.write(WORDS, text.replace(/^export const drawn = .*$/m, line));
}
await $`bun ${join(HERE, "page.mjs")}`; // (It refuses figures the page's words aren't true of: before the hours of drawing, not after.)
const { shots } = await import("./shots.mjs"), names = Object.keys(shots).filter((name) => name.includes(word));
if (!names.length) throw new Error(`no picture's name holds "${word}"`);
const out = mkdtempSync(join(tmpdir(), "settled-")), each = process.env.EACH?.split(" ") ?? [];
await Bun.write(join(out, "shots.json"), JSON.stringify(shots));
const left = [...names], failed = /** @type {string[]} */ ([]);
await Promise.all(Array.from({ length: each.length ? 12 : 1 }, async () => {
  for (let name; (name = left.shift()); ) {
    const run = each.length ? $`${each} --send ${HERE} --send ${join(out, "shots.json")} --get out=${out} -- env PARTS=4 bun settled/salt.mjs shots.json ${name} out` : $`bun ${join(HERE, "salt.mjs")} ${join(out, "shots.json")} ${name} ${out}`;
    if ((await run.nothrow()).exitCode || !(await Bun.file(join(out, `${name}.webp`)).exists())) { failed.push(name); continue; }
    await Bun.write(join(SITE, name.startsWith("settled-") ? "assets/home/posters" : "settled", `${name}.webp`), Bun.file(join(out, `${name}.webp`)));
    // (Home opens with a light copy of its two, which the picture itself then covers: home-big.mjs.)
    const [, shape, theme] = /^settled-(tall|wide)-(\w+)$/.exec(name) ?? [];
    if (shape) await Bun.write(join(SITE, "assets/home/posters", `settled-first-${shape}-${theme}.webp`), await new Bun.Image(await Bun.file(join(out, `${name}.webp`)).bytes()).resize(shape === "tall" ? 800 : 1600).webp({ quality: 30 }).bytes());
  }
}));
if (failed.length) throw new Error(`not drawn: ${failed.join(", ")} (each again by its name)`);
await $`bun ${join(HERE, "page.mjs")}`;
