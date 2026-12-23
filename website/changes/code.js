// What a pasted text is made of, in any language: its comments, its strings, its brackets.

/** How each sign's languages write what isn't code. @type {Record<string, string>} */
const comments = { "// ": "(?<!:)\\/\\/.*|\\/\\*[^]*?\\*\\/", "# ": "(?<!\\S)#.*", "-- ": "--.*", "' ": "'.*", "% ": "%.*" };
/** What a language that writes a comment so is known by. @type {[sign: string, lines: RegExp][]} */
const signs = [
  ["// ", /^[ \t]*\/\/|;[ \t]*$|=>|^[ \t]*(?:const|let|var|use|fn|func|package|export|function)\s|\bawait\s/gm],
  ["# ", /^[ \t]*#(?![[!]|include|define|if|endif|pragma)|^[ \t]*(?:def|elif|from|import)\s[^{"';]*$|^[ \t]*(?:curl|echo|for|with|if)\s[^({]*$|\bprint\(|:[ \t]*$|^[ \t]*[A-Za-z_]+[ \t]*=[ \t]*[^;{]*$|^[ \t]*-\s\w|^[ \t]*[\w.]+[ \t]*<-\s/gm],
  // (Lua, Visual Basic. Surer than the signs above, which they share lines with. A shell's `local` has no room around its `=`.)
  ["-- ", /^[ \t]*--\s|^[ \t]*local\s+(?:function\s|[\w, ]+\s=\s)/gm],
  ["' ", /^[ \t]*(?:Dim|End (?:Sub|Function|If)|Sub|Private Sub|Public Function)\b/gm],
];

/** How the code writes a comment: "" where it has none, as in JSON or a list, or can't be told. @param {string} text */
export function comment(text) {
  const [, script] = text.match(/^#!(.*)/) ?? [];
  if (script !== undefined) return /\b(?:node|deno|bun)\b/.test(script) ? "// " : "# ";
  // (SQL and MATLAB end their lines as JavaScript does.)
  if (/^\s*(?:--\s.*\s+)*(?:SELECT\s+[^=\s]|INSERT\s+INTO\s|UPDATE\s+\S+\s+SET\s|CREATE\s+(?:TABLE|VIEW|INDEX)\s|WITH\s+\w+\s+AS\s)/i.test(text)) return "-- ";
  if (/\bwebread\(|^%\s/m.test(text)) return "% ";
  const [slashes, hashes, ...surer] = signs.map(([sign, lines]) => ({ sign, count: text.match(lines)?.length ?? 0 }));
  const sure = surer.find(({ count }) => count && !slashes.count);
  if (sure) return sure.sign;
  if (!slashes.count && (!hashes.count || /^\s*[{[]\s*["\]}[]/.test(text))) return "";
  return (slashes.count >= hashes.count ? slashes : hashes).sign;
}

const blank = (/** @type {string} */ found) => found.replace(/[^\n]/g, " ");
/** A string in these quotes, on one line unless it ends in a \\. @param {string} quotes */
const line = (quotes) => [...quotes].map((quote) => `${quote}(?:\\\\[^]|[^${quote}\\\\\\n])*${quote}`).join("|");
/** What stands in a template's `${…}`, but for another template. */
const HELD = new RegExp(`${line(`"'`)}|[{}\`]`, "g");
const TEMPLATE = /\\[^]|`|\$\{/g;

/** Where the template that opens before `at` ends, or -1. @param {string} text @param {number} at @returns {number} */
function ends(text, at) {
  for (;;) {
    TEMPLATE.lastIndex = at;
    const found = TEMPLATE.exec(text);
    if (!found) return -1;
    if (found[0] === "`") return found.index;
    at = found.index + found[0].length;
    for (let depth = found[0] === "${" ? 1 : 0; depth; ) {
      HELD.lastIndex = at;
      const held = HELD.exec(text);
      if (!held) return -1;
      at = held.index + held[0].length;
      if (held[0] === "{") depth++;
      else if (held[0] === "}") depth--;
      else if (held[0] === "`" && (at = ends(text, at) + 1) === 0) return -1;
    }
  }
}

/**
 * Code apart from what it says, each part in its place. `text`: without its comments. `bare`: without its strings' words too;
 * what the code puts in a string (`${x}`, `{x}`) is code and stays. `strings`: where the words of each stand, a string before those within it.
 * @param {string} source @param {string} mark how it writes a comment
 */
export function parts(source, mark) {
  // (Several backticks fence code in; one may open a template over many lines only where JavaScript or Go is written.)
  const strings = mark === "' " ? line('"') : `\`\`\`|"""[^]*?"""|'''[^]*?'''|${line(`"'`)}|${mark === "// " ? "`" : line("`")}`;
  const token = new RegExp(mark ? `${strings}|${comments[mark]}` : strings, "g");
  /** @type {{ start: number, from: number, to: number, end: number }[]} */
  const found = [];
  let text = "", bare = "", texted = 0, bared = 0;
  /** @param {number} at @param {number} end */
  const walk = (at, end) => {
    for (;;) {
      token.lastIndex = at;
      const one = token.exec(source);
      if (!one || one.index >= end) return;
      const start = one.index, open = one[0].match(/^(?:"""|'''|["'`])/)?.[0];
      at = start + one[0].length;
      if (one[0] === "```") continue;
      if (!open || (open === "'" && mark === "' ")) {
        text += source.slice(texted, start) + blank(one[0]);
        bare += source.slice(bared, start) + blank(one[0]);
        texted = bared = at;
        continue;
      }
      if (one[0] === "`") {
        const close = ends(source, at);
        if (close < 0 || close >= end) continue;
        at = close + 1;
      }
      const from = start + open.length, to = at - open.length;
      found.push({ start, from, to, end: at });
      bare += source.slice(bared, start);
      bared = start;
      for (const { 0: hole, 1: held, index } of source.slice(from, to).matchAll(/\$?\{([^{}]*)\}/g)) {
        const holds = from + index + hole.length - 1 - held.length;
        bare += blank(source.slice(bared, holds));
        bared = holds;
        walk(holds, holds + held.length);
        bare += source.slice(bared, holds + held.length);
        bared = holds + held.length;
      }
      bare += blank(source.slice(bared, at));
      bared = at;
    }
  };
  walk(0, source.length);
  return { text: text + source.slice(texted), bare: bare + source.slice(bared), strings: found };
}

/** The brackets of `bare`: the one each place is within, or -1, and where each closes. @param {string} bare */
export function brackets(bare) {
  const within = new Int32Array(bare.length + 1).fill(-1), shut = new Map();
  let open = -1;
  for (let i = 0; i < bare.length; i++) {
    const sign = bare.charCodeAt(i), closes = sign === 41 || sign === 93 || sign === 125;
    if (closes && open >= 0) {
      shut.set(open, i);
      open = within[open];
    }
    within[i] = open;
    if (sign === 40 || sign === 91 || sign === 123) open = i;
  }
  within[bare.length] = open;
  return { within, shut: (/** @type {number} */ open) => shut.get(open) ?? bare.length };
}
