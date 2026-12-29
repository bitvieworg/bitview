// Reads code for Bitview's series names and links, and writes today's in. It answers from lists the page holds: nothing it
// reads is sent. A name is written in only where the API is asked for it, a link or a name in quotes, and only when its
// numbers are the same. Anything else stays as it was, with a comment above it: a name that needs a person, and a word that
// may be the code's own. A variable is the code's own, and works under any name.
import { escape } from "./changelog.js";
import { comment, parts } from "./code.js";
import { routes } from "./sent.js";

/**
 * What became of a name, a row of names.txt. `todo`: "nothing" (it still answers), "rename" (write `now`), "convert"
 * (another unit under `now`: old numbers times `multiply`), "check" (other numbers), "stopped" (`now` is "-"). `answers`:
 * the old name is still served, with today's numbers.
 * @typedef {{ was: string, now: string, todo: "nothing" | "rename" | "convert" | "check" | "stopped", multiply: number, since: string, note: string, answers?: boolean }} Row
 * What the text holds of it: its place, and a row, or "works" (served today), "unknown" (never a name of ours), "unread"
 * (it may be ours or the code's own; `host`: or another site's).
 * @typedef {{ start: number, end: number, text: string, row?: Row, is: Row["todo"] | "works" | "unknown" | "unread", client?: true, host?: true }} Hit
 * @typedef {ReturnType<typeof listed>} Lists
 * @typedef {{ n: number, parts: { text: string, hit?: Hit }[], hits: Hit[], above: string[] }} Line  above: the comments over it
 */

/** names.txt's lines by name, each read when it is asked for. @param {string} names @returns {Map<string, string>} */
export const table = (names) => new Map(names.trimEnd().split("\n").slice(1).map((line) => [line.slice(0, line.indexOf("\t")), line]));

/** @param {Map<string, string>} rows names.txt's lines @param {string} name @returns {Row | undefined} */
export function row(rows, name) {
  const line = rows.get(name);
  if (!line) return;
  const [was, now, todo, multiply, since, note, answers] = line.split("\t");
  return { was, now, todo: /** @type {Row["todo"]} */ (todo), multiply: Number(multiply || 1), since, note, answers: Boolean(answers) };
}

const grouped = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 });
/** What code did to the old numbers and must stop doing. @param {number} multiply */
const sum = (multiply) => `If your code ${multiply < 1 ? `divides it by ${grouped.format(1 / multiply)}` : `multiplies it by ${grouped.format(multiply)}`} anywhere, take that out`;

/**
 * What a hit asks of a person, in a sentence or two; "" when it asks nothing.
 * @param {Hit} hit @param {(version: string) => string} day a release's day @returns {string}
 */
export function asks({ row, is, text, client, host }, day) {
  if (client) return `${text}: a path of the client's own. Update the client and run it: a path that is gone fails at once.`;
  if (is === "unread" && row) {
    const told = asks({ row, is: row.todo, text, start: 0, end: 0 }, day);
    return `If this ${host ? "goes to Bitview" : "is the series"}: ${told || `${text} is now ${row.now}.`}`;
  }
  if (is === "unread") return `${text}: put together as the code runs, so it can't be read here.`;
  if (is === "unknown" && text.startsWith("/")) return `${text}: not an address of Bitview's.`;
  if (is === "unknown") return `${text}: not in Bitview today, nor in a release since 0.12.2.`;
  if (!row || row.todo === "nothing" || row.todo === "rename") return "";
  const { was, now, multiply, since, note } = row, kept = was === now, still = row.answers ? ` ${was} still answers, with the new numbers.` : "";
  const [unit, ...rest] = note.split("; "), [from, to] = multiply === 1 ? [] : unit.split(" to ");
  const more = (to ? rest : [note]).join("; "), also = to && more ? ` It is also ${more}.` : "";
  if (row.todo === "stopped") return `${was} was removed. ${note ? `${note[0].toUpperCase()}${note.slice(1)}.` : `Nothing ${was.startsWith("/") ? "answers in its place" : "gives the same numbers"}: take it out, and whatever uses it.`}`;
  if (since === "next") return `${was} changes with the next release: ${note}.`;
  if (kept && to) return `${was} is in ${to} since ${day(since)}, not ${from}. Written before? ${sum(multiply)}.${also}`;
  if (kept) return `${was} changed on ${day(since)}: ${more}. Written since? It is right.`;
  if (to) return `${was} is now ${now}, in ${to}, not ${from}. ${sum(multiply)}, then write ${now}.${also}${still}`;
  return `${was} is now ${now}, ${more}. See that its numbers fit, then write it.${still}`;
}

/** A path of the API as a pattern, `{…}` one step of it. @param {string} path */
const pattern = (path) => new RegExp(`^${path.replace(/[.]/g, "\\.").replace(/\{[^}]+\}/g, "[^/]+")}$`);

/**
 * All that code is read against, laid out once: names.txt, the series served today, and what openapi.json says of the API.
 * @param {Map<string, string>} rows @param {Iterable<string>} series @param {any} api
 */
export function listed(rows, series, api) {
  const now = new Set(series);
  /** The fields of the API's answers. @type {Set<string>} */
  const words = new Set();
  const walk = (/** @type {any} */ part) => {
    if (typeof part !== "object" || !part) return;
    for (const field in part.properties) words.add(field);
    Object.values(part).forEach(walk);
  };
  walk(api);

  const all = [...rows.keys(), ...now], begin = new Set(), end = new Set();
  for (const name of all) {
    begin.add(name.slice(0, name.indexOf("_") + 1));
    end.add(name.slice(name.lastIndexOf("_")));
  }
  /** @type {Map<string, boolean>} */
  const asked = new Map();
  /** Whether a name begins or ends so: by its first or last word, then by looking. @param {"startsWith" | "endsWith"} side @param {string} part */
  const some = (side, part) => {
    if (!(side === "startsWith" ? begin.has(part.slice(0, part.indexOf("_") + 1)) : end.has(part.slice(part.lastIndexOf("_"))))) return false;
    const key = side + part, said = asked.get(key) ?? all.some((name) => name[side](part));
    asked.set(key, said);
    return said;
  };
  const steps = (/** @type {string} */ path) => path.split("{").length, paths = Object.keys(api.paths), own = [...rows.keys()].filter((name) => !/^[a-z\d_]+$/.test(name));
  return {
    rows,
    now,
    words,
    paths,
    /** @type {Set<string>} */
    indexes: new Set(api.components.schemas.Index.enum),
    /** The API's paths as patterns: those changed or gone, the most exact first, and those served. */
    old: own.filter((name) => name.startsWith("/api/")).sort((a, b) => steps(a) - steps(b)).map((name) => ({ row: /** @type {Row} */ (row(rows, name)), match: pattern(name) })),
    live: paths.map(pattern),
    /** The options whose name or whose values changed, and the one that names series. */
    options: ["series", ...new Set(own.flatMap((name) => name.match(/^[a-z]+(?==)/) ?? []))],
    /** Whether a name of ours begins or ends as one that is put together does: `parts` stand before, between and after what the code puts in. @param {string[]} parts */
    partly: (parts) => {
      const head = parts[0], tail = parts[parts.length - 1];
      return parts.every((part) => /^[a-z\d_]*$/.test(part)) && ((/^[a-z\d]+_([a-z\d_]*_)?$/.test(head) && some("startsWith", head)) || (/^_[a-z\d_]*[a-z\d]$/.test(tail) && some("endsWith", tail)));
    },
  };
}

/** A name with an underscore, that isn't a shell's or PHP's variable, an option or a function. */
const NAMES = /(?<![\w$]|--)[a-z\d]+_[a-z\d_]+(?![\w$(]|-\w)/g;
/** What names a variable, or a function's own word for what it is given. (Blanks are matched one way only: comments and strings leave long runs of them.) */
const DECLARED = /\b(?:const|let|var|def|fn|func|function|local|my|for|val)\s+(?:mut\s+)?([a-z\d_]+)|(?<!\w)([a-z\d]+_[a-z\d_]*)\s*(?::\s*[\w<>[\], |.?]+(?:[^\S ]\s*)?)?(?:<-|(?:[-+*/%|&:]|\?\?|\|\|)?=(?!=))|\b(?:def|function|func|fn)\s*\w*\s*\(([^()]*)\)|\(([^()]*)\)\s*=>/g;

/**
 * Every name and link of Bitview's in `source`, in its order.
 * @param {string} source @param {Lists} lists @returns {Hit[]}
 */
export function read(source, lists) {
  const mark = comment(source), pasted = parts(source, mark), { text, bare, strings } = pasted;
  /** @type {Hit[]} */
  const hits = [];
  const { old, live, partly, options } = lists;
  const taken = new Uint8Array(text.length + 1);
  const free = (/** @type {number} */ start, /** @type {number} */ end) => !taken.subarray(start, end).includes(1);
  /** @param {Hit} hit */
  const put = (hit) => void (free(hit.start, hit.end) && (hits.push(hit), taken.fill(1, hit.start, hit.end)));
  /** @param {number} start @param {string} text @param {Row | undefined} row @param {Hit["is"]} is */
  const add = (start, text, row, is = row?.todo ?? "works") => put({ start, end: start + text.length, text, row, is });
  /** One that may be ours: left, with what became of ours. @param {number} start @param {string} text @param {Row | undefined} row @param {true} [host] */
  const maybe = (start, text, row, host) => void (row && row.todo !== "nothing" && put({ start, end: start + text.length, text, row, is: "unread", host }));
  const known = (/** @type {string} */ name) => lists.rows.has(name) || lists.now.has(name);

  /** A series, by its name; `sure`: the text says that it is one. @param {string} name @param {number} start */
  const series = (name, start, sure = true) => {
    if (known(name)) return add(start, name, row(lists.rows, name));
    // (Up to 0.12.2 `Price` and `price-close` were read as `price` and `price_close`.)
    const folded = name.toLowerCase().replaceAll("-", "_");
    if (sure && folded !== name) {
      const now = row(lists.rows, folded);
      if (now && now.todo !== "nothing") return add(start, name, { ...now, was: name });
      if (now || lists.now.has(folded)) return add(start, name, { was: name, now: now?.now ?? folded, todo: "rename", multiply: 1, since: "0.13.0", note: "" });
    }
    if (sure) add(start, name, undefined, "unknown");
  };
  const whole = /^[\w-]+$/, made = /[$%{}]/;
  /** One written whole, or put together as the code runs. @param {string} name @param {number} start */
  const seriesIn = (name, start) => {
    if (whole.test(name)) series(name, start);
    else if (made.test(name) && !/^%2C$/i.test(name) && /[a-z\d]_[$%{]|[}\w]_[a-z\d]/.test(name) && !/^\$?\{[^}]*\}$/.test(name)) add(start, name, undefined, "unread");
  };
  /** A word a path or a query spells its own way. @param {string} key @param {string} value @param {number} start @param {boolean} ours */
  const word = (key, value, start, ours) => {
    const known = row(lists.rows, `${key}=${value}`);
    if (!known) return;
    const said = known.todo === "check" ? known : { ...known, was: value, now: known.now.slice(known.now.indexOf("=") + 1) || "-" };
    if (ours) add(start, value, said);
    else maybe(start, value, said, true);
  };

  // Links. One is ours at bitview.space, by the name its code gives that, where it names a series we know, or where links are all there is.
  const links = [...text.matchAll(/\/api\/(?:\$?\{[^}\n]*\}|[^\s"'`<>\\)\]|])*/g)].map(({ 0: found, index: at }) => {
    const link = found.replace(/[.,;:]+$/, ""), [path, query = ""] = link.split(/\?(.*)/s), bare = path.replace(/\/$/, "");
    const [, , group, first, second] = bare.split("/");
    return { at, link, query, bare, group, first, second, ofSeries: /^(series|metrics?|urpd|vecs)$/.test(group), named: /^(series|metric)$/.test(group) && first && !/^(count|indexes|list|search|bulk|compute)$/.test(first) };
  });
  const alone = links.length > 0 && [...links, { at: text.length }].every(({ at }, i) => !text.slice(i ? links[i - 1].at + links[i - 1].link.length : 0, at).trim());
  /** @type {Map<number, boolean | undefined>} */
  const judged = new Map();
  const at = new Map(links.map((link) => [link.at, link]));
  /** Whether the link that starts there is ours. @param {number} start @returns {boolean} */
  const ours = (start) => {
    const link = at.get(start), said = judged.get(start);
    if (!link || said !== undefined) return said ?? false;
    judged.set(start, false);
    const before = text.slice(Math.max(0, start - 200), start), { first, named, ofSeries, query } = link;
    const is = alone || /(?<![\w.-])(?:[\w-]+\.)*bitview\.space(?::\d+)?$/.test(before) || Boolean(named && (known(first) || partly(first.split(/\$?\{[^}]*\}/)))) ||
      (ofSeries && query.split(/[&=,]|%2C/i).some((word) => word.includes("_") && known(word))) || home(before.match(/([A-Za-z_]\w*)\}?["'`]?\s*[+.,]?\s*f?["'`]?$/)?.[1] ?? "") === "ours";
    judged.set(start, is);
    return is;
  };
  const { home, options: sent } = routes(pasted, ours, known);

  let rest = "", code_ = "", kept = 0;
  for (const { at, link, bare: path, group, first, second, named } of links) {
    const under = old.filter(({ row }) => row.was.startsWith(`${path}/`)), fixed = (/** @type {string} */ path) => path.split("{")[0].replace(/\/$/, "");
    const served = live.some((match) => match.test(path)) || lists.paths.some((one) => one.startsWith(`${path}/`)), is = ours(at);
    const changed = old.find(({ match }) => match.test(path))?.row ??
      (served || !under[0] ? undefined : under.every(({ row }) => row.todo === "rename") ? { ...under[0].row, was: path, now: fixed(under[0].row.now) } : under[0].row);
    if (!changed && !served) {
      // (A path of someone else's isn't ours to judge.)
      if (is && live.length && !made.test(path)) add(at, path, undefined, "unknown");
      if (!is) continue;
    }
    rest += text.slice(kept, at) + " ".repeat(link.length);
    code_ += bare.slice(kept, at) + " ".repeat(link.length);
    kept = at + link.length;
    // (What the path holds besides, a series or a cohort, is read on its own.)
    const told = changed && { ...changed, was: fixed(changed.was), now: changed.now === "-" ? "-" : fixed(changed.now) };
    if (!is) maybe(at, changed?.todo === "rename" || changed?.was === changed?.now ? told?.was ?? "" : path, changed?.todo === "rename" ? told : changed, true);
    else if (changed?.todo === "rename") add(at, /** @type {Row} */ (told).was, told);
    else if (changed) add(at, changed.was === changed.now ? fixed(changed.was) : path, changed);
    const firstAt = at + `/api/${group}/`.length, secondAt = firstAt + (first?.length ?? 0) + 1;
    if (named && !(changed && changed.todo !== "rename")) {
      const by = second && (row(lists.rows, `index=${second}`)?.now.slice("index=".length) ?? second), lost = by && (row(lists.rows, `${first}/${by}`) ?? row(lists.rows, `${row(lists.rows, first)?.now}/${by}`));
      if (is && lost) add(firstAt, `${first}/${second}`, lost);
      if (is) seriesIn(first, firstAt);
      if (second) word("index", second, secondAt, is);
    } else if (group === "urpd" && first) word("cohort", first, firstAt, is);
    if (is && free(at, at + path.length)) add(at, path, undefined);
  }
  rest += text.slice(kept);
  code_ += bare.slice(kept);

  // The options: written in where they go to Bitview, left where they go to another site, noted where the code doesn't say
  // but speaks of Bitview: by its name, a link to it, or a series' name in quotes.
  const speaks = /bitview|\bbrk[-_]?client/i.test(source) || links.some(({ at }) => judged.get(at)) || strings.some(({ from, to }) => to - from < 120 && known(text.slice(from, to)) && text.slice(from, to).includes("_"));
  if (speaks) for (const { name, at, value, start, to, query, kept, short } of sent(options)) {
    if (to === "theirs" || (to === "unsaid" && name.length === 1)) continue;
    const renamed = row(lists.rows, `${name}=`), key = renamed ? renamed.now.slice(0, -1) : name, is = to === "ours" && !kept;
    const said = renamed && { ...renamed, was: name, now: short ? `${key}: ${name}` : key };
    if (said && is) add(at, name, said);
    else maybe(at, name, said && { ...said, now: key }, true);
    if (key !== "series") word(key, value, start, is);
    else if (is && query) {
      let from = start;
      for (const one of value.split(/(,|%2C)/i)) (seriesIn(one, from), (from += one.length));
    }
  }

  // The rest: names in quotes in code, each word of anything else.
  const inOrder = () => hits.sort((a, b) => a.start - b.start);
  if (!mark && /^[\s,;]*[\w-]+(?:[\s,;]+[\w-]+)*[\s,;]*$/.test(text)) {
    const words = [...text.matchAll(/[\w-]+/g)];
    // (Every word of a list of names is one; of a sentence, those that are.)
    const sure = words.length === 1 || words.some(({ 0: name }) => name.includes("_"));
    for (const { 0: name, index } of words) series(name, index, sure && /^[a-z]/i.test(name));
    return inOrder();
  }
  const code = /[;(){}[\]=]|"\s*:/.test(rest.replace(/^[ \t]*[A-Z\d_]+=/gm, "")), outside = code ? code_ : rest;
  /** Whether the string there stands in a list, of names we all know. @param {number} start @param {number} end */
  const listed = (start, end) => {
    const list = rest.slice(rest.lastIndexOf("[", start), end + 1 + rest.slice(end, end + 1000).search(/\]|$/)).match(/^\[([\s,"'`a-z\d_]*)\]$/)?.[1].match(/[a-z\d_]+/g);
    return Boolean(list && list.length > 1 && list.every(known));
  };
  // (A column the code makes, `df["name"] = …`: its name is then the code's own, wherever it stands in quotes.)
  const makes = new Set(code ? [...rest.matchAll(/[\w)\]]\[\s*(["'])([a-z\d_]+)\1\s*\]\s*=(?![=>~])/g)].map(([, , name]) => name) : []);
  if (code) for (const { start, from, to, end } of strings) {
    const inside = rest.slice(from, to), then = rest.slice(end, end + 20), before = rest.slice(Math.max(0, start - 20), start);
    if (/^[a-z\d](?:[a-z\d_]*[a-z\d])?(?:\s*,\s*[a-z\d_]+)*$/.test(inside)) {
      // (Read by its name, or given one: `row["name"]`, `row.get("name")`, `"name":`. Not `test ? "name" : "other"`.)
      const key = (/(?:[\w)\]]\[)\s*$/.test(before) && /^\s*\]/.test(then) && !/\b(?:return|in|of)\[$/.test(before)) || /\.(?:get|set|has|delete|pop|append)(?:Item|env)?\(\s*$/.test(before) || (/^\s*(?::(?!:)|=>)/.test(then) && !/\?\s*$/.test(before));
      for (const { 0: name, index } of inside.matchAll(/[a-z\d_]+/g)) {
        // (Some old names are also words of the API's: `day1` an index, `supply` a field of an answer.)
        const theirs = lists.words.has(name);
        if (lists.indexes.has(name) || (key && theirs)) continue;
        if (name.includes("_") || !lists.rows.has(name)) key || theirs || makes.has(name) ? maybe(from + index, name, row(lists.rows, name)) : series(name, from + index, false);
        // (A word like `fee` or `value` is anyone's: a series' where a call asks for it, or in a list of nothing but series.)
        else if (/\(\s*$/.test(before) || (/[[,]\s*$/.test(before) && listed(start, end))) maybe(from + index, name, row(lists.rows, name));
      }
      continue;
    }
    // Longer text. What the code puts into it is read on its own.
    const said = inside.replace(/\$?\{([^{}]*)\}/g, (hole) => "\0".repeat(hole.length));
    for (const { 0: name, index } of said.matchAll(NAMES)) maybe(from + index, name, row(lists.rows, name));
    if (partly(said.split(/\0+|%[sd]/))) add(start, text.slice(start, end), undefined, "unread");
  }
  for (const { 0: path, index } of outside.matchAll(/(?<![\w.])[\w.]*\bseries\.[a-z_]\w*(?:\.\w+)+/g)) {
    // (A chart has series too.)
    if (/^client\./.test(path) || /\b(?:bitview|brk)[-_]?client/i.test(text)) put({ start: index, end: index + path.length, text: path, is: "unread", client: true });
  }

  // (In a shell a bare word is text, and `$name` the variable.)
  const shell = mark === "# " && /(?<!\w)\$[\w{(]/.test(text), own = new Set();
  if (code && !shell) for (const [, name, set, ...given] of outside.matchAll(DECLARED)) {
    own.add(name ?? set);
    for (const list of given) for (const [one] of list?.matchAll(/[a-z\d_]+/g) ?? []) own.add(one);
  }
  /** @type {string[]} */
  const opened = [];
  let walked = 0;
  for (const { 0: name, index } of outside.matchAll(NAMES)) {
    const found = row(lists.rows, name);
    if (!found && code) continue;
    for (; walked < index; walked++) {
      if ("([{".includes(outside[walked])) opened.push(outside[walked]);
      else if (")]}".includes(outside[walked])) opened.pop();
    }
    const before = outside.slice(Math.max(0, index - 40), index), then = outside.slice(index + name.length, index + name.length + 20);
    const field = /(?<!\.)\.$|->$/.test(before), key = /^\s*\??:(?!:|=)/.test(then) && /(?:^|[{,\n]|- )\s*$/.test(before) && (!code || opened.at(-1) === "{");
    if (field || key || (opened.at(-1) === "{" && /[{,]\s*$/.test(before) && /^\s*[,}]/.test(then) && !before.endsWith("${"))) {
      if (!lists.words.has(name)) maybe(index, name, found);
    } else if (before.endsWith("/")) own.has(name) || maybe(index, name, found);
    else if (!code || /(?:^|\n)[ \t]*[A-Z\d_]+=[\w,]*$/.test(text.slice(Math.max(0, index - 2000), index + name.length))) series(name, index, false);
    else if (!own.has(name) && !(shell && (then.startsWith("=") || before.endsWith("${")))) maybe(index, name, found);
  }
  return inOrder();
}

/**
 * `text` with today's names in it, line by line, as it is shown and as it is copied: a name that needs a person is left,
 * and says so in a comment above its line where the code has comments.
 * @param {string} text @param {Hit[]} hits @param {(version: string) => string} day
 */
export function mend(text, hits, day) {
  const mark = comment(text), sources = text.split("\n");
  /** @type {Line[]} */
  const lines = [];
  let at = 0, next = 0;
  for (const source of sources) {
    /** @type {Line} */
    const line = { n: lines.length + 1, parts: [], hits: [], above: [] };
    const end = at + source.length;
    let from = at;
    for (; next < hits.length && hits[next].start < end; next++) {
      const hit = hits[next];
      if (hit.start > from) line.parts.push({ text: text.slice(from, hit.start) });
      line.parts.push({ text: hit.is === "rename" ? /** @type {Row} */ (hit.row).now : hit.text, hit });
      line.hits.push(hit);
      from = hit.end;
    }
    if (from < end || !line.parts.length) line.parts.push({ text: text.slice(from, end) });
    lines.push(line);
    at = end + 1;
  }
  // (Never inside a command that goes on over several lines, nor inside text in backticks, triple quotes or a heredoc.)
  const holds = lines.map(() => false), whole = new Set(sources.map((source) => source.trim()));
  let open = "";
  sources.forEach((source, i) => {
    holds[i] = open !== "" || /\\$/.test(sources[i - 1] ?? "");
    if (/^\w/.test(open)) return void (source.trim() === open && (open = ""));
    for (const [quote] of source.matchAll(/`|"""|'''/g)) open = open === "" ? quote : open === quote ? "" : open;
    const [, end] = source.match(/<<[-~<]?["']?([A-Z_]{2,})\b/) ?? [];
    if (!open && end && whole.has(end)) open = end;
  });
  for (const line of lines) for (const said of new Set(line.hits.map((hit) => asks(hit, day)).filter(Boolean))) {
    let i = line.n - 1;
    while (i > 0 && holds[i]) i--;
    // (Said already, in code mended before and pasted again.)
    let over = i - 1;
    while (mark && sources[over]?.trimStart().startsWith(mark) && sources[over].trim() !== mark + said) over--;
    if (!lines[i].above.includes(said) && !(mark && sources[over]?.trim() === mark + said)) lines[i].above.push(said);
  }
  let told = mark !== "";
  const copy = lines.map(({ parts, above }) => {
    const body = parts.map((part) => part.text).join(""), indent = /** @type {RegExpMatchArray} */ (body.match(/^\s*/))[0];
    // (Above a tag, in HTML or JSX, a comment would be text of the page's.)
    const tag = /^\s*</.test(body);
    if (tag && above.length) told = false;
    return [...(mark && !tag ? above.map((said) => indent + mark + said) : []), body].join("\n");
  }).join("\n");
  return { lines, copy, mark, told };
}

/** What needs no word: a name that answers with the numbers it had. @param {Hit} hit */
const works = ({ is }) => is === "works" || is === "nothing";

/** The mended lines that change or ask for a person, as the page shows them, each with its number. @param {{ lines: Line[], mark: string }} mended */
export const show = ({ lines, mark }) =>
  lines.filter(({ hits, above }) => above.length || !hits.every(works)).map(({ n, parts, hits, above }) => {
    const body = parts.map(({ text, hit }) => {
      const said = escape(text);
      if (!hit || works(hit)) return said;
      return hit.is === "rename" ? `<del>${escape(hit.text)}</del><wbr><ins>${said}</ins>` : `<span class="left">${said}</span>`;
    }).join("");
    // (A line that wraps goes on two steps further in than it starts.)
    const inside = parts[0].text.match(/^[ \t]*/)?.[0].replaceAll("\t", "  ").length, start = inside ? ` style="--in: ${inside}"` : "";
    const asks = above.length || hits.some((hit) => !works(hit) && hit.is !== "rename") ? " asks" : "";
    return `${above.map((text) => `<div class="line asks note">${escape(mark + text)}</div>`).join("")}<div class="line${asks}" data-n="${n}"${start}>${body}</div>`;
  });

const code = (/** @type {string} */ text) => `<code>${escape(text)}</code>`;
/** A series in the Catalog. @param {string} name */
export const link = (name) => `<a href="/catalog/?series=${encodeURIComponent(name)}">${code(name)}</a>`;

/** What code that reads a series from its first day on may meet, said beneath what the code uses; "" where it reads none. @param {Hit[]} hits @param {(version: string) => string} day */
export const early = (hits, day) =>
  hits.some(({ text, is }) => /^\w+$/.test(text) && !["unread", "unknown", "stopped"].includes(is)) ? ` What rests on bitcoin’s price is <code>null</code> before August 16, 2010, when it had none. It read 0 until ${day("2026.12.4")}.` : "";

/**
 * What became of one name, in a sentence and what follows it, as HTML.
 * @param {Hit} hit @param {(version: string) => string} day @returns {[says: string, then: string]}
 */
export function about(hit, day) {
  const { is, row, text } = hit, name = code(text);
  if (is === "works") return [`${name} works.`, "Nothing to change."];
  if (is === "unknown" && text.startsWith("/")) return [`${name} isn’t an address of Bitview’s.`, `Every one is in the <a href="/api">API reference</a>.`];
  if (is === "unknown") return [`No series is named ${name}.`, `None has been since 0.12.2 (${day("0.12.2")}). Every series is in the <a href="/catalog/">Catalog</a>.`];
  if (is === "nothing" && row) return [`${name} still works.`, `Its name is now ${link(row.now)}: use either, they give the same numbers.`];
  if (is === "rename" && row) return [`${name} is now ${row.now.startsWith("/") ? code(row.now) : link(row.now)}.`, `Only the name changed, on ${day(row.since)}.`];
  // (What became of it, then what that asks.)
  const told = asks(hit, day), [, first, rest] = /** @type {string[]} */ (told.match(/^(.*?)[,;:.] (.*)$/) ?? ["", told.slice(0, -1), ""]);
  const says = first.split(" ").map((word) => (word === text ? name : word === row?.now ? link(word) : escape(word))).join(" ");
  return [`${says}.`, escape(rest && rest[0].toUpperCase() + rest.slice(1))];
}
